//! Lo que llega como archivo local: importar una `.AppImage` que el usuario ya tiene y actualizar
//! una instalada con una versión nueva bajada a mano.

use std::path::Path;

use gekko_core::{Error, Result, TaskContext};

use super::{apps_dir, blocking, clean_name, human_size, import, integrate, io_err, root, store};

/// Los `.desktop` son texto corto; esto sobra.
const MAX_DESKTOP_BYTES: u64 = 256 * 1024;
/// Enlaces que se siguen como mucho (`a.png` → `usr/share/icons/…` → …).
const MAX_LINKS: usize = 4;

/// Lee `rel` (relativo a la raíz de la AppImage), extrayéndolo en `work` si hace falta y siguiendo
/// enlaces que no salgan de ella.
pub(super) async fn read_member(file: &Path, work: &Path, rel: &Path, max: u64) -> Option<Vec<u8>> {
    let squash = work.join("squashfs-root");
    let mut rel = rel.to_path_buf();
    for _ in 0..=MAX_LINKS {
        let path = squash.join(&rel);
        if std::fs::symlink_metadata(&path).is_err() {
            import::extract(file, &rel.to_string_lossy(), work).await;
        }
        match import::link_inside(&path) {
            // Un enlace es relativo a su propio directorio.
            Some(target) => rel = rel.parent().unwrap_or(Path::new("")).join(target),
            None => return import::read_inside(&squash, &rel, max),
        }
    }
    None
}

/// El `.desktop` que trae `file` en su raíz (se extrae en `work`, que el llamador borra). Muchas
/// AppImage lo enlazan a `usr/share/applications/…`.
pub(super) async fn embedded_desktop(file: &Path, work: &Path) -> Option<String> {
    import::extract(file, "*.desktop", work).await;
    let entry = import::top_level_desktop(&work.join("squashfs-root"))?;
    let bytes = read_member(file, work, Path::new(entry.file_name()?), MAX_DESKTOP_BYTES).await?;
    String::from_utf8(bytes).ok()
}

fn not_appimage(path: &Path) -> Error {
    Error::Other(gekko_i18n::t!(
        "appimage-not-appimage",
        file = path.display().to_string()
    ))
}

/// Que `path` sea un archivo normal llamado `*.AppImage` que empieza como un ELF. Devuelve su nombre
/// y su tamaño.
fn check_appimage_file(path: &Path) -> Result<(String, u64)> {
    let meta = std::fs::metadata(path).map_err(|err| io_err(path, err))?;
    if !meta.is_file() {
        return Err(not_appimage(path));
    }
    let file_name = path
        .file_name()
        .and_then(|f| f.to_str())
        .filter(|f| import::guess_from_file_name(f).is_some())
        .ok_or_else(|| not_appimage(path))?
        .to_owned();
    let mut magic = [0u8; 4];
    std::io::Read::read_exact(
        &mut std::fs::File::open(path).map_err(|err| io_err(path, err))?,
        &mut magic,
    )
    .map_err(|_| not_appimage(path))?;
    if &magic != b"\x7fELF" {
        return Err(not_appimage(path));
    }
    Ok((file_name, meta.len()))
}

/// Reemplaza la AppImage de `installed` con `path`, una versión nueva que el usuario bajó a mano: se
/// copia junto a la actual, se lee su `.desktop` y se cambia por la vieja (como en `upgrade_one`).
pub(super) async fn replace_with_file(
    installed: store::Installed,
    path: &Path,
    ctx: &TaskContext,
) -> Result<()> {
    let name = installed.record.name.clone();
    let old_file = installed.file.clone().ok_or_else(|| {
        Error::Other(gekko_i18n::t!(
            "appimage-file-missing",
            name = name.as_str()
        ))
    })?;
    let (file_name, size) = check_appimage_file(path)?;
    if std::fs::canonicalize(path).ok() == std::fs::canonicalize(&old_file).ok() {
        return Err(Error::Other(gekko_i18n::t!(
            "appimage-upgrade-file-same",
            file = file_name.as_str()
        )));
    }
    let current = installed
        .record
        .version
        .clone()
        .filter(|v| !import::is_platform(v))
        .unwrap_or_else(|| "-".into());
    let answer = ctx
        .confirm(
            gekko_i18n::t!("appimage-upgrade-file-title", name = name.as_str()),
            gekko_i18n::t!(
                "appimage-upgrade-file-body",
                file = file_name.as_str(),
                size = human_size(size),
                version = current.as_str()
            ),
            Vec::new(),
            false,
        )
        .await?;
    if !answer.accepted {
        return Err(Error::Cancelled);
    }

    let part = installed.dir.join(format!(".{file_name}.part"));
    let work = installed.dir.join(".extract");
    let result = async {
        ctx.substatus(gekko_i18n::t!(
            "appimage-copying",
            file = file_name.as_str()
        ));
        tokio::fs::copy(path, &part)
            .await
            .map_err(|err| io_err(&part, err))?;
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&part, std::fs::Permissions::from_mode(0o755))
                .map_err(|err| io_err(&part, err))?;
        }
        std::fs::create_dir_all(&work).map_err(|err| io_err(&work, err))?;
        let desktop = embedded_desktop(&part, &work).await;
        let icon_name = desktop.as_deref().and_then(import::desktop_icon_name);
        let icon = super::extract_icon(&part, &work, icon_name.as_deref()).await;
        let _ = std::fs::remove_dir_all(&work);
        let (found, version) = desktop
            .as_deref()
            .map(import::desktop_metadata)
            .unwrap_or_default();
        // Si el archivo dice ser otra app, se pregunta; si se acepta, se queda con ese nombre.
        let new_name = found.filter(|f| clean_name(f) != clean_name(&name));
        if let Some(found) = &new_name {
            let answer = ctx
                .confirm(
                    gekko_i18n::t!("appimage-upgrade-file-other-title", name = name.as_str()),
                    gekko_i18n::t!(
                        "appimage-upgrade-file-other-body",
                        found = found.as_str(),
                        name = name.as_str()
                    ),
                    Vec::new(),
                    false,
                )
                .await?;
            if !answer.accepted {
                return Err(Error::Cancelled);
            }
        }
        let version =
            version.or_else(|| import::guess_from_file_name(&file_name).and_then(|g| g.version));
        let shown = version.clone().unwrap_or_else(|| "-".into());
        let apps = apps_dir()?;
        let replacement = Replacement {
            part: part.clone(),
            file_name: file_name.clone(),
            version,
            new_name,
            icon,
        };
        blocking(move || {
            swap_in(&installed, replacement, &apps).map_err(|err| io_err(&installed.dir, err))
        })
        .await?;
        ctx.log(gekko_i18n::t!(
            "appimage-updated-from-to",
            name = name.as_str(),
            from = current.as_str(),
            to = shown.as_str()
        ));
        Ok(())
    }
    .await;
    if result.is_err() {
        let _ = std::fs::remove_file(&part);
        let _ = std::fs::remove_dir_all(&work);
    }
    result
}

/// Lo que trae el archivo nuevo, ya copiado junto a la instalada.
struct Replacement {
    /// La copia (`.<archivo>.part`), que pasa a llamarse `file_name`.
    part: std::path::PathBuf,
    file_name: String,
    version: Option<String>,
    /// El nombre que declara, si el usuario aceptó que es esta app con otro nombre.
    new_name: Option<String>,
    icon: Option<Vec<u8>>,
}

/// Pone el archivo nuevo en lugar del de `installed`: lanzador y symlink apuntan a él, el icono se
/// refresca y `data.json` lleva la versión nueva (y el nombre nuevo, si su lanzador no choca).
fn swap_in(
    installed: &store::Installed,
    replacement: Replacement,
    apps: &Path,
) -> std::io::Result<()> {
    let new_file = installed.dir.join(&replacement.file_name);
    std::fs::rename(&replacement.part, &new_file)?;
    let entry = store::desktop_entry_path(apps, &installed.record);
    if let Some(old_file) = installed.file.as_deref()
        && old_file != new_file
    {
        std::fs::remove_file(old_file)?;
        store::retarget_desktop_entry(&entry, old_file, &new_file)?;
        store::retarget_symlink(installed, &new_file)?;
    }
    let mut record = installed.record.clone();
    record.version = replacement.version;
    if let Some(bytes) = replacement.icon {
        let icon = installed.dir.join(format!(
            "logo.{}",
            import::icon_extension(&bytes).unwrap_or("png")
        ));
        let tmp = installed.dir.join(".logo.tmp");
        std::fs::write(&tmp, bytes)?;
        std::fs::rename(&tmp, &icon)?;
        // Si cambió de formato (png → svg), el viejo sobra; solo si era nuestro.
        if let Some(old) = record.icon_path.as_deref().map(Path::new)
            && old != icon
            && old.parent() == Some(installed.dir.as_path())
        {
            let _ = std::fs::remove_file(old);
        }
        store::set_desktop_icon(&entry, &icon)?;
        record.icon_path = Some(icon.to_string_lossy().into_owned());
    }
    if let Some(name) = replacement.new_name {
        let renamed = store::Record {
            name,
            ..record.clone()
        };
        let new_entry = store::desktop_entry_path(apps, &renamed);
        if store::valid_key(&clean_name(&renamed.name)) && !new_entry.exists() {
            if entry.exists() {
                std::fs::rename(&entry, &new_entry)?;
            }
            record = renamed;
        }
    }
    store::write_record(&installed.dir, &record)
}

/// Importa `path`: copia, lanzador, icono, symlink y `data.json` (ver `import.rs`).
pub(super) async fn import_file(path: &Path, ctx: &TaskContext) -> Result<()> {
    let (file_name, size) = check_appimage_file(path)?;
    let guess = import::guess_from_file_name(&file_name).ok_or_else(|| not_appimage(path))?;

    let root = root()?;
    let apps = apps_dir()?;
    let key = clean_name(&guess.name);
    if !store::valid_key(&key) {
        return Err(not_appimage(path));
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
                size = human_size(size),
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

        integrate(&dir, &installed_file, record, &["Imported"], &apps, ctx).await?;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swap_in_moves_launcher_symlink_and_record_to_the_new_file() {
        let base = std::env::temp_dir().join(format!("gekko-swap-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (dir, apps, bin) = (base.join("linux-x64"), base.join("apps"), base.join("bin"));
        for d in [&dir, &apps, &bin] {
            std::fs::create_dir_all(d).unwrap();
        }
        let old_file = dir.join("linux-x64.AppImage");
        std::fs::write(&old_file, b"viejo").unwrap();
        let old_icon = dir.join("logo.png");
        std::fs::write(&old_icon, b"\x89PNG\r\n\x1a\nviejo").unwrap();
        let link = bin.join("linux-x64");
        std::os::unix::fs::symlink(&old_file, &link).unwrap();
        let record = store::Record {
            name: "linux-x64".into(),
            version: None,
            imported: true,
            symlink: Some(link.to_string_lossy().into_owned()),
            icon_path: Some(old_icon.to_string_lossy().into_owned()),
            ..store::Record::default()
        };
        let entry = store::desktop_entry_path(&apps, &record);
        std::fs::write(
            &entry,
            format!(
                "[Desktop Entry]\nName=Discord Phoenix\nExec=\"{}\" %u\n",
                old_file.display()
            ),
        )
        .unwrap();
        store::write_record(&dir, &record).unwrap();
        let installed = store::find(&base, "linux-x64").unwrap();
        let part = dir.join(".discord-0.2.AppImage.part");
        std::fs::write(&part, b"nuevo").unwrap();

        let svg = b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>".to_vec();
        swap_in(
            &installed,
            Replacement {
                part: part.clone(),
                file_name: "discord-0.2.AppImage".into(),
                version: Some("0.2".into()),
                new_name: Some("Discord Phoenix".into()),
                icon: Some(svg.clone()),
            },
            &apps,
        )
        .unwrap();

        let new_file = dir.join("discord-0.2.AppImage");
        assert_eq!(std::fs::read(&new_file).unwrap(), b"nuevo");
        assert!(!old_file.exists() && !part.exists());
        assert_eq!(std::fs::read_link(&link).unwrap(), new_file);
        let record = store::read_record(&dir).unwrap();
        assert_eq!(record.name, "Discord Phoenix");
        assert_eq!(record.version.as_deref(), Some("0.2"));
        let new_entry = store::desktop_entry_path(&apps, &record);
        assert!(!entry.exists(), "el lanzador viejo se renombra");
        let text = std::fs::read_to_string(new_entry).unwrap();
        assert!(text.contains(&format!("Exec=\"{}\" %u", new_file.display())));
        let new_icon = dir.join("logo.svg");
        assert_eq!(std::fs::read(&new_icon).unwrap(), svg);
        assert!(!old_icon.exists(), "el icono viejo (png) sobra");
        assert!(text.contains(&format!("Icon={}\n", new_icon.display())));
        assert_eq!(
            record.icon_path,
            Some(new_icon.to_string_lossy().into_owned())
        );
        let _ = std::fs::remove_dir_all(&base);
    }
}
