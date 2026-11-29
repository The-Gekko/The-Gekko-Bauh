//! ¿Hace falta sincronizar el índice de los repositorios de Solus (`eopkg ur`)?
//!
//! Port de `bauh/gems/eopkg/index.py`. `eopkg list-upgrades` no consulta la red: responde con el
//! índice que dejó el último `eopkg ur` en `/var/lib/eopkg/index`. Si nadie sincroniza, dice
//! «No packages to upgrade.» aunque Solus haya publicado paquetes ese mismo día.
//!
//! La comprobación que manda no necesita root: el mirror publica junto al índice su SHA-1
//! (`<uri>.sha1sum`), y se compara con el SHA-1 del índice local. Es lo mismo que hace eopkg
//! (`pisi/file.py`). Si no se puede comprobar (sin red), vale la fecha de la última
//! sincronización: la marca de gekko-bauh o la de los ficheros del índice, la más reciente.
//!
//! Diferencia con la versión Python: allí el respaldo era «una vez por día natural»; aquí es
//! «una vez cada 24 h», para no depender de la zona horaria.

use sha1::{Digest, Sha1};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

pub const INDEX_DIR: &str = "/var/lib/eopkg/index";
/// Solo los ficheros del índice propiamente dicho prueban una descarga terminada.
const INDEX_FILE_PREFIX: &str = "eopkg-index";
/// eopkg descarga a un fichero aparte y lo renombra al terminar: un parcial es una descarga a medias.
const PARTIAL_SUFFIXES: [&str; 2] = [".part", ".tmp"];
/// Un reloj mal puesto puede fechar el índice en el futuro: se tolera un día y lo demás se ignora.
const CLOCK_SKEW_TOLERANCE: Duration = Duration::from_secs(86_400);
/// Sin comprobación remota, se sincroniza si la última vez fue hace más de esto.
pub const MAX_AGE_WITHOUT_REMOTE: Duration = Duration::from_secs(86_400);
const URI_FILE: &str = "uri";
const SHA1SUM_SUFFIX: &str = ".sha1sum";

pub fn sync_stamp() -> PathBuf {
    let base = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")))
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    base.join("gekko-bauh").join("eopkg").join("repo_sync")
}

/// Marca de gekko-bauh: segundos desde la época, como la escribe la versión Python.
fn stamp_time(stamp: &Path) -> Option<SystemTime> {
    let secs: u64 = std::fs::read_to_string(stamp).ok()?.trim().parse().ok()?;
    SystemTime::UNIX_EPOCH.checked_add(Duration::from_secs(secs))
}

/// Fecha del último `eopkg ur` correcto según los ficheros del índice. Solo cuentan los
/// `eopkg-index*` terminados: `uri` se reescribe antes de descargar, así que un `ur` que falla lo
/// dejaría con la fecha de hoy.
fn index_time(index_dir: &Path, now: SystemTime) -> Option<SystemTime> {
    let limit = now + CLOCK_SKEW_TOLERANCE;
    let mut newest: Option<SystemTime> = None;
    let mut dirs = vec![index_dir.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                dirs.push(path);
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.starts_with(INDEX_FILE_PREFIX)
                || PARTIAL_SUFFIXES.iter().any(|s| name.ends_with(s))
            {
                continue;
            }
            let Ok(modified) = entry.metadata().and_then(|m| m.modified()) else {
                continue;
            };
            if modified > limit {
                continue;
            }
            newest = Some(newest.map_or(modified, |n| n.max(modified)));
        }
    }
    newest
}

pub fn last_sync(index_dir: &Path, stamp: &Path, now: SystemTime) -> Option<SystemTime> {
    [stamp_time(stamp), index_time(index_dir, now)]
        .into_iter()
        .flatten()
        .max()
}

/// Repositorios con índice: `(directorio, uri)`.
pub fn repositories(index_dir: &Path) -> Vec<(PathBuf, String)> {
    let Ok(entries) = std::fs::read_dir(index_dir) else {
        return Vec::new();
    };
    let mut repos: Vec<(PathBuf, String)> = entries
        .flatten()
        .filter_map(|entry| {
            let dir = entry.path();
            let uri = std::fs::read_to_string(dir.join(URI_FILE)).ok()?;
            let uri = uri.trim().to_string();
            (!uri.is_empty()).then_some((dir, uri))
        })
        .collect();
    repos.sort();
    repos
}

/// SHA-1 del índice descargado, calculado sobre el propio fichero (el `.sha1sum` local no sirve:
/// eopkg lo reescribe antes de descargar).
pub fn local_sha1(repo_dir: &Path, uri: &str) -> Option<String> {
    let file_name = uri.rsplit('/').next()?;
    let data = std::fs::read(repo_dir.join(file_name)).ok()?;
    Some(format!("{:x}", Sha1::digest(&data)))
}

/// URL del hash remoto, o `None` para esquemas que no se saben consultar.
pub fn sha1sum_url(uri: &str) -> Option<String> {
    if uri.starts_with("http://") || uri.starts_with("https://") || uri.starts_with("file://") {
        Some(format!("{uri}{SHA1SUM_SUFFIX}"))
    } else if uri.starts_with('/') {
        Some(format!("file://{uri}{SHA1SUM_SUFFIX}"))
    } else {
        None
    }
}

/// El primer campo de un `.sha1sum`, si es un SHA-1 válido.
pub fn parse_sha1sum(text: &str) -> Option<String> {
    let word = text.split_whitespace().next()?.to_lowercase();
    (word.len() == 40 && word.chars().all(|c| c.is_ascii_hexdigit())).then_some(word)
}

/// ¿Algún repositorio publicó un índice distinto del local? `None` si no se pudo comprobar.
/// `fetch` descarga una URL de `.sha1sum` (inyectado para probarlo sin red).
pub fn remote_changed(
    index_dir: &Path,
    mut fetch: impl FnMut(&str) -> Option<String>,
) -> Option<bool> {
    let repos = repositories(index_dir);
    if repos.is_empty() {
        return None;
    }
    let mut result = Some(false);
    for (dir, uri) in repos {
        let remote = sha1sum_url(&uri)
            .and_then(|url| fetch(&url))
            .and_then(|t| parse_sha1sum(&t));
        match remote {
            None => result = None,
            Some(remote) if Some(&remote) != local_sha1(&dir, &uri).as_ref() => return Some(true),
            Some(_) => {}
        }
    }
    result
}

/// Decisión final: manda la comprobación remota; sin ella, la edad de la última sincronización.
pub fn should_sync(remote: Option<bool>, last: Option<SystemTime>, now: SystemTime) -> bool {
    if let Some(changed) = remote {
        return changed;
    }
    match last {
        None => true,
        // Una fecha futura (reloj mal puesto) también obliga: mejor una consulta de más.
        Some(last) => now
            .duration_since(last)
            .map_or(true, |age| age >= MAX_AGE_WITHOUT_REMOTE),
    }
}

/// Anota que los repositorios acaban de sincronizarse.
pub fn register_sync(stamp: &Path, now: SystemTime) -> std::io::Result<()> {
    if let Some(dir) = stamp.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let secs = now
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    std::fs::write(stamp, secs.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("gem-eopkg-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn repo(index: &Path, name: &str, content: &[u8]) -> String {
        let dir = index.join(name);
        std::fs::create_dir_all(&dir).unwrap();
        let uri = format!("https://cdn.example/{name}/eopkg-index.xml.xz");
        std::fs::write(dir.join("uri"), &uri).unwrap();
        std::fs::write(dir.join("eopkg-index.xml.xz"), content).unwrap();
        uri
    }

    fn sha1_hex(data: &[u8]) -> String {
        format!("{:x}", Sha1::digest(data))
    }

    #[test]
    fn remote_hash_decides_when_it_is_reachable() {
        let index = temp("remote");
        repo(&index, "Solus", b"indice viejo");
        let same = sha1_hex(b"indice viejo");
        let other = sha1_hex(b"indice nuevo");
        assert_eq!(
            remote_changed(&index, |_| Some(format!("{same}  eopkg-index.xml.xz"))),
            Some(false)
        );
        assert_eq!(remote_changed(&index, |_| Some(other.clone())), Some(true));
        assert_eq!(remote_changed(&index, |_| None), None, "sin red no se sabe");
        assert_eq!(remote_changed(&index, |_| Some("basura".into())), None);
        let _ = std::fs::remove_dir_all(&index);
    }

    #[test]
    fn no_repositories_means_unknown() {
        let index = temp("empty");
        assert_eq!(remote_changed(&index, |_| Some(String::new())), None);
        let _ = std::fs::remove_dir_all(&index);
    }

    #[test]
    fn sha1sum_urls_and_parsing() {
        assert_eq!(
            sha1sum_url("https://cdn.getsol.us/repo/shannon/eopkg-index.xml.xz").as_deref(),
            Some("https://cdn.getsol.us/repo/shannon/eopkg-index.xml.xz.sha1sum")
        );
        assert_eq!(
            sha1sum_url("/srv/repo/eopkg-index.xml.xz").as_deref(),
            Some("file:///srv/repo/eopkg-index.xml.xz.sha1sum")
        );
        assert_eq!(sha1sum_url("ftp://x/y"), None);
        let hash = "a".repeat(40);
        assert_eq!(parse_sha1sum(&format!("{hash}\n")), Some(hash));
        assert_eq!(parse_sha1sum("xyz"), None);
    }

    #[test]
    fn last_sync_ignores_partial_downloads_uri_and_future_dates() {
        let index = temp("dates");
        let dir = index.join("Solus");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("uri"), "https://x/eopkg-index.xml.xz").unwrap();
        std::fs::write(dir.join("eopkg-index.xml.xz.part"), b"").unwrap();
        let stamp = index.join("stamp");
        let now = SystemTime::now();
        assert_eq!(
            last_sync(&index, &stamp, now),
            None,
            "ni `uri` ni el parcial cuentan"
        );

        std::fs::write(dir.join("eopkg-index.xml.xz"), b"").unwrap();
        assert!(last_sync(&index, &stamp, now).is_some());

        let past = now - Duration::from_secs(3 * 86_400);
        // Con «ahora» tres días atrás, el fichero recién escrito queda en el futuro y se ignora.
        assert_eq!(last_sync(&index, &stamp, past), None);
        let _ = std::fs::remove_dir_all(&index);
    }

    #[test]
    fn stamp_round_trip_and_garbage() {
        let index = temp("stamp");
        let stamp = index.join("eopkg").join("repo_sync");
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000);
        register_sync(&stamp, now).unwrap();
        assert_eq!(stamp_time(&stamp), Some(now));
        std::fs::write(&stamp, "99999999999999999999").unwrap();
        assert_eq!(stamp_time(&stamp), None, "una marca absurda no rompe nada");
        let _ = std::fs::remove_dir_all(&index);
    }

    #[test]
    fn decision_prefers_remote_then_age() {
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000);
        let hour_ago = now - Duration::from_secs(3600);
        let two_days_ago = now - Duration::from_secs(2 * 86_400);
        assert!(
            !should_sync(Some(false), Some(two_days_ago), now),
            "el mirror coincide"
        );
        assert!(
            should_sync(Some(true), Some(hour_ago), now),
            "el mirror publicó algo nuevo"
        );
        assert!(!should_sync(None, Some(hour_ago), now));
        assert!(should_sync(None, Some(two_days_ago), now));
        assert!(should_sync(None, None, now), "nunca se sincronizó");
        assert!(
            should_sync(None, Some(now + Duration::from_secs(3600)), now),
            "fecha futura"
        );
    }
}
