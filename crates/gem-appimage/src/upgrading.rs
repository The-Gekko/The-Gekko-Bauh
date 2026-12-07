//! Actualizar desde la red: de dónde se actualiza cada instalada, si lo publicado es más nuevo, y
//! descargarlo, comprobarlo y ponerlo en su lugar.

use std::path::Path;

use gekko_core::{Error, Result, TaskContext};

use super::{apps_dir, blocking, io_err, remote, store, update};
use crate::elf;

/// Cómo se actualiza esta instalada, con una clave para la caché de lo publicado:
/// 1. la URL fija que puso el usuario (lo explícito manda);
/// 2. lo que dice su archivo (`.upd_info`);
/// 3. si no dice nada útil (vacío, `guess`…), lo que se deduce de la URL con que se descargó.
pub(super) fn update_info(installed: &store::Installed) -> Option<(String, update::UpdateInfo)> {
    if let Some(url) = installed
        .record
        .update_url
        .as_deref()
        .filter(|u| update::valid_fixed_url(u))
    {
        return Some((
            format!("fixed|{url}"),
            update::UpdateInfo::FixedUrl {
                url: url.to_owned(),
            },
        ));
    }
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
///
/// Con URL fija, se compara a dónde lleva con lo que guardó la última instalación; si nunca se
/// guardó, el tamaño anunciado con el del archivo.
pub(super) fn is_outdated(
    published: &remote::Published,
    record: &store::Record,
    file: &Path,
) -> std::io::Result<bool> {
    if let Some(remote) = &published.fingerprint {
        return Ok(match &record.update_fingerprint {
            Some(local) => local != remote,
            None => published.size != Some(std::fs::metadata(file)?.len()),
        });
    }
    match &published.sha1 {
        Some(sha1) => Ok(remote::local_sha1(file)? != *sha1),
        None => {
            Ok(published.filename.as_deref() != file.file_name().and_then(|name| name.to_str()))
        }
    }
}
/// El nombre del archivo nuevo: del `.zsync` o de la URL. Un solo componente, terminado en
/// `.AppImage`, que no empiece con punto.
pub(super) fn new_file_name(published: &remote::Published) -> Option<String> {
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
pub(super) async fn download(url: &str, dest: &Path, ctx: &TaskContext) -> Result<()> {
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
pub(super) async fn verify_download(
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
pub(super) async fn upgrade_one(installed: store::Installed, ctx: &TaskContext) -> Result<()> {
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
        let record = installed.record.clone();
        blocking(move || is_outdated(&published, &record, &file).map_err(|err| io_err(&file, err)))
            .await?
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
    // Sin SHA-1 (URL fija), al menos que llegue entero.
    if let Some(expected) = published.size
        && std::fs::metadata(&part).map(|m| m.len()).ok() != Some(expected)
    {
        let _ = std::fs::remove_file(&part);
        return Err(Error::Other(gekko_i18n::t!(
            "appimage-size-mismatch",
            file = file_name.as_str()
        )));
    }

    // Lo bajado tiene que ser un ejecutable: una URL que de pronto sirve una página no reemplaza nada.
    let mut magic = [0u8; 4];
    let is_elf = std::fs::File::open(&part)
        .and_then(|mut f| std::io::Read::read_exact(&mut f, &mut magic))
        .is_ok()
        && &magic == b"\x7fELF";
    if !is_elf {
        let _ = std::fs::remove_file(&part);
        return Err(Error::Other(gekko_i18n::t!(
            "appimage-not-appimage",
            file = file_name.as_str()
        )));
    }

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
        record.version = Some(published.version).filter(|v| v != "-");
        record.url_download = Some(published.download_url);
        if published.fingerprint.is_some() {
            record.update_fingerprint = published.fingerprint;
        }
        store::write_record(&installed.dir, &record).map_err(|err| io_err(&installed.dir, err))
    })
    .await?;
    ctx.log(gekko_i18n::t!("appimage-updated", name = name.as_str()));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_urls_compare_fingerprints_or_sizes() {
        let file = std::env::temp_dir().join(format!("gekko-outdated-{}", std::process::id()));
        std::fs::write(&file, b"12345").unwrap();
        let published = |fingerprint: &str, size: u64| remote::Published {
            version: "2".into(),
            sha1: None,
            download_url: "https://x/App.AppImage".into(),
            filename: Some("App.AppImage".into()),
            fingerprint: Some(fingerprint.into()),
            size: Some(size),
        };
        let record = |fingerprint: Option<&str>| store::Record {
            name: "App".into(),
            update_fingerprint: fingerprint.map(str::to_owned),
            ..store::Record::default()
        };
        let outdated = |p: &remote::Published, r: &store::Record| is_outdated(p, r, &file).unwrap();
        assert!(
            !outdated(&published("a", 9), &record(Some("a"))),
            "misma huella"
        );
        assert!(
            outdated(&published("b", 5), &record(Some("a"))),
            "otra huella"
        );
        assert!(
            !outdated(&published("b", 5), &record(None)),
            "sin huella: mismo tamaño"
        );
        assert!(
            outdated(&published("b", 9), &record(None)),
            "sin huella: otro tamaño"
        );
        let _ = std::fs::remove_file(&file);
    }

    #[test]
    fn new_file_names_are_single_components() {
        let published = |filename: Option<&str>, url: &str| remote::Published {
            version: "1".into(),
            sha1: None,
            download_url: url.into(),
            filename: filename.map(str::to_owned),
            fingerprint: None,
            size: None,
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
}
