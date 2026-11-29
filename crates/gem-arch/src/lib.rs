//! Gem de Arch Linux: repositorios de pacman (vía libalpm) y AUR (vía su API RPC).
//!
//! Fase 1: solo lectura. Instalar, desinstalar y actualizar llegan en la fase 2 con el helper root.

mod db;
mod history;
mod ignored;

use async_trait::async_trait;
use db::{DbError, DbResult, LocalPkg, RepoPkg};
use gekko_core::{
    Error, Gem, GemId, HistoryEntry, InfoField, MessageLevel, Package, PackageId, PackageInfo,
    PackageKind, PackageUpdate, Query, Result, SearchResult, TaskContext,
};
use pacmanconf::Config;
use raur::Raur;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

/// Origen de los paquetes foráneos que están en el AUR.
pub const ORIGIN_AUR: &str = "aur";
/// Origen de los paquetes foráneos que no están en ningún repo ni en el AUR.
pub const ORIGIN_LOCAL: &str = "local";
/// Resultados del AUR por búsqueda cuando la consulta no fija un límite.
const DEFAULT_AUR_LIMIT: usize = 100;
/// El RPC del AUR rechaza búsquedas de menos de 2 caracteres.
const AUR_MIN_QUERY: usize = 2;
/// Edad máxima de la copia de las bases de sync antes de volver a preguntar a los mirrors.
const SYNC_MAX_AGE: std::time::Duration = std::time::Duration::from_secs(10 * 60);

pub struct ArchGem {
    conf: Config,
    cache_dir: PathBuf,
    ignored_file: PathBuf,
    aur: raur::Handle,
}

impl ArchGem {
    /// Lee `pacman.conf` (con `pacman-conf`) y prepara la gem.
    pub fn new() -> Result<Self> {
        let conf = db::load_config().map_err(unavailable)?;
        Ok(Self {
            conf,
            cache_dir: cache_dir(),
            ignored_file: ignored::default_path(),
            aur: raur::Handle::new(),
        })
    }

    async fn blocking<T, F>(&self, op: F) -> Result<T>
    where
        T: Send + 'static,
        F: FnOnce(Config) -> DbResult<T> + Send + 'static,
    {
        let conf = self.conf.clone();
        tokio::task::spawn_blocking(move || op(conf))
            .await
            .map_err(|err| Error::Other(err.to_string()))?
            .map_err(|err| Error::Other(err.0))
    }

    /// Versiones en el AUR de los paquetes indicados. Si el AUR no responde se avisa y se sigue
    /// sin esos datos: los repos de pacman no dependen de él.
    async fn aur_versions(&self, names: &[String], ctx: &TaskContext) -> HashMap<String, String> {
        if names.is_empty() {
            return HashMap::new();
        }
        match self.aur.info(names).await {
            Ok(pkgs) => pkgs.into_iter().map(|p| (p.name, p.version)).collect(),
            Err(err) => {
                ctx.message(
                    MessageLevel::Warning,
                    "AUR",
                    format!("sin respuesta: {err}"),
                );
                HashMap::new()
            }
        }
    }

    /// `IgnorePkg` de `pacman.conf` más la lista propia de gekko-bauh. Si la lista no se puede leer
    /// se avisa y se sigue solo con `IgnorePkg`.
    fn ignored_names(&self, ctx: &TaskContext) -> HashSet<String> {
        let mut names: HashSet<String> = self.conf.ignore_pkg.iter().cloned().collect();
        match ignored::read(&self.ignored_file) {
            Ok(own) => names.extend(own),
            Err(err) => ctx.message(
                MessageLevel::Warning,
                "arch",
                format!("{}: {err}", self.ignored_file.display()),
            ),
        }
        names
    }
}

fn unavailable(err: DbError) -> Error {
    Error::GemUnavailable(GemId::Arch, err.0)
}

fn cache_dir() -> PathBuf {
    let base = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")))
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    base.join("gekko-bauh").join("alpm")
}

fn is_newer(candidate: &str, installed: &str) -> bool {
    alpm::vercmp(candidate, installed) == Ordering::Greater
}

fn kind(name: &str, has_desktop_entry: bool) -> PackageKind {
    if has_desktop_entry {
        PackageKind::App
    } else if name.starts_with("lib") || name.ends_with("-libs") || name.starts_with("lib32-") {
        PackageKind::Library
    } else {
        PackageKind::Other
    }
}

fn origin_of(local: &LocalPkg, aur: &HashMap<String, String>) -> String {
    match &local.repo {
        Some(repo) => repo.clone(),
        None if aur.contains_key(&local.name) => ORIGIN_AUR.into(),
        None => ORIGIN_LOCAL.into(),
    }
}

fn local_to_package(local: LocalPkg, aur: &HashMap<String, String>, ignored: bool) -> Package {
    let origin = origin_of(&local, aur);
    let latest = local
        .repo_version
        .clone()
        .or_else(|| aur.get(&local.name).cloned())
        .or_else(|| Some(local.version.clone()));
    Package {
        id: PackageId::new(GemId::Arch, origin, local.name.clone()),
        display_name: local.name.clone(),
        summary: local.desc,
        kind: kind(&local.name, local.has_desktop_entry),
        installed_version: Some(local.version),
        latest_version: latest,
        icon: None,
        installed_size: Some(local.installed_size),
        ignored_updates: ignored,
    }
}

fn repo_to_package(pkg: RepoPkg) -> Package {
    Package {
        id: PackageId::new(GemId::Arch, pkg.repo, pkg.name.clone()),
        kind: kind(&pkg.name, false),
        display_name: pkg.name,
        summary: pkg.desc,
        installed_version: pkg.installed_version,
        latest_version: Some(pkg.version),
        icon: None,
        installed_size: Some(pkg.installed_size),
        ignored_updates: false,
    }
}

fn aur_to_package(pkg: raur::Package, installed: Option<&String>) -> Package {
    Package {
        id: PackageId::new(GemId::Arch, ORIGIN_AUR, pkg.name.clone()),
        kind: kind(&pkg.name, false),
        display_name: pkg.name,
        summary: pkg.description,
        installed_version: installed.cloned(),
        latest_version: Some(pkg.version),
        icon: None,
        installed_size: None,
        ignored_updates: false,
    }
}

/// Paquetes con una versión más nueva en su repo o en el AUR, sin los de `IgnorePkg`.
fn compute_updates(
    locals: &[LocalPkg],
    aur: &HashMap<String, String>,
    ignored: &HashSet<&str>,
) -> Vec<PackageUpdate> {
    let mut updates: Vec<PackageUpdate> = locals
        .iter()
        .filter(|local| !ignored.contains(local.name.as_str()))
        .filter_map(|local| {
            let candidate = local
                .repo_version
                .as_ref()
                .or_else(|| aur.get(&local.name))?;
            is_newer(candidate, &local.version).then(|| PackageUpdate {
                id: PackageId::new(GemId::Arch, origin_of(local, aur), local.name.clone()),
                from_version: local.version.clone(),
                to_version: candidate.clone(),
            })
        })
        .collect();
    updates.sort_by(|a, b| a.id.name.cmp(&b.id.name));
    updates
}

fn foreign_names(locals: &[LocalPkg]) -> Vec<String> {
    locals
        .iter()
        .filter(|l| l.repo.is_none())
        .map(|l| l.name.clone())
        .collect()
}

fn field(key: &str, value: impl Into<String>) -> InfoField {
    InfoField {
        key: key.into(),
        value: value.into(),
    }
}

fn not_in_phase_1(action: &str) -> Error {
    Error::Other(format!("{action} paquetes de Arch llega en la fase 2"))
}

#[async_trait]
impl Gem for ArchGem {
    fn id(&self) -> GemId {
        GemId::Arch
    }

    async fn can_work(&self) -> Result<()> {
        let local = PathBuf::from(&self.conf.db_path).join("local");
        if local.is_dir() {
            Ok(())
        } else {
            Err(Error::GemUnavailable(
                GemId::Arch,
                format!("no existe {}", local.display()),
            ))
        }
    }

    async fn search(&self, query: &Query, ctx: &TaskContext) -> Result<SearchResult> {
        let text = query.text.trim().to_string();
        if text.is_empty() {
            return Ok(SearchResult::default());
        }
        ctx.substatus("arch: repositorios");
        let terms: Vec<String> = text.split_whitespace().map(str::to_string).collect();
        let (repo_pkgs, installed) = self
            .blocking(move |conf| {
                let handle = db::system_handle(&conf)?;
                Ok((
                    db::search_repos(&handle, &terms)?,
                    db::local_versions(&handle),
                ))
            })
            .await?;

        let mut result = SearchResult::default();
        for pkg in repo_pkgs.into_iter().map(repo_to_package) {
            if pkg.is_installed() {
                result.installed.push(pkg);
            } else {
                result.available.push(pkg);
            }
        }

        if text.chars().count() >= AUR_MIN_QUERY {
            ctx.substatus("arch: AUR");
            match self.aur.search(&text).await {
                Ok(mut found) => {
                    found.sort_by(|a, b| b.popularity.total_cmp(&a.popularity));
                    found.truncate(query.limit.unwrap_or(DEFAULT_AUR_LIMIT));
                    for pkg in found {
                        let pkg = aur_to_package(pkg.clone(), installed.get(&pkg.name));
                        if pkg.is_installed() {
                            result.installed.push(pkg);
                        } else {
                            result.available.push(pkg);
                        }
                    }
                }
                Err(err) => ctx.message(
                    MessageLevel::Warning,
                    "AUR",
                    format!("la búsqueda falló: {err}"),
                ),
            }
        }

        if let Some(limit) = query.limit {
            result.available.truncate(limit);
        }
        Ok(result)
    }

    async fn installed(&self, ctx: &TaskContext) -> Result<Vec<Package>> {
        ctx.substatus("arch: leyendo la base local");
        let locals = self
            .blocking(|conf| Ok(db::local_packages(&db::system_handle(&conf)?)))
            .await?;
        ctx.substatus("arch: consultando el AUR");
        let aur = self.aur_versions(&foreign_names(&locals), ctx).await;
        let ignored = self.ignored_names(ctx);
        Ok(locals
            .into_iter()
            .map(|local| {
                let ignored = ignored.contains(&local.name);
                local_to_package(local, &aur, ignored)
            })
            .collect())
    }

    async fn updates(&self, ctx: &TaskContext) -> Result<Vec<PackageUpdate>> {
        ctx.status("Sincronizando las bases de datos de pacman");
        let cache_dir = self.cache_dir.clone();
        let (locals, sync_error) = self
            .blocking(
                move |conf| match db::fresh_handle(&conf, &cache_dir, SYNC_MAX_AGE) {
                    Ok(handle) => Ok((db::local_packages(&handle), None)),
                    Err(err) => {
                        let handle = db::system_handle(&conf)?;
                        Ok((db::local_packages(&handle), Some(err)))
                    }
                },
            )
            .await?;
        if let Some(err) = sync_error {
            ctx.message(
                MessageLevel::Warning,
                "pacman",
                format!(
                    "no se pudieron descargar las bases nuevas ({err}); se usan las del sistema"
                ),
            );
        }
        ctx.status("Consultando el AUR");
        let aur = self.aur_versions(&foreign_names(&locals), ctx).await;
        let ignored = self.ignored_names(ctx);
        let ignored: HashSet<&str> = ignored.iter().map(String::as_str).collect();
        Ok(compute_updates(&locals, &aur, &ignored))
    }

    async fn install(&self, _id: &PackageId, _ctx: &TaskContext) -> Result<()> {
        Err(not_in_phase_1("Instalar"))
    }

    async fn uninstall(&self, _id: &PackageId, _ctx: &TaskContext) -> Result<()> {
        Err(not_in_phase_1("Desinstalar"))
    }

    async fn upgrade(&self, _ids: &[PackageId], _ctx: &TaskContext) -> Result<()> {
        Err(not_in_phase_1("Actualizar"))
    }

    async fn info(&self, id: &PackageId) -> Result<PackageInfo> {
        if id.origin == ORIGIN_AUR {
            let pkg = self
                .aur
                .info(std::slice::from_ref(&id.name))
                .await
                .map_err(|err| Error::Other(format!("AUR: {err}")))?
                .into_iter()
                .next()
                .ok_or_else(|| Error::PackageNotFound(id.clone()))?;
            let mut fields = vec![
                field("info.origin", ORIGIN_AUR),
                field("info.version", pkg.version),
                field("info.votes", pkg.num_votes.to_string()),
                field("info.popularity", format!("{:.2}", pkg.popularity)),
                field(
                    "info.maintainer",
                    pkg.maintainer.unwrap_or_else(|| "-".into()),
                ),
            ];
            if !pkg.depends.is_empty() {
                fields.push(field("info.depends", pkg.depends.join(", ")));
            }
            if pkg.out_of_date.is_some() {
                fields.push(field("info.out_of_date", "sí"));
            }
            return Ok(PackageInfo {
                description: pkg.description,
                homepage: pkg.url,
                license: (!pkg.license.is_empty()).then(|| pkg.license.join(", ")),
                screenshots: Vec::new(),
                fields,
            });
        }

        let (repo, name) = (id.origin.clone(), id.name.clone());
        let (from_repo, local) = self
            .blocking(move |conf| {
                let handle = db::system_handle(&conf)?;
                Ok((
                    db::repo_package(&handle, &repo, &name),
                    db::local_package(&handle, &name),
                ))
            })
            .await?;

        match (from_repo, local) {
            (Some(pkg), _) => {
                let mut fields = vec![
                    field("info.origin", pkg.repo),
                    field("info.version", pkg.version),
                    field(
                        "info.installed",
                        pkg.installed_version.unwrap_or_else(|| "-".into()),
                    ),
                    field("info.packager", pkg.packager.unwrap_or_else(|| "-".into())),
                    field("info.build_date", pkg.build_date.to_string()),
                ];
                if !pkg.depends.is_empty() {
                    fields.push(field("info.depends", pkg.depends.join(", ")));
                }
                Ok(PackageInfo {
                    description: pkg.desc,
                    homepage: pkg.url,
                    license: (!pkg.licenses.is_empty()).then(|| pkg.licenses.join(", ")),
                    screenshots: Vec::new(),
                    fields,
                })
            }
            (None, Some(local)) => Ok(PackageInfo {
                fields: vec![
                    field("info.origin", id.origin.clone()),
                    field("info.installed", local.version),
                ],
                description: local.desc,
                homepage: local.url,
                license: (!local.licenses.is_empty()).then(|| local.licenses.join(", ")),
                screenshots: Vec::new(),
            }),
            (None, None) => Err(Error::PackageNotFound(id.clone())),
        }
    }

    async fn set_ignore_updates(&self, id: &PackageId, ignore: bool) -> Result<()> {
        if !ignore && self.conf.ignore_pkg.contains(&id.name) {
            return Err(Error::Unsupported(format!(
                "{} está en IgnorePkg de /etc/pacman.conf; quítalo de ahí para volver a actualizarlo",
                id.name
            )));
        }
        let (path, name) = (self.ignored_file.clone(), id.name.clone());
        tokio::task::spawn_blocking(move || ignored::set(&path, &name, ignore))
            .await
            .map_err(|err| Error::Other(err.to_string()))?
            .map_err(|err| Error::Other(format!("{}: {err}", self.ignored_file.display())))
    }

    async fn downgrade(&self, _id: &PackageId, _version: &str, _ctx: &TaskContext) -> Result<()> {
        Err(not_in_phase_1("Volver a una versión anterior de"))
    }

    async fn history(&self, id: &PackageId) -> Result<Vec<HistoryEntry>> {
        let name = id.name.clone();
        self.blocking(move |conf| {
            let log = std::fs::read_to_string(&conf.log_file)
                .map_err(|err| DbError(format!("{}: {err}", conf.log_file)))?;
            let current = db::local_versions(&db::system_handle(&conf)?).remove(&name);
            Ok(history::parse(&log, &name, current.as_deref()))
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn local(name: &str, version: &str, repo: Option<(&str, &str)>) -> LocalPkg {
        LocalPkg {
            name: name.into(),
            version: version.into(),
            desc: None,
            url: None,
            licenses: Vec::new(),
            installed_size: 0,
            repo: repo.map(|(r, _)| r.into()),
            repo_version: repo.map(|(_, v)| v.into()),
            has_desktop_entry: false,
        }
    }

    #[test]
    fn vercmp_follows_pacman_rules() {
        assert!(is_newer("133.0.3-1", "133.0-1"));
        assert!(is_newer("1:1.0-1", "2.0-1"), "la época manda");
        assert!(is_newer("1.0-2", "1.0-1"), "sube el pkgrel");
        assert!(!is_newer("1.0rc1-1", "1.0-1"), "rc es anterior a la final");
        assert!(!is_newer("1.0-1", "1.0-1"));
    }

    #[test]
    fn updates_from_repos_and_aur_skip_ignored_and_downgrades() {
        let locals = vec![
            local("firefox", "133.0-1", Some(("extra", "133.0.3-1"))),
            local("neovim", "0.10.2-1", Some(("extra", "0.10.2-1"))),
            local("mesa-git", "25.0-1", Some(("chaotic-aur", "24.9-1"))),
            local("linux", "6.12-1", Some(("core", "6.13-1"))),
            local("yay-bin", "12.4.2-1", None),
            local("mi-paquete", "1.0-1", None),
        ];
        let aur = HashMap::from([("yay-bin".to_string(), "13.1.0-1".to_string())]);
        let ignored = HashSet::from(["linux"]);
        let updates = compute_updates(&locals, &aur, &ignored);
        let got: Vec<_> = updates
            .iter()
            .map(|u| {
                (
                    u.id.origin.as_str(),
                    u.id.name.as_str(),
                    u.to_version.as_str(),
                )
            })
            .collect();
        assert_eq!(
            got,
            [
                ("extra", "firefox", "133.0.3-1"),
                ("aur", "yay-bin", "13.1.0-1"),
            ]
        );
    }

    #[test]
    fn foreign_packages_get_aur_or_local_origin() {
        let aur = HashMap::from([("yay-bin".to_string(), "13.1.0-1".to_string())]);
        let yay = local_to_package(local("yay-bin", "12.4.2-1", None), &aur, false);
        assert_eq!(yay.id.origin, ORIGIN_AUR);
        assert!(yay.has_update());
        let own = local_to_package(local("mi-paquete", "1.0-1", None), &aur, false);
        assert_eq!(own.id.origin, ORIGIN_LOCAL);
        assert!(!own.has_update());
    }

    #[test]
    fn kind_heuristic() {
        assert_eq!(kind("firefox", true), PackageKind::App);
        assert_eq!(kind("libpng", false), PackageKind::Library);
        assert_eq!(kind("qt6-base-libs", false), PackageKind::Library);
        assert_eq!(kind("git", false), PackageKind::Other);
    }

    /// Lee el sistema real; se corre a mano con `cargo test -p gem-arch -- --ignored`.
    #[tokio::test]
    #[ignore = "lee la base de pacman del sistema"]
    async fn reads_real_local_database() {
        let gem = ArchGem::new().expect("pacman.conf");
        gem.can_work().await.expect("base local");
        let backend = gekko_core::Backend::new(vec![std::sync::Arc::new(gem)]);
        let installed = backend.installed().await.expect("instalados");
        assert!(installed.iter().any(|p| p.id.name == "pacman"));
    }
}
