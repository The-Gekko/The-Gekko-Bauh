//! Lo que está publicado para cada AppImage, y el SHA-1 del archivo instalado, con caché en disco.
//!
//! - Lo remoto se guarda una hora: la API de GitHub sin token permite 60 consultas por hora, y la
//!   bandeja revisa cada pocos minutos.
//! - El SHA-1 local se guarda por ruta, tamaño y fecha de modificación: releer 200 MB en cada
//!   revisión no tiene sentido si el archivo no cambió.
//!
//! Todo por `curl`, solo HTTPS (`--proto =https`, también en las redirecciones).

use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};

use crate::update::{self, UpdateInfo};

pub const REMOTE_TTL: Duration = Duration::from_secs(60 * 60);
/// La cabecera de un `.zsync` cabe de sobra en 8 KiB; el resto son sumas de bloques.
const ZSYNC_HEADER_BYTES: &str = "0-8191";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Published {
    pub version: String,
    /// SHA-1 del archivo publicado, si hay un `.zsync` que lo diga.
    pub sha1: Option<String>,
    pub download_url: String,
    pub filename: Option<String>,
    /// Solo con URL fija: a dónde lleva ahora (ver `update::fingerprint`).
    #[serde(default)]
    pub fingerprint: Option<String>,
    /// Tamaño anunciado por el servidor, si lo dijo.
    #[serde(default)]
    pub size: Option<u64>,
}

pub fn cache_dir() -> PathBuf {
    gekko_core::dirs::cache_home()
        .join("gekko-bauh")
        .join("appimage")
}

fn curl(url: &str, range: Option<&str>) -> Result<Vec<u8>, String> {
    gekko_core::net::get(url, range)
}

fn releases(owner: &str, repo: &str, tag: &str) -> Result<update::Release, String> {
    let body = curl(&update::github_api_url(owner, repo, tag), None)?;
    let releases: Vec<update::Release> = if body.trim_ascii_start().starts_with(b"[") {
        serde_json::from_slice(&body)
    } else {
        serde_json::from_slice(&body).map(|r| vec![r])
    }
    .map_err(|err| gekko_i18n::t!("error-unexpected-github-response", error = err.to_string()))?;
    update::pick_release(tag, releases).ok_or_else(|| {
        gekko_i18n::t!(
            "appimage-release-missing",
            repo = format!("{owner}/{repo}"),
            tag = tag
        )
    })
}

fn zsync_sha1(zsync_url: &str) -> Result<update::ZsyncHeader, String> {
    let head = curl(zsync_url, Some(ZSYNC_HEADER_BYTES))?;
    update::parse_zsync_header(&head)
        .ok_or_else(|| gekko_i18n::t!("appimage-invalid-zsync", url = zsync_url))
}

/// Consulta lo publicado ahora mismo (sin caché).
pub fn fetch(info: &UpdateInfo) -> Result<Published, String> {
    match info {
        UpdateInfo::GithubAsset {
            owner,
            repo,
            pattern,
        } => fetch_asset(owner, repo, pattern),
        UpdateInfo::Zsync { url } => fetch_zsync(url, None),
        UpdateInfo::FixedUrl { url } => fetch_fixed(url),
        UpdateInfo::GithubReleases {
            owner,
            repo,
            tag,
            pattern,
        } => {
            let release = releases(owner, repo, tag)?;
            let asset = update::zsync_asset(&release, pattern).ok_or_else(|| {
                gekko_i18n::t!(
                    "appimage-nothing-matches",
                    repo = format!("{owner}/{repo}"),
                    tag = release.tag_name.as_str(),
                    pattern = pattern
                )
            })?;
            fetch_zsync(
                &asset.browser_download_url,
                Some(update::version_from_tag(&release.tag_name)),
            )
        }
    }
}

/// El `.AppImage` del último release que coincide con el patrón, con el SHA-1 de su `.zsync` si
/// lo publicaron.
fn fetch_asset(owner: &str, repo: &str, pattern: &str) -> Result<Published, String> {
    let release = releases(owner, repo, "latest")?;
    // El patrón (`App-*.AppImage`) también atrapa la versión de otra arquitectura
    // (`App-1.2-arm64.AppImage`): entre las que coinciden, la de esta máquina.
    let matching: Vec<update::Asset> = release
        .assets
        .iter()
        .filter(|a| update::glob_match(pattern, &a.name))
        .cloned()
        .collect();
    let asset = crate::catalog::pick_asset(&matching, std::env::consts::ARCH).ok_or_else(|| {
        gekko_i18n::t!(
            "appimage-nothing-matches",
            repo = format!("{owner}/{repo}"),
            tag = release.tag_name.as_str(),
            pattern = pattern
        )
    })?;
    if !asset.browser_download_url.starts_with("https://") {
        return Err(gekko_i18n::t!(
            "appimage-not-https",
            name = asset.name.as_str()
        ));
    }
    let sha1 = match update::sibling_zsync(&release, &asset.name) {
        Some(zsync) => Some(zsync_sha1(&zsync.browser_download_url)?.sha1),
        None => None,
    };
    Ok(Published {
        version: update::version_from_tag(&release.tag_name),
        sha1,
        download_url: asset.browser_download_url.clone(),
        filename: Some(asset.name.clone()),
        fingerprint: None,
        size: None,
    })
}

/// La AppImage del último release de `dueño/repo` para `arch`, con el SHA-1 de su `.zsync` si lo
/// publicaron. Para instalar desde el catálogo de AppImageHub.
pub fn latest_appimage(owner: &str, repo: &str, arch: &str) -> Result<Published, String> {
    let release = releases(owner, repo, "latest")?;
    let asset = crate::catalog::pick_asset(&release.assets, arch).ok_or_else(|| {
        gekko_i18n::t!(
            "appimage-no-asset",
            repo = format!("{owner}/{repo}"),
            arch = arch
        )
    })?;
    if !asset.browser_download_url.starts_with("https://") {
        return Err(gekko_i18n::t!(
            "appimage-not-https",
            name = asset.name.as_str()
        ));
    }
    let sha1 = match update::sibling_zsync(&release, &asset.name) {
        Some(zsync) => Some(zsync_sha1(&zsync.browser_download_url)?.sha1),
        None => None,
    };
    Ok(Published {
        version: update::version_from_tag(&release.tag_name),
        sha1,
        download_url: asset.browser_download_url.clone(),
        filename: Some(asset.name.clone()),
        fingerprint: None,
        size: None,
    })
}

/// A dónde lleva ahora una URL fija, sin descargar nada.
fn fetch_fixed(url: &str) -> Result<Published, String> {
    let resolved = gekko_core::net::resolve(url)?;
    Ok(Published {
        version: update::version_from_url(&resolved.url).unwrap_or_else(|| "-".into()),
        sha1: None,
        download_url: resolved.url.clone(),
        filename: update::file_name_from_url(&resolved.url),
        fingerprint: Some(update::fingerprint(&resolved)),
        size: resolved.size,
    })
}

fn fetch_zsync(zsync_url: &str, version: Option<String>) -> Result<Published, String> {
    let header = zsync_sha1(zsync_url)?;
    let download_url = update::resolve_download_url(zsync_url, &header)
        .ok_or_else(|| gekko_i18n::t!("appimage-not-https", name = zsync_url))?;
    let version = version
        .or_else(|| header.filename.clone())
        .unwrap_or_else(|| header.sha1[..10].to_owned());
    Ok(Published {
        version,
        sha1: Some(header.sha1),
        download_url,
        filename: header.filename,
        fingerprint: None,
        size: None,
    })
}

#[derive(Default, Serialize, Deserialize)]
struct RemoteCache {
    entries: BTreeMap<String, (u64, Published)>,
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn read_json<T: for<'de> Deserialize<'de> + Default>(path: &Path) -> T {
    std::fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

fn write_json<T: Serialize>(path: &Path, value: &T) {
    let Some(dir) = path.parent() else { return };
    let tmp = path.with_extension("tmp");
    let ok = std::fs::create_dir_all(dir).is_ok()
        && serde_json::to_vec(value)
            .ok()
            .is_some_and(|bytes| std::fs::write(&tmp, bytes).is_ok());
    if ok {
        let _ = std::fs::rename(tmp, path);
    }
}

/// Lo publicado, desde la caché si se consultó hace menos de `ttl`.
pub fn published(info_text: &str, info: &UpdateInfo, ttl: Duration) -> Result<Published, String> {
    let path = cache_dir().join("published.json");
    let mut cache: RemoteCache = read_json(&path);
    let now = now_secs();
    if let Some((at, value)) = cache.entries.get(info_text)
        && now.saturating_sub(*at) < ttl.as_secs()
    {
        return Ok(value.clone());
    }
    let value = fetch(info)?;
    cache
        .entries
        .insert(info_text.to_owned(), (now, value.clone()));
    write_json(&path, &cache);
    Ok(value)
}

#[derive(Default, Serialize, Deserialize)]
struct HashCache {
    /// ruta → (tamaño, mtime en segundos, sha1)
    entries: BTreeMap<String, (u64, u64, String)>,
}

pub fn sha1_file(path: &Path) -> std::io::Result<String> {
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha1::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

/// SHA-1 del archivo instalado, recalculado solo si cambió su tamaño o su fecha.
pub fn local_sha1(path: &Path) -> std::io::Result<String> {
    let meta = std::fs::metadata(path)?;
    let size = meta.len();
    let mtime = meta
        .modified()?
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let cache_path = cache_dir().join("sha1.json");
    let mut cache: HashCache = read_json(&cache_path);
    let key = path.to_string_lossy().into_owned();
    if let Some((s, m, sha1)) = cache.entries.get(&key)
        && *s == size
        && *m == mtime
    {
        return Ok(sha1.clone());
    }
    let sha1 = sha1_file(path)?;
    // Sin entradas de archivos que ya no existen.
    cache.entries.retain(|p, _| Path::new(p).exists());
    cache.entries.insert(key, (size, mtime, sha1.clone()));
    write_json(&cache_path, &cache);
    Ok(sha1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha1_of_a_file() {
        let path = std::env::temp_dir().join(format!("gekko-sha1-{}", std::process::id()));
        std::fs::write(&path, b"abc").unwrap();
        assert_eq!(
            sha1_file(&path).unwrap(),
            "a9993e364706816aba3e25717850c26c9cd0d89d"
        );
        let _ = std::fs::remove_file(path);
    }

    /// Contra GitHub de verdad: `cargo test -p gem-appimage -- --ignored --nocapture`.
    #[test]
    #[ignore = "consulta GitHub"]
    fn fetches_a_real_release() {
        let info = update::parse(
            "gh-releases-zsync|localsend|localsend|latest|LocalSend-*-linux-x86-64.AppImage.zsync",
        )
        .unwrap();
        let published = fetch(&info).unwrap();
        println!("{published:?}");
        assert_eq!(published.sha1.map(|s| s.len()), Some(40));
        assert!(published.download_url.starts_with("https://"));
    }
}
