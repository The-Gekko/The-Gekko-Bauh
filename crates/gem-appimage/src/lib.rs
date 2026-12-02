//! Gem de AppImage.
//!
//! Esta primera parte no depende del catálogo de la versión Python (`vinifmor/bauh-files`), que dejó
//! de actualizarse el 2026-09-28:
//!
//! - lee las instaladas en el formato de Python (`store`), así que lo ya instalado aparece tal cual;
//! - busca actualizaciones con la información que cada AppImage trae dentro (`elf`, `update`):
//!   el `.zsync` publicado dice el SHA-1 del archivo nuevo, y se compara con el instalado;
//! - actualiza descargando el archivo nuevo y comprobando ese SHA-1 antes de reemplazar nada;
//! - quita las instaladas (directorio, `.desktop` y symlink).
//!
//! Instalar desde un catálogo o importar un archivo llegan después.
//!
//! Todo es del usuario: no hace falta root.

mod catalog;
mod elf;
mod ignored;
mod import;
mod remote;
mod store;
mod update;

use std::path::{Path, PathBuf};

use async_trait::async_trait;
use gekko_core::{
    Error, Gem, GemId, HistoryEntry, InfoField, Package, PackageId, PackageInfo, PackageKind,
    PackageUpdate, Query, Result, SearchResult, TaskContext,
};

pub use store::clean_name;

/// Instalada por gekko-bauh (o por la versión Python) desde una fuente conocida.
pub const ORIGIN: &str = "appimage";
/// Importada a mano desde un archivo.
pub const ORIGIN_IMPORTED: &str = "imported";

/// Del catálogo de AppImageHub.
pub const ORIGIN_CATALOG: &str = "appimagehub";
/// El catálogo ya leído se reusa este tiempo dentro del mismo proceso (en disco dura un día).
const CATALOG_MEMORY_TTL: std::time::Duration = std::time::Duration::from_secs(60 * 60);
/// Resultados del catálogo por búsqueda, si la UI no pide un límite.
const CATALOG_SEARCH_LIMIT: usize = 50;

type CatalogCache = Option<(std::time::Instant, std::sync::Arc<Vec<catalog::Item>>)>;

#[derive(Debug, Default)]
pub struct AppImageGem {
    catalog: tokio::sync::Mutex<CatalogCache>,
}

impl AppImageGem {
    pub fn new() -> Self {
        Self::default()
    }

    async fn catalog(&self) -> Result<std::sync::Arc<Vec<catalog::Item>>> {
        let mut cache = self.catalog.lock().await;
        if let Some((at, items)) = cache.as_ref()
            && at.elapsed() < CATALOG_MEMORY_TTL
        {
            return Ok(items.clone());
        }
        let path = remote::cache_dir().join("feed.json");
        let items = blocking(move || {
            catalog::load(&path, catalog::FEED_TTL)
                .map_err(|err| Error::Other(gekko_i18n::t!("appimage-catalog-failed", error = err)))
        })
        .await?;
        let items = std::sync::Arc::new(items);
        *cache = Some((std::time::Instant::now(), items.clone()));
        Ok(items)
    }

    async fn catalog_item(&self, name: &str) -> Result<catalog::Item> {
        self.catalog()
            .await?
            .iter()
            .find(|item| item.name == name)
            .cloned()
            .ok_or_else(|| Error::Other(gekko_i18n::t!("appimage-not-in-catalog", name = name)))
    }

    /// Baja la AppImage de `item` del último release de su repo y la deja integrada.
    async fn install_from_catalog(&self, item: catalog::Item, ctx: &TaskContext) -> Result<()> {
        let (owner, repo) = item
            .github()
            .map(|(o, r)| (o.to_owned(), r.to_owned()))
            .ok_or_else(|| {
                Error::Other(gekko_i18n::t!(
                    "appimage-not-in-catalog",
                    name = item.name.as_str()
                ))
            })?;
        let key = clean_name(&item.name);
        if !store::valid_key(&key) {
            return Err(Error::Other(gekko_i18n::t!(
                "appimage-not-in-catalog",
                name = item.name.as_str()
            )));
        }
        let (root, apps) = (root()?, apps_dir()?);
        let mut record = store::Record {
            name: item.name.clone(),
            description: item.description.clone(),
            license: item.license.clone(),
            repository: Some(format!("https://github.com/{owner}/{repo}")),
            ..store::Record::default()
        };
        let entry_path = store::desktop_entry_path(&apps, &record);
        if entry_path.exists() {
            return Err(Error::Other(gekko_i18n::t!(
                "appimage-already-imported",
                name = item.name.as_str()
            )));
        }

        ctx.substatus(gekko_i18n::t!(
            "appimage-checking-published",
            name = item.name.as_str()
        ));
        let published = {
            let (owner, repo) = (owner.clone(), repo.clone());
            blocking(move || {
                remote::latest_appimage(&owner, &repo, std::env::consts::ARCH).map_err(Error::Other)
            })
            .await?
        };
        let file_name = new_file_name(&published).ok_or_else(|| {
            Error::Other(gekko_i18n::t!(
                "appimage-invalid-file-name",
                name = item.name.as_str()
            ))
        })?;
        let dir = import::unique_dir(&root, &key);
        std::fs::create_dir_all(&dir).map_err(|err| io_err(&dir, err))?;
        let result = async {
            let part = dir.join(format!(".{file_name}.part"));
            ctx.substatus(gekko_i18n::t!(
                "appimage-downloading",
                file = file_name.as_str()
            ));
            ctx.log(gekko_i18n::t!(
                "appimage-downloading-url",
                url = published.download_url.as_str()
            ));
            download(&published.download_url, &part, ctx).await?;
            verify_download(&part, &file_name, published.sha1.as_deref(), ctx).await?;
            let file = dir.join(&file_name);
            std::fs::rename(&part, &file).map_err(|err| io_err(&file, err))?;
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755))
                    .map_err(|err| io_err(&file, err))?;
            }
            record.version = Some(published.version.clone());
            record.url_download = Some(published.download_url.clone());
            let categories = item.category_names();
            integrate(&dir, &file, record, &categories, &entry_path, &apps, ctx).await
        }
        .await;
        if result.is_err() {
            let _ = std::fs::remove_dir_all(&dir);
            let _ = std::fs::remove_file(&entry_path);
        }
        result
    }
}

async fn blocking<T, F>(op: F) -> Result<T>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T> + Send + 'static,
{
    tokio::task::spawn_blocking(op)
        .await
        .map_err(|err| Error::Other(err.to_string()))?
}

fn root() -> Result<PathBuf> {
    store::install_root().ok_or_else(|| Error::Other(gekko_i18n::t!("error-no-home")))
}

fn apps_dir() -> Result<PathBuf> {
    store::applications_dir().ok_or_else(|| Error::Other(gekko_i18n::t!("error-no-home")))
}

fn io_err(path: &Path, err: std::io::Error) -> Error {
    Error::Other(format!("{}: {err}", path.display()))
}

fn origin_of(installed: &store::Installed) -> &'static str {
    if installed.record.imported {
        ORIGIN_IMPORTED
    } else {
        ORIGIN
    }
}

fn package_id(installed: &store::Installed) -> PackageId {
    PackageId::new(GemId::AppImage, origin_of(installed), installed.key.clone())
}

fn to_package(installed: &store::Installed, ignored: bool) -> Package {
    let version = installed
        .record
        .version
        .clone()
        .unwrap_or_else(|| "-".into());
    Package {
        id: package_id(installed),
        display_name: installed.record.name.clone(),
        summary: installed.record.description.clone(),
        kind: PackageKind::App,
        installed_version: Some(version.clone()),
        latest_version: Some(version),
        icon: installed.record.icon_path.clone(),
        installed_size: installed
            .file
            .as_ref()
            .and_then(|f| std::fs::metadata(f).ok())
            .map(|m| m.len()),
        ignored_updates: ignored,
    }
}

fn find(id: &PackageId) -> Result<store::Installed> {
    store::find(&root()?, &id.name).ok_or_else(|| Error::PackageNotFound(id.clone()))
}

/// Cómo se actualiza esta instalada, con una clave para la caché de lo publicado:
/// 1. lo que dice su archivo (`.upd_info`);
/// 2. si no dice nada útil (vacío, `guess`…), lo que se deduce de la URL con que se descargó.
fn update_info(installed: &store::Installed) -> Option<(String, update::UpdateInfo)> {
    if let Some(text) = installed.file.as_deref().and_then(elf::update_information)
        && let Some(info) = update::parse(&text)
    {
        return Some((text, info));
    }
    let url = installed.record.url_download.as_deref()?;
    let info = update::from_download_url(url, installed.record.version.as_deref()?)?;
    Some((format!("url|{url}"), info))
}

/// ¿Lo publicado es distinto de lo instalado? Con SHA-1, se compara el contenido; sin él, el nombre
/// del archivo (que lleva la versión: así se dedujo el patrón).
fn is_outdated(published: &remote::Published, file: &Path) -> std::io::Result<bool> {
    match &published.sha1 {
        Some(sha1) => Ok(remote::local_sha1(file)? != *sha1),
        None => {
            Ok(published.filename.as_deref() != file.file_name().and_then(|name| name.to_str()))
        }
    }
}

fn catalog_package(item: &catalog::Item) -> Package {
    Package {
        id: PackageId::new(GemId::AppImage, ORIGIN_CATALOG, item.name.clone()),
        display_name: item.name.clone(),
        summary: item.description.clone(),
        kind: PackageKind::App,
        installed_version: None,
        latest_version: None,
        icon: None,
        installed_size: None,
        ignored_updates: false,
    }
}

fn field(key: &str, value: impl Into<String>) -> InfoField {
    InfoField {
        key: key.into(),
        value: value.into(),
    }
}

/// El nombre del archivo nuevo: del `.zsync` o de la URL. Un solo componente, terminado en
/// `.AppImage`, que no empiece con punto.
fn new_file_name(published: &remote::Published) -> Option<String> {
    let name = published
        .filename
        .clone()
        .or_else(|| published.download_url.rsplit('/').next().map(str::to_owned))?;
    let ok = !name.starts_with('.')
        && !name.contains('/')
        && name.len() <= 255
        && name.to_ascii_lowercase().ends_with(".appimage");
    ok.then_some(name)
}

async fn download(url: &str, dest: &Path, ctx: &TaskContext) -> Result<()> {
    let mut child = tokio::process::Command::new("curl")
        .args([
            "--fail",
            "--location",
            "--silent",
            "--show-error",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--user-agent",
            "gekko-bauh",
            "--output",
        ])
        .arg(dest)
        .arg("--")
        .arg(url)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|err| Error::Other(format!("curl: {err}")))?;
    let mut stderr = child.stderr.take();
    tokio::select! {
        status = child.wait() => {
            let status = status.map_err(|err| Error::Other(format!("curl: {err}")))?;
            if status.success() {
                return Ok(());
            }
            let mut message = String::new();
            if let Some(stderr) = stderr.as_mut() {
                use tokio::io::AsyncReadExt;
                let _ = stderr.read_to_string(&mut message).await;
            }
            Err(Error::Command { command: "curl".into(), message: message.trim().to_owned() })
        }
        _ = ctx.cancelled() => Err(Error::Cancelled),
    }
}

/// Comprueba la descarga contra el SHA-1 publicado (si lo hay); si no coincide, la borra.
async fn verify_download(
    part: &Path,
    file_name: &str,
    expected: Option<&str>,
    ctx: &TaskContext,
) -> Result<()> {
    let Some(expected) = expected else {
        ctx.log(gekko_i18n::t!("appimage-no-sha1", file = file_name));
        return Ok(());
    };
    ctx.substatus(gekko_i18n::t!("appimage-verifying", file = file_name));
    let downloaded = {
        let part = part.to_path_buf();
        blocking(move || remote::sha1_file(&part).map_err(|err| io_err(&part, err))).await?
    };
    if downloaded != expected {
        let _ = std::fs::remove_file(part);
        return Err(Error::Other(gekko_i18n::t!(
            "appimage-sha1-mismatch",
            file = file_name
        )));
    }
    Ok(())
}

/// Descarga la versión publicada, la comprueba y reemplaza la instalada.
async fn upgrade_one(installed: store::Installed, ctx: &TaskContext) -> Result<()> {
    let name = installed.record.name.clone();
    let Some(old_file) = installed.file.clone() else {
        return Err(Error::Other(gekko_i18n::t!(
            "appimage-file-missing",
            name = name.as_str()
        )));
    };
    let Some((_, info)) = update_info(&installed) else {
        return Err(Error::Unsupported(gekko_i18n::t!(
            "appimage-no-update-info",
            name = name.as_str()
        )));
    };

    ctx.substatus(gekko_i18n::t!(
        "appimage-checking-published",
        name = name.as_str()
    ));
    let published = blocking(move || remote::fetch(&info).map_err(Error::Other)).await?;
    let outdated = {
        let (file, published) = (old_file.clone(), published.clone());
        blocking(move || is_outdated(&published, &file).map_err(|err| io_err(&file, err))).await?
    };
    if !outdated {
        ctx.log(gekko_i18n::t!(
            "appimage-already-latest",
            name = name.as_str()
        ));
        return Ok(());
    }
    let file_name = new_file_name(&published).ok_or_else(|| {
        Error::Other(gekko_i18n::t!(
            "appimage-invalid-file-name",
            name = name.as_str()
        ))
    })?;

    ctx.check_cancelled()?;
    let part = installed.dir.join(format!(".{file_name}.part"));
    ctx.substatus(gekko_i18n::t!(
        "appimage-downloading",
        file = file_name.as_str()
    ));
    ctx.log(gekko_i18n::t!(
        "appimage-downloading-url",
        url = published.download_url.as_str()
    ));
    if let Err(err) = download(&published.download_url, &part, ctx).await {
        let _ = std::fs::remove_file(&part);
        return Err(err);
    }

    verify_download(&part, &file_name, published.sha1.as_deref(), ctx).await?;

    let new_file = installed.dir.join(&file_name);
    let apps = apps_dir()?;
    blocking(move || {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&part, std::fs::Permissions::from_mode(0o755))
            .map_err(|err| io_err(&part, err))?;
        std::fs::rename(&part, &new_file).map_err(|err| io_err(&new_file, err))?;
        if old_file != new_file {
            std::fs::remove_file(&old_file).map_err(|err| io_err(&old_file, err))?;
            let entry = store::desktop_entry_path(&apps, &installed.record);
            store::retarget_desktop_entry(&entry, &old_file, &new_file)
                .map_err(|err| io_err(&entry, err))?;
            store::retarget_symlink(&installed, &new_file).map_err(|err| io_err(&new_file, err))?;
        }
        let mut record = installed.record.clone();
        record.version = Some(published.version);
        record.url_download = Some(published.download_url);
        store::write_record(&installed.dir, &record).map_err(|err| io_err(&installed.dir, err))
    })
    .await?;
    ctx.log(gekko_i18n::t!("appimage-updated", name = name.as_str()));
    Ok(())
}

/// Sin límite razonable, un «icono» podría ser cualquier cosa: los de verdad pesan unos KB.
const MAX_ICON_BYTES: u64 = 4 * 1024 * 1024;

fn human_size(bytes: u64) -> String {
    format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
}

/// Saca el icono de lo extraído en `work`: `.DirIcon` (a menudo un symlink al PNG/SVG de verdad, que
/// hay que extraer aparte) o, si no hay, `<Icon=>.png|svg` del `.desktop`.
async fn extract_icon(file: &Path, work: &Path, desktop_icon: Option<&str>) -> Option<Vec<u8>> {
    let squash = work.join("squashfs-root");
    let mut candidates: Vec<String> = Vec::new();
    if import::extract(file, ".DirIcon", work).await {
        let dir_icon = squash.join(".DirIcon");
        match std::fs::read_link(&dir_icon) {
            Ok(target) => {
                candidates.push(target.to_string_lossy().trim_start_matches("./").to_owned())
            }
            Err(_) => candidates.push(".DirIcon".into()),
        }
    }
    if let Some(name) = desktop_icon.filter(|n| !n.contains('/')) {
        candidates.push(format!("{name}.png"));
        candidates.push(format!("{name}.svg"));
    }
    for candidate in candidates {
        if candidate.contains("..") || candidate.starts_with('/') {
            continue;
        }
        let path = squash.join(&candidate);
        if !path.is_file() && !import::extract(file, &candidate, work).await {
            continue;
        }
        let Ok(meta) = std::fs::metadata(&path) else {
            continue;
        };
        if meta.is_file()
            && meta.len() <= MAX_ICON_BYTES
            && let Ok(bytes) = std::fs::read(&path)
            && import::icon_extension(&bytes).is_some()
        {
            return Some(bytes);
        }
    }
    None
}

/// Deja integrada una AppImage que ya está en `dir`: icono y `.desktop` sacados de su interior,
/// lanzador, symlink y `data.json`. Lo usan la importación y la instalación desde el catálogo.
async fn integrate(
    dir: &Path,
    installed_file: &Path,
    mut record: store::Record,
    categories: &[&str],
    entry_path: &Path,
    apps: &Path,
    ctx: &TaskContext,
) -> Result<()> {
    let file_name = installed_file
        .file_name()
        .map(|f| f.to_string_lossy().into_owned())
        .unwrap_or_default();
    let file_name = file_name.as_str();
    ctx.substatus(gekko_i18n::t!(
        "appimage-extracting",
        name = record.name.as_str()
    ));
    let work = dir.join(".extract");
    std::fs::create_dir_all(&work).map_err(|err| io_err(&work, err))?;
    import::extract(installed_file, "*.desktop", &work).await;
    let desktop_text = import::top_level_desktop(&work.join("squashfs-root"))
        .and_then(|p| std::fs::read_to_string(p).ok());
    let desktop_icon = desktop_text.as_deref().and_then(|text| {
        text.lines()
            .find_map(|l| l.trim().strip_prefix("Icon=").map(|v| v.trim().to_owned()))
    });
    let icon_bytes = extract_icon(installed_file, &work, desktop_icon.as_deref()).await;
    let _ = std::fs::remove_dir_all(&work);

    let icon_path = match icon_bytes {
        Some(bytes) => {
            let ext = import::icon_extension(&bytes).unwrap_or("png");
            let icon = dir.join(format!("logo.{ext}"));
            std::fs::write(&icon, bytes).map_err(|err| io_err(&icon, err))?;
            Some(icon)
        }
        None => None,
    };
    let entry = match &desktop_text {
        Some(text) => import::rewrite_desktop_entry(text, installed_file, icon_path.as_deref()),
        None => {
            ctx.log(gekko_i18n::t!("appimage-no-launcher", file = file_name));
            import::minimal_desktop_entry(&record.name, installed_file, icon_path.as_deref())
        }
    };
    std::fs::create_dir_all(apps).map_err(|err| io_err(apps, err))?;
    std::fs::write(entry_path, entry).map_err(|err| io_err(entry_path, err))?;

    let dir_key = dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    if let Some(bin) = store::bin_dir()
        && std::fs::create_dir_all(&bin).is_ok()
        && let Some(link) = import::free_link_name(&dir_key, &bin)
        && std::os::unix::fs::symlink(installed_file, &link).is_ok()
    {
        record.symlink = Some(link.to_string_lossy().into_owned());
    }
    record.icon_path = icon_path.map(|p| p.to_string_lossy().into_owned());
    record
        .extra
        .insert("categories".into(), serde_json::json!(categories));
    record.extra.insert(
        "install_dir".into(),
        serde_json::Value::String(dir.to_string_lossy().into_owned()),
    );
    store::write_record(dir, &record).map_err(|err| io_err(dir, err))?;
    Ok(())
}

/// Importa `path`: copia, lanzador, icono, symlink y `data.json` (ver `import.rs`).
async fn import_file(path: &Path, ctx: &TaskContext) -> Result<()> {
    let not_appimage = || {
        Error::Other(gekko_i18n::t!(
            "appimage-not-appimage",
            file = path.display().to_string()
        ))
    };
    let meta = std::fs::metadata(path).map_err(|err| io_err(path, err))?;
    if !meta.is_file() {
        return Err(not_appimage());
    }
    let file_name = path
        .file_name()
        .and_then(|f| f.to_str())
        .ok_or_else(not_appimage)?
        .to_owned();
    let guess = import::guess_from_file_name(&file_name).ok_or_else(not_appimage)?;
    let mut magic = [0u8; 4];
    std::io::Read::read_exact(
        &mut std::fs::File::open(path).map_err(|err| io_err(path, err))?,
        &mut magic,
    )
    .map_err(|_| not_appimage())?;
    if &magic != b"\x7fELF" {
        return Err(not_appimage());
    }

    let root = root()?;
    let apps = apps_dir()?;
    let key = clean_name(&guess.name);
    if !store::valid_key(&key) {
        return Err(not_appimage());
    }
    let record = store::Record {
        name: guess.name.clone(),
        version: guess.version.clone(),
        imported: true,
        ..store::Record::default()
    };
    let entry_path = store::desktop_entry_path(&apps, &record);
    if entry_path.exists() {
        return Err(Error::Other(gekko_i18n::t!(
            "appimage-already-imported",
            name = guess.name.as_str()
        )));
    }
    let dir = import::unique_dir(&root, &key);

    let answer = ctx
        .confirm(
            gekko_i18n::t!("appimage-import-title", name = guess.name.as_str()),
            gekko_i18n::t!(
                "appimage-import-body",
                file = file_name.as_str(),
                size = human_size(meta.len()),
                dir = dir.display().to_string(),
                version = guess.version.clone().unwrap_or_else(|| "-".into())
            ),
            Vec::new(),
            false,
        )
        .await?;
    if !answer.accepted {
        return Err(Error::Cancelled);
    }

    std::fs::create_dir_all(&dir).map_err(|err| io_err(&dir, err))?;
    let result = async {
        let installed_file = dir.join(&file_name);
        ctx.substatus(gekko_i18n::t!(
            "appimage-copying",
            file = file_name.as_str()
        ));
        tokio::fs::copy(path, &installed_file)
            .await
            .map_err(|err| io_err(&installed_file, err))?;
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&installed_file, std::fs::Permissions::from_mode(0o755))
                .map_err(|err| io_err(&installed_file, err))?;
        }

        integrate(
            &dir,
            &installed_file,
            record,
            &["Imported"],
            &entry_path,
            &apps,
            ctx,
        )
        .await?;
        ctx.log(gekko_i18n::t!(
            "appimage-imported",
            name = guess.name.as_str()
        ));
        Ok(())
    }
    .await;
    if result.is_err() {
        // Nada a medias: ni el directorio ni el lanzador.
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_file(&entry_path);
    }
    result
}

#[async_trait]
impl Gem for AppImageGem {
    fn id(&self) -> GemId {
        GemId::AppImage
    }

    async fn can_work(&self) -> Result<()> {
        if !matches!(std::env::consts::ARCH, "x86_64" | "aarch64") {
            return Err(Error::GemUnavailable(
                GemId::AppImage,
                gekko_i18n::t!("appimage-unsupported-arch"),
            ));
        }
        if !Path::new("/usr/bin/curl").exists() {
            return Err(Error::GemUnavailable(
                GemId::AppImage,
                gekko_i18n::t!("error-not-installed", tool = "curl"),
            ));
        }
        Ok(())
    }

    async fn search(&self, query: &Query, ctx: &TaskContext) -> Result<SearchResult> {
        let text = query.text.trim().to_lowercase();
        let installed = self.installed(ctx).await?;
        let installed_names: std::collections::HashSet<String> = installed
            .iter()
            .map(|p| p.display_name.to_lowercase())
            .collect();
        let mut found: Vec<Package> = installed
            .into_iter()
            .filter(|p| {
                p.display_name.to_lowercase().contains(&text)
                    || p.summary
                        .as_deref()
                        .is_some_and(|s| s.to_lowercase().contains(&text))
            })
            .collect();
        if let Some(limit) = query.limit {
            found.truncate(limit);
        }
        // Lo que no está instalado sale del catálogo. Sin catálogo (sin red y sin copia), se avisa y
        // se sigue con lo instalado.
        let mut available = Vec::new();
        if !text.is_empty() {
            match self.catalog().await {
                Ok(items) => {
                    let limit = query.limit.unwrap_or(CATALOG_SEARCH_LIMIT);
                    available = catalog::search(&items, &text, limit)
                        .into_iter()
                        .filter(|item| !installed_names.contains(&item.name.to_lowercase()))
                        .map(catalog_package)
                        .collect();
                }
                Err(err) => ctx.message(
                    gekko_core::MessageLevel::Warning,
                    "AppImage",
                    err.to_string(),
                ),
            }
        }
        Ok(SearchResult {
            installed: found,
            available,
        })
    }

    async fn installed(&self, _ctx: &TaskContext) -> Result<Vec<Package>> {
        let root = root()?;
        blocking(move || {
            let ignored = ignored::read(&ignored::default_path()).unwrap_or_default();
            Ok(store::list(&root)
                .iter()
                .map(|i| to_package(i, ignored.contains(&i.record.name)))
                .collect())
        })
        .await
    }

    async fn updates(&self, ctx: &TaskContext) -> Result<Vec<PackageUpdate>> {
        let root = root()?;
        let log = ctx.clone();
        blocking(move || {
            let ignored = ignored::read(&ignored::default_path()).unwrap_or_default();
            let mut out = Vec::new();
            for installed in store::list(&root) {
                if ignored.contains(&installed.record.name) {
                    continue;
                }
                let (Some(file), Some((text, info))) =
                    (installed.file.clone(), update_info(&installed))
                else {
                    continue;
                };
                // Un remoto caído no debe esconder las actualizaciones de las demás.
                let published = match remote::published(&text, &info, remote::REMOTE_TTL) {
                    Ok(published) => published,
                    Err(err) => {
                        log.log(format!("[appimage] {}: {err}", installed.record.name));
                        continue;
                    }
                };
                match is_outdated(&published, &file) {
                    Ok(false) => {}
                    Ok(true) => out.push(PackageUpdate {
                        id: package_id(&installed),
                        from_version: installed
                            .record
                            .version
                            .clone()
                            .unwrap_or_else(|| "-".into()),
                        to_version: published.version,
                    }),
                    Err(err) => log.log(format!("[appimage] {}: {err}", file.display())),
                }
            }
            Ok(out)
        })
        .await
    }

    async fn install(&self, id: &PackageId, ctx: &TaskContext) -> Result<()> {
        let item = self.catalog_item(&id.name).await?;
        self.install_from_catalog(item, ctx).await
    }

    async fn uninstall(&self, id: &PackageId, ctx: &TaskContext) -> Result<()> {
        let installed = find(id)?;
        let apps = apps_dir()?;
        ctx.substatus(gekko_i18n::t!(
            "status-removing",
            name = installed.record.name.as_str()
        ));
        let dir = installed.dir.clone();
        blocking(move || store::remove(&installed, &apps).map_err(|err| io_err(&dir, err))).await
    }

    async fn upgrade(&self, ids: &[PackageId], ctx: &TaskContext) -> Result<()> {
        let total = ids.len();
        for (done, id) in ids.iter().enumerate() {
            ctx.check_cancelled()?;
            let installed = find(id)?;
            ctx.status(gekko_i18n::t!(
                "status-upgrading-name",
                name = installed.record.name.as_str()
            ));
            ctx.progress(u8::try_from(done * 100 / total.max(1)).ok());
            upgrade_one(installed, ctx).await?;
        }
        ctx.progress(Some(100));
        Ok(())
    }

    async fn info(&self, id: &PackageId) -> Result<PackageInfo> {
        if id.origin == ORIGIN_CATALOG {
            let item = self.catalog_item(&id.name).await?;
            let mut fields = vec![field("info.origin", ORIGIN_CATALOG)];
            if let Some((owner, repo)) = item.github() {
                fields.push(field("info.repository", format!("{owner}/{repo}")));
            }
            let categories = item.category_names();
            if !categories.is_empty() {
                fields.push(field("info.categories", categories.join(", ")));
            }
            return Ok(PackageInfo {
                description: item.description.clone(),
                homepage: item
                    .github()
                    .map(|(o, r)| format!("https://github.com/{o}/{r}")),
                license: item.license.clone(),
                screenshots: item.screenshot_urls(),
                fields,
            });
        }
        let installed = find(id)?;
        blocking(move || {
            let mut fields = vec![field("info.origin", origin_of(&installed))];
            if let Some(version) = &installed.record.version {
                fields.push(field("info.version", version));
            }
            if let Some(file) = &installed.file {
                fields.push(field("info.file", file.to_string_lossy()));
            }
            let source = match update_info(&installed) {
                Some((_, update::UpdateInfo::GithubAsset { owner, repo, .. })) => {
                    gekko_i18n::t!(
                        "appimage-source-github-url",
                        repo = format!("{owner}/{repo}")
                    )
                }
                Some((text, _)) => text,
                None => "—".into(),
            };
            fields.push(field("info.update_source", source));
            Ok(PackageInfo {
                description: installed.record.description.clone(),
                homepage: installed.record.repository.clone(),
                license: installed.record.license.clone(),
                screenshots: Vec::new(),
                fields,
            })
        })
        .await
    }

    async fn history(&self, _id: &PackageId) -> Result<Vec<HistoryEntry>> {
        Ok(Vec::new())
    }

    async fn install_file(&self, path: &Path, ctx: &TaskContext) -> Result<()> {
        import_file(path, ctx).await
    }

    async fn set_ignore_updates(&self, id: &PackageId, ignore: bool) -> Result<()> {
        let installed = find(id)?;
        let path = ignored::default_path();
        blocking(move || {
            ignored::set(&path, &installed.record.name, ignore).map_err(|err| io_err(&path, err))
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_file_names_are_single_components() {
        let published = |filename: Option<&str>, url: &str| remote::Published {
            version: "1".into(),
            sha1: None,
            download_url: url.into(),
            filename: filename.map(str::to_owned),
        };
        assert_eq!(
            new_file_name(&published(Some("App-2.AppImage"), "https://x/y")).as_deref(),
            Some("App-2.AppImage")
        );
        assert_eq!(
            new_file_name(&published(None, "https://x/App-3-x86_64.AppImage")).as_deref(),
            Some("App-3-x86_64.AppImage")
        );
        for bad in ["../evil.AppImage", ".hidden.AppImage", "app.sh"] {
            assert_eq!(
                new_file_name(&published(Some(bad), "https://x/y")),
                None,
                "{bad}"
            );
        }
    }

    /// Contra lo instalado en este equipo: `cargo test -p gem-appimage -- --ignored --nocapture`.
    #[tokio::test]
    #[ignore = "lee ~/.local/share/gekko-bauh/appimage"]
    async fn lists_real_installations() {
        let gem = AppImageGem::new();
        let ctx = TaskContext::detached();
        for package in gem.installed(&ctx).await.unwrap() {
            println!("{:?} {:?}", package.id, package.installed_version);
            println!("{:?}", gem.info(&package.id).await.unwrap().fields);
        }
        println!("updates: {:?}", gem.updates(&ctx).await.unwrap());
    }
}
