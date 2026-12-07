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
mod fixed_url;
mod ignored;
mod import;
mod local;
mod remote;
mod store;
mod update;
mod upgrading;

use std::path::{Path, PathBuf};

use async_trait::async_trait;
use gekko_core::{
    Error, Gem, GemId, HistoryEntry, InfoField, Package, PackageId, PackageInfo, PackageKind,
    PackageUpdate, Query, Result, SearchResult, TaskContext,
};

pub use store::clean_name;
use upgrading::{download, is_outdated, new_file_name, update_info, upgrade_one, verify_download};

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
            integrate(&dir, &file, record, &categories, &apps, ctx).await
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
    // La versión Python llegó a guardar la arquitectura («x86_64») como versión.
    let version = installed
        .record
        .version
        .clone()
        .filter(|v| !import::is_platform(v))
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

/// Sin límite razonable, un «icono» podría ser cualquier cosa: los de verdad pesan unos KB.
const MAX_ICON_BYTES: u64 = 4 * 1024 * 1024;

fn human_size(bytes: u64) -> String {
    format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
}

/// Saca el icono de lo extraído en `work`: `.DirIcon` (a menudo un symlink al PNG/SVG de verdad, que
/// hay que extraer aparte) o, si no hay, `<Icon=>.png|svg` del `.desktop`.
async fn extract_icon(file: &Path, work: &Path, desktop_icon: Option<&str>) -> Option<Vec<u8>> {
    let mut candidates: Vec<PathBuf> = vec![PathBuf::from(".DirIcon")];
    import::extract(file, ".DirIcon", work).await;
    // `.DirIcon` a veces enlaza a una ruta absoluta de la máquina donde se construyó; ese archivo
    // suele estar en la raíz con el mismo nombre.
    if let Ok(target) = std::fs::read_link(work.join("squashfs-root/.DirIcon"))
        && target.is_absolute()
        && let Some(name) = target.file_name()
    {
        candidates.push(PathBuf::from(name));
    }
    if let Some(name) = desktop_icon.filter(|n| !n.contains('/') && !n.starts_with('.')) {
        candidates.push(PathBuf::from(format!("{name}.png")));
        candidates.push(PathBuf::from(format!("{name}.svg")));
    }
    for candidate in candidates {
        if let Some(bytes) = local::read_member(file, work, &candidate, MAX_ICON_BYTES).await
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
    let desktop_text = local::embedded_desktop(installed_file, &work).await;
    let desktop_icon = desktop_text.as_deref().and_then(import::desktop_icon_name);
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
    if record.imported
        && let Some(text) = desktop_text.as_deref()
    {
        apply_desktop_metadata(&mut record, text, apps);
    }
    let entry = match &desktop_text {
        Some(text) => import::rewrite_desktop_entry(text, installed_file, icon_path.as_deref()),
        None => {
            ctx.log(gekko_i18n::t!("appimage-no-launcher", file = file_name));
            import::minimal_desktop_entry(&record.name, installed_file, icon_path.as_deref())
        }
    };
    // Con el nombre ya decidido: desinstalar calcula la misma ruta desde `data.json`.
    let entry_path = store::desktop_entry_path(apps, &record);
    std::fs::create_dir_all(apps).map_err(|err| io_err(apps, err))?;
    std::fs::write(&entry_path, entry).map_err(|err| io_err(&entry_path, err))?;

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
    if let Err(err) = store::write_record(dir, &record) {
        let _ = std::fs::remove_file(&entry_path);
        if let Some(link) = &record.symlink {
            let _ = std::fs::remove_file(link);
        }
        return Err(io_err(dir, err));
    }
    Ok(())
}

/// Lo importado toma nombre y versión de su `.desktop`. El nombre solo si su lanzador no choca con
/// el de otra instalada.
fn apply_desktop_metadata(record: &mut store::Record, desktop: &str, apps: &Path) {
    let (name, version) = import::desktop_metadata(desktop);
    if let Some(version) = version {
        record.version = Some(version);
    }
    if let Some(name) = name.filter(|n| *n != record.name) {
        let renamed = store::Record {
            name,
            ..store::Record::default()
        };
        if store::valid_key(&clean_name(&renamed.name))
            && !store::desktop_entry_path(apps, &renamed).exists()
        {
            record.name = renamed.name;
        }
    }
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
                // También por su id (el directorio), que puede no coincidir con el nombre visible.
                p.display_name.to_lowercase().contains(&text)
                    || p.id.name.to_lowercase().contains(&text)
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
                match is_outdated(&published, &installed.record, &file) {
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
                Some((_, update::UpdateInfo::FixedUrl { url })) => url,
                Some((text, _)) => text,
                None => "—".into(),
            };
            fields.push(field("info.update_source", source));
            // La URL fija tal cual, para que la interfaz la muestre en su campo editable.
            if let Some(url) = &installed.record.update_url {
                fields.push(field("info.update_url", url));
            }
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
        local::import_file(path, ctx).await
    }

    async fn upgrade_from_file(
        &self,
        id: &PackageId,
        path: &Path,
        ctx: &TaskContext,
    ) -> Result<()> {
        let installed = find(id)?;
        ctx.status(gekko_i18n::t!(
            "status-upgrading-name",
            name = installed.record.name.as_str()
        ));
        local::replace_with_file(installed, path, ctx).await
    }

    async fn set_update_url(&self, id: &PackageId, url: Option<String>) -> Result<()> {
        fixed_url::set(find(id)?, url).await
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
