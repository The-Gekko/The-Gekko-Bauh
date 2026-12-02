//! Lecturas de libalpm. Todo aquí es bloqueante y se ejecuta dentro de `spawn_blocking`:
//! el handle de alpm no es `Send`, así que se abre, se usa y se cierra en el mismo hilo,
//! y hacia afuera solo salen datos propios (`LocalPkg`, `RepoPkg`).

use alpm::Alpm;
use alpm_utils::alpm_with_conf;
use pacmanconf::Config;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// Paquete instalado, con lo que hay de él en los repositorios configurados.
#[derive(Debug, Clone, PartialEq)]
pub struct LocalPkg {
    pub name: String,
    pub version: String,
    pub desc: Option<String>,
    pub url: Option<String>,
    pub licenses: Vec<String>,
    pub installed_size: u64,
    /// Repositorio que lo ofrece (`core`, `extra`, `chaotic-aur`…); `None` si es foráneo (AUR o local).
    pub repo: Option<String>,
    /// Versión en ese repositorio.
    pub repo_version: Option<String>,
    /// Trae algún `.desktop` en `usr/share/applications`.
    pub has_desktop_entry: bool,
    /// `Icon=` de su `.desktop`: un nombre del tema de iconos (`firefox`) o una ruta absoluta.
    pub icon: Option<String>,
}

/// Paquete de un repositorio de pacman.
#[derive(Debug, Clone, PartialEq)]
pub struct RepoPkg {
    pub name: String,
    pub repo: String,
    pub version: String,
    pub desc: Option<String>,
    pub url: Option<String>,
    pub licenses: Vec<String>,
    pub installed_size: u64,
    pub depends: Vec<String>,
    pub packager: Option<String>,
    pub build_date: i64,
    /// Versión instalada, si lo está.
    pub installed_version: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DbError(pub String);

impl std::fmt::Display for DbError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<alpm::Error> for DbError {
    fn from(err: alpm::Error) -> Self {
        DbError(format!("libalpm: {err}"))
    }
}

pub type DbResult<T> = Result<T, DbError>;

pub fn load_config() -> DbResult<Config> {
    Config::new().map_err(|err| {
        DbError(gekko_i18n::t!(
            "arch-pacman-conf-unreadable",
            error = err.to_string()
        ))
    })
}

/// Handle sobre las bases de datos del sistema, tal como las dejó el último `pacman -Sy`.
pub fn system_handle(conf: &Config) -> DbResult<Alpm> {
    Ok(alpm_with_conf(conf)?)
}

/// Handle sobre una copia de las bases de sync recién descargada en `cache_dir`, sin root,
/// igual que `checkupdates`: `cache_dir/local` apunta a la base local del sistema y
/// `cache_dir/sync` se actualiza desde los mirrors.
///
/// Si la copia se sincronizó hace menos de `max_age`, no se vuelve a consultar a los mirrors:
/// aun sin descargar nada, preguntar a cada repo (y por su `.db.sig`) cuesta varios segundos de red.
pub fn fresh_handle(conf: &Config, cache_dir: &Path, max_age: Duration) -> DbResult<Alpm> {
    prepare_fresh_dbpath(conf, cache_dir)?;
    let mut fresh = conf.clone();
    fresh.db_path = cache_dir.to_string_lossy().into_owned();
    let mut handle = alpm_with_conf(&fresh)?;
    let stamp = cache_dir.join(SYNC_STAMP);
    if !synced_within(&stamp, max_age)
        && let Some(_guard) = claim_sync(cache_dir)
            .map_err(|err| DbError(format!("{}: {err}", cache_dir.display())))?
    {
        handle.syncdbs_mut().update(false)?;
        std::fs::write(&stamp, b"")
            .map_err(|err| DbError(format!("{}: {err}", stamp.display())))?;
    }
    Ok(handle)
}

/// Candado propio (`flock`) de la copia de sincronización. El `db.lck` de libalpm se queda en disco
/// si el proceso muere a media descarga y a partir de ahí toda sincronización falla; el `flock` lo
/// suelta el kernel. Como esta copia solo la usa gekko-bauh, si conseguimos el `flock` cualquier
/// `db.lck` que haya es huérfano y se quita.
///
/// `None`: otro proceso de gekko-bauh está sincronizando ahora; se usa la copia como está.
fn claim_sync(cache_dir: &Path) -> std::io::Result<Option<std::fs::File>> {
    let guard = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(cache_dir.join(SYNC_LOCK))?;
    match guard.try_lock() {
        Ok(()) => {}
        Err(std::fs::TryLockError::WouldBlock) => return Ok(None),
        Err(std::fs::TryLockError::Error(err)) => return Err(err),
    }
    match std::fs::remove_file(cache_dir.join(ALPM_LOCK)) {
        Ok(()) => {}
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(err) => return Err(err),
    }
    Ok(Some(guard))
}

const SYNC_LOCK: &str = ".gekko-sync.lock";
/// El candado que deja libalpm en su `dbpath` (aquí, la copia; nunca el de `/var/lib/pacman`).
const ALPM_LOCK: &str = "db.lck";

/// Archivo vacío cuya fecha de modificación marca la última sincronización correcta.
const SYNC_STAMP: &str = "last-sync";

fn synced_within(stamp: &Path, max_age: Duration) -> bool {
    std::fs::metadata(stamp)
        .and_then(|meta| meta.modified())
        .ok()
        .and_then(|modified| SystemTime::now().duration_since(modified).ok())
        .is_some_and(|age| age < max_age)
}

fn prepare_fresh_dbpath(conf: &Config, cache_dir: &Path) -> DbResult<()> {
    let io = |err: std::io::Error| DbError(format!("{}: {err}", cache_dir.display()));
    std::fs::create_dir_all(cache_dir.join("sync")).map_err(io)?;
    let link = cache_dir.join("local");
    let target = PathBuf::from(&conf.db_path).join("local");
    match std::fs::read_link(&link) {
        Ok(current) if current == target => Ok(()),
        Ok(_) => {
            std::fs::remove_file(&link).map_err(io)?;
            std::os::unix::fs::symlink(&target, &link).map_err(io)
        }
        Err(_) => std::os::unix::fs::symlink(&target, &link).map_err(io),
    }
}

fn licenses(pkg: &alpm::Package) -> Vec<String> {
    pkg.licenses().iter().map(str::to_string).collect()
}

fn size(bytes: i64) -> u64 {
    u64::try_from(bytes).unwrap_or(0)
}

/// Los `.desktop` de una lista de archivos de la base local (`%FILES%` + una ruta por línea),
/// como rutas relativas a `/` (`usr/share/applications/x.desktop`).
pub fn desktop_entries_in(files: impl std::io::BufRead) -> Vec<String> {
    files
        .lines()
        .map_while(Result::ok)
        .filter(|line| {
            line.starts_with("usr/share/applications/")
                && line.ends_with(".desktop")
                && !line["usr/share/applications/".len()..].contains('/')
        })
        .collect()
}

/// Los `.desktop` del paquete, leyendo su `files` de la base local línea por línea.
///
/// No se usa `pkg.files()`: libalpm carga y se queda con la lista de archivos de cada paquete, y
/// para todos los instalados eran ~280 mil rutas y ~90 MB que glibc no devuelve al sistema.
fn desktop_entries(local_dir: &std::path::Path, pkg: &alpm::Package) -> Vec<String> {
    let path = local_dir
        .join(format!("{}-{}", pkg.name(), pkg.version()))
        .join("files");
    match std::fs::File::open(path) {
        Ok(file) => desktop_entries_in(std::io::BufReader::new(file)),
        Err(_) => Vec::new(),
    }
}

/// `Icon=` de la sección `[Desktop Entry]` (las acciones y traducciones no cuentan).
pub fn desktop_icon(text: &str) -> Option<String> {
    let mut in_entry = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_entry = line == "[Desktop Entry]";
        } else if in_entry
            && let Some(value) = line.strip_prefix("Icon=")
            && !value.trim().is_empty()
        {
            return Some(value.trim().to_owned());
        }
    }
    None
}

/// Icono del primer `.desktop` que tenga uno.
fn package_icon(entries: &[String]) -> Option<String> {
    entries.iter().find_map(|name| {
        let path = std::path::Path::new("/").join(name);
        desktop_icon(&std::fs::read_to_string(path).ok()?)
    })
}

fn local_pkg(
    local_dir: &std::path::Path,
    pkg: &alpm::Package,
    in_repo: Option<&alpm::Package>,
) -> LocalPkg {
    let entries = desktop_entries(local_dir, pkg);
    LocalPkg {
        name: pkg.name().to_string(),
        version: pkg.version().to_string(),
        desc: pkg.desc().map(str::to_string),
        url: pkg.url().map(str::to_string),
        licenses: licenses(pkg),
        installed_size: size(pkg.isize()),
        repo: in_repo.and_then(|p| p.db()).map(|db| db.name().to_string()),
        repo_version: in_repo.map(|p| p.version().to_string()),
        has_desktop_entry: !entries.is_empty(),
        icon: package_icon(&entries),
    }
}

/// Todos los paquetes instalados, cruzados con los repos de sync del handle.
pub fn local_packages(handle: &Alpm) -> Vec<LocalPkg> {
    let local_dir = std::path::Path::new(handle.dbpath()).join("local");
    let syncdbs = handle.syncdbs();
    handle
        .localdb()
        .pkgs()
        .iter()
        .map(|pkg| {
            let in_repo = syncdbs.iter().find_map(|db| db.pkg(pkg.name()).ok());
            local_pkg(&local_dir, pkg, in_repo)
        })
        .collect()
}

/// Nombre → versión de todo lo instalado (barato: no lee listas de archivos).
pub fn local_versions(handle: &Alpm) -> HashMap<String, String> {
    handle
        .localdb()
        .pkgs()
        .iter()
        .map(|pkg| (pkg.name().to_string(), pkg.version().to_string()))
        .collect()
}

/// Un paquete instalado.
pub fn local_package(handle: &Alpm, name: &str) -> Option<LocalPkg> {
    let pkg = handle.localdb().pkg(name).ok()?;
    let in_repo = handle.syncdbs().iter().find_map(|db| db.pkg(name).ok());
    let local_dir = std::path::Path::new(handle.dbpath()).join("local");
    Some(local_pkg(&local_dir, pkg, in_repo))
}

fn repo_pkg(handle: &Alpm, repo: &str, pkg: &alpm::Package) -> RepoPkg {
    RepoPkg {
        name: pkg.name().to_string(),
        repo: repo.to_string(),
        version: pkg.version().to_string(),
        desc: pkg.desc().map(str::to_string),
        url: pkg.url().map(str::to_string),
        licenses: licenses(pkg),
        installed_size: size(pkg.isize()),
        depends: pkg.depends().iter().map(|d| d.to_string()).collect(),
        packager: pkg.packager().map(str::to_string),
        build_date: pkg.build_date(),
        installed_version: handle
            .localdb()
            .pkg(pkg.name())
            .ok()
            .map(|local| local.version().to_string()),
    }
}

/// Búsqueda en todos los repos de sync (nombre y descripción, como `pacman -Ss`).
pub fn search_repos(handle: &Alpm, terms: &[String]) -> DbResult<Vec<RepoPkg>> {
    let mut out = Vec::new();
    for db in handle.syncdbs() {
        for pkg in db.search(terms.iter().map(String::as_str))? {
            out.push(repo_pkg(handle, db.name(), pkg));
        }
    }
    Ok(out)
}

/// Un paquete concreto de un repo de sync.
pub fn repo_package(handle: &Alpm, repo: &str, name: &str) -> Option<RepoPkg> {
    handle
        .syncdbs()
        .iter()
        .find(|db| db.name() == repo)
        .and_then(|db| db.pkg(name).ok())
        .map(|pkg| repo_pkg(handle, repo, pkg))
}

#[cfg(test)]
mod sync_lock_tests {
    use super::*;

    #[test]
    fn stale_alpm_lock_is_cleared_and_one_syncer_at_a_time() {
        let dir = std::env::temp_dir().join(format!("gekko-sync-lock-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(ALPM_LOCK), b"").unwrap();

        let first = claim_sync(&dir).unwrap();
        assert!(first.is_some());
        assert!(!dir.join(ALPM_LOCK).exists(), "el db.lck huérfano se quitó");

        // Mientras el primero sincroniza, el segundo no lo pisa (ni le borra su db.lck).
        std::fs::write(dir.join(ALPM_LOCK), b"").unwrap();
        assert!(claim_sync(&dir).unwrap().is_none());
        assert!(dir.join(ALPM_LOCK).exists());

        drop(first);
        assert!(claim_sync(&dir).unwrap().is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod desktop_tests {
    use super::{desktop_entries_in, desktop_icon};

    #[test]
    fn desktop_entries_from_the_local_files_list() {
        let files = "%FILES%\nusr/\nusr/bin/firefox\nusr/share/applications/\nusr/share/applications/firefox.desktop\nusr/share/applications/sub/otro.desktop\nusr/share/doc/x.desktop\n\n%BACKUP%\n";
        assert_eq!(
            desktop_entries_in(files.as_bytes()),
            ["usr/share/applications/firefox.desktop"]
        );
    }

    #[test]
    fn icon_from_the_desktop_entry_section_only() {
        let text = "[Desktop Entry]\nName=Firefox\nIcon=firefox\n\n[Desktop Action new-window]\nIcon=otro\n";
        assert_eq!(desktop_icon(text).as_deref(), Some("firefox"));
        let action_first =
            "[Desktop Action x]\nIcon=otro\n[Desktop Entry]\nIcon=/opt/app/icon.png\n";
        assert_eq!(
            desktop_icon(action_first).as_deref(),
            Some("/opt/app/icon.png")
        );
        assert_eq!(desktop_icon("[Desktop Entry]\nIcon=\nName=x\n"), None);
        assert_eq!(
            desktop_icon("Icon=suelto\n"),
            None,
            "fuera de [Desktop Entry] no cuenta"
        );
    }
}
