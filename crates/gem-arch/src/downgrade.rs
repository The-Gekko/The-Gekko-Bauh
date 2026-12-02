//! Volver a una versión anterior de un paquete de Arch.
//!
//! El archivo se busca, en este orden:
//! 1. en las cachés locales: la de pacman (`CacheDir`) y, para el AUR, la de compilaciones de gekko-bauh;
//! 2. en el Arch Linux Archive (`archive.archlinux.org`), solo para paquetes de los repos oficiales.
//!    Se descarga junto con su `.sig`, así `pacman -U` comprueba la firma (`LocalFileSigLevel`) antes de
//!    instalar.
//!
//! La versión sale del historial (`pacman.log`), así que suelen ser versiones que el sistema ya tuvo.

use gekko_core::{Error, Result, TaskContext};
use gekko_helper::ops::validate_name;
use std::path::{Path, PathBuf};
use tokio::process::Command;

const ARCHIVE: &str = "https://archive.archlinux.org/packages";
/// Repositorios oficiales: solo ellos están en el Arch Linux Archive.
const OFFICIAL_REPOS: [&str; 4] = ["core", "extra", "multilib", "testing"];
const EXTENSIONS: [&str; 2] = ["zst", "xz"];

/// `(pkgname, pkgver-pkgrel)` de `/ruta/foo-bar-2:1.0-3-x86_64.pkg.tar.zst`. Arquitectura, pkgrel y
/// pkgver nunca llevan guiones, así que se cortan desde la derecha.
pub fn parse_pkg_file(path: &str) -> Option<(&str, String)> {
    let file = path.rsplit('/').next()?;
    if file.ends_with(".sig") {
        return None;
    }
    let stem = file.split(".pkg.tar").next()?;
    let mut parts = stem.rsplitn(4, '-');
    let (_arch, rel, ver, name) = (parts.next()?, parts.next()?, parts.next()?, parts.next()?);
    (!name.is_empty()).then(|| (name, format!("{ver}-{rel}")))
}

/// Primer archivo de `name` en `version` dentro de `dirs`.
pub fn find_cached(dirs: &[PathBuf], name: &str, version: &str) -> Option<PathBuf> {
    dirs.iter().find_map(|dir| {
        let entries = std::fs::read_dir(dir).ok()?;
        entries.flatten().map(|e| e.path()).find(|path| {
            path.to_str()
                .and_then(parse_pkg_file)
                .is_some_and(|(n, v)| n == name && v == version)
        })
    })
}

/// URLs candidatas en el Arch Linux Archive, de la más probable a la menos.
pub fn archive_urls(name: &str, version: &str, arch: &str) -> Vec<String> {
    let Some(initial) = name.chars().next() else {
        return Vec::new();
    };
    let mut urls = Vec::new();
    for arch in [arch, "any"] {
        for ext in EXTENSIONS {
            urls.push(format!(
                "{ARCHIVE}/{initial}/{name}/{name}-{version}-{arch}.pkg.tar.{ext}"
            ));
        }
    }
    urls
}

pub fn is_official_repo(origin: &str) -> bool {
    OFFICIAL_REPOS.contains(&origin)
}

pub fn download_dir() -> PathBuf {
    let base = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")))
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    base.join("gekko-bauh").join("downgrade")
}

async fn curl(url: &str, dest: &Path) -> std::io::Result<bool> {
    let status = Command::new("curl")
        .args([
            "--fail",
            "--location",
            "--silent",
            "--show-error",
            "--output",
        ])
        .arg(dest)
        .arg(url)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .await?;
    Ok(status.success())
}

/// Descarga `name` `version` y su firma a `dir`. Devuelve la ruta del paquete.
pub async fn download(
    name: &str,
    version: &str,
    arch: &str,
    dir: &Path,
    ctx: &TaskContext,
) -> Result<PathBuf> {
    validate_name(name).map_err(|err| Error::Other(err.to_string()))?;
    if version.contains('/') || version.contains("..") {
        return Err(Error::Other(gekko_i18n::t!(
            "arch-invalid-version",
            version = format!("{version:?}")
        )));
    }
    std::fs::create_dir_all(dir)
        .map_err(|err| Error::Other(format!("{}: {err}", dir.display())))?;
    for url in archive_urls(name, version, arch) {
        ctx.check_cancelled()?;
        let file = url.rsplit('/').next().unwrap_or(name);
        let dest = dir.join(file);
        let sig = dir.join(format!("{file}.sig"));
        ctx.log(gekko_i18n::t!("arch-archive-trying", url = url.as_str()));
        let io = |err: std::io::Error| Error::Command {
            command: "curl".into(),
            message: err.to_string(),
        };
        if !curl(&url, &dest).await.map_err(io)? {
            let _ = std::fs::remove_file(&dest);
            continue;
        }
        // Sin firma no se instala: es lo que garantiza que el paquete del archivo es el original.
        if !curl(&format!("{url}.sig"), &sig).await.map_err(io)? {
            let _ = std::fs::remove_file(&dest);
            let _ = std::fs::remove_file(&sig);
            return Err(Error::Other(gekko_i18n::t!(
                "arch-archive-no-signature",
                name = name,
                version = version
            )));
        }
        ctx.log(gekko_i18n::t!(
            "arch-archive-downloaded",
            path = dest.display().to_string()
        ));
        return Ok(dest);
    }
    Err(Error::Other(gekko_i18n::t!(
        "arch-archive-missing",
        name = name,
        version = version
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_names_versions_and_epochs() {
        assert_eq!(
            parse_pkg_file("/var/cache/pacman/pkg/ffmpeg-2:9.1-1-x86_64.pkg.tar.zst"),
            Some(("ffmpeg", "2:9.1-1".to_string()))
        );
        assert_eq!(
            parse_pkg_file("lib32-mesa-1:26.3.1-3-x86_64.pkg.tar.xz"),
            Some(("lib32-mesa", "1:26.3.1-3".to_string()))
        );
        assert_eq!(
            parse_pkg_file("/x/ffmpeg-2:9.1-1-x86_64.pkg.tar.zst.sig"),
            None
        );
        assert_eq!(parse_pkg_file("/x/raro.pkg.tar.zst"), None);
    }

    #[test]
    fn finds_the_exact_version_in_cache_dirs() {
        let dir = std::env::temp_dir().join(format!("gem-arch-cache-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for f in [
            "neovim-0.10.2-1-x86_64.pkg.tar.zst",
            "neovim-0.10.1-1-x86_64.pkg.tar.zst",
            "neovim-0.10.1-1-x86_64.pkg.tar.zst.sig",
            "neovim-qt-0.10.1-1-x86_64.pkg.tar.zst",
        ] {
            std::fs::write(dir.join(f), b"").unwrap();
        }
        let dirs = vec![PathBuf::from("/no/existe"), dir.clone()];
        assert_eq!(
            find_cached(&dirs, "neovim", "0.10.1-1"),
            Some(dir.join("neovim-0.10.1-1-x86_64.pkg.tar.zst"))
        );
        assert_eq!(find_cached(&dirs, "neovim", "0.9.0-1"), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn archive_urls_try_arch_then_any() {
        let urls = archive_urls("ffmpeg", "2:9.1-1", "x86_64");
        assert_eq!(
            urls[0],
            "https://archive.archlinux.org/packages/f/ffmpeg/ffmpeg-2:9.1-1-x86_64.pkg.tar.zst"
        );
        assert!(urls.iter().any(|u| u.ends_with("-any.pkg.tar.zst")));
        assert!(urls.iter().any(|u| u.ends_with(".pkg.tar.xz")));
    }

    #[test]
    fn only_official_repos_are_archived() {
        assert!(is_official_repo("extra"));
        assert!(!is_official_repo("chaotic-aur"));
        assert!(!is_official_repo("aur"));
    }
}

#[cfg(test)]
mod real_tests {
    use super::*;

    /// Descarga de verdad del Arch Linux Archive, sin instalar nada:
    /// `cargo test -p gem-arch downloads_from -- --ignored --nocapture`.
    #[tokio::test]
    #[ignore = "descarga del Arch Linux Archive"]
    async fn downloads_from_the_arch_archive_with_signature() {
        let dir = std::env::temp_dir().join(format!("gem-arch-ala-{}", std::process::id()));
        let ctx = gekko_core::TaskContext::detached();
        let file = download("sl", "5.05-6", "x86_64", &dir, &ctx)
            .await
            .unwrap();
        let sig = PathBuf::from(format!("{}.sig", file.display()));
        println!(
            "{} ({} bytes) + {}",
            file.display(),
            std::fs::metadata(&file).unwrap().len(),
            sig.display()
        );
        assert!(sig.is_file());
        let missing = download("sl", "0.0-1", "x86_64", &dir, &ctx)
            .await
            .unwrap_err();
        assert!(missing.to_string().contains("no está"), "{missing}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
