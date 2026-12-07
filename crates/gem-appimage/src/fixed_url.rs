//! Actualizar desde una URL fija que pone el usuario: una que siempre lleva a la última versión
//! (p. ej. `…/installer/download/EpicGamesLauncher-x86_64.AppImage`). Ver `update::UpdateInfo::FixedUrl`.

use gekko_core::{Error, Result};

use super::{blocking, io_err, store, update};

/// Pone (`Some`) o quita (`None`) la URL fija de `installed`. Al ponerla se consulta: tiene que
/// llevar a un `.AppImage`, y si lo publicado mide lo mismo que lo instalado, se da por instalado
/// (con su huella y, si no se sabía, la versión que diga la URL).
pub(super) async fn set(installed: store::Installed, url: Option<String>) -> Result<()> {
    let mut record = installed.record.clone();
    record.update_fingerprint = None;
    record.update_url = None;
    if let Some(url) = url.map(|u| u.trim().to_owned()) {
        if !update::valid_fixed_url(&url) {
            return Err(Error::Other(gekko_i18n::t!(
                "appimage-invalid-update-url",
                url = url.as_str()
            )));
        }
        let resolved = {
            let url = url.clone();
            blocking(move || gekko_core::net::resolve(&url).map_err(Error::Other)).await?
        };
        let is_appimage = update::file_name_from_url(&resolved.url)
            .is_some_and(|f| f.to_ascii_lowercase().ends_with(".appimage"));
        if !is_appimage {
            return Err(Error::Other(gekko_i18n::t!(
                "appimage-update-url-not-appimage",
                url = url.as_str()
            )));
        }
        let local_size = installed
            .file
            .as_deref()
            .and_then(|f| std::fs::metadata(f).ok())
            .map(|m| m.len());
        if resolved.size.is_some() && resolved.size == local_size {
            record.update_fingerprint = Some(update::fingerprint(&resolved));
            if record.version.is_none() {
                record.version = update::version_from_url(&resolved.url);
            }
        }
        record.update_url = Some(url);
    }
    let dir = installed.dir.clone();
    blocking(move || store::write_record(&dir, &record).map_err(|err| io_err(&dir, err))).await
}
