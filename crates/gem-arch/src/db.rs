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
    Config::new().map_err(|err| DbError(format!("no se pudo leer pacman.conf: {err}")))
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
    if !synced_within(&stamp, max_age) {
        handle.syncdbs_mut().update(false)?;
        std::fs::write(&stamp, b"")
            .map_err(|err| DbError(format!("{}: {err}", stamp.display())))?;
    }
    Ok(handle)
}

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

fn has_desktop_entry(pkg: &alpm::Package) -> bool {
    pkg.files().files().iter().any(|file| {
        let name = file.name();
        name.starts_with(b"usr/share/applications/") && name.ends_with(b".desktop")
    })
}

fn local_pkg(pkg: &alpm::Package, in_repo: Option<&alpm::Package>) -> LocalPkg {
    LocalPkg {
        name: pkg.name().to_string(),
        version: pkg.version().to_string(),
        desc: pkg.desc().map(str::to_string),
        url: pkg.url().map(str::to_string),
        licenses: licenses(pkg),
        installed_size: size(pkg.isize()),
        repo: in_repo.and_then(|p| p.db()).map(|db| db.name().to_string()),
        repo_version: in_repo.map(|p| p.version().to_string()),
        has_desktop_entry: has_desktop_entry(pkg),
    }
}

/// Todos los paquetes instalados, cruzados con los repos de sync del handle.
pub fn local_packages(handle: &Alpm) -> Vec<LocalPkg> {
    let syncdbs = handle.syncdbs();
    handle
        .localdb()
        .pkgs()
        .iter()
        .map(|pkg| {
            let in_repo = syncdbs.iter().find_map(|db| db.pkg(pkg.name()).ok());
            local_pkg(pkg, in_repo)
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
    Some(local_pkg(pkg, in_repo))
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
