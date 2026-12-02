//! Gem de Arch Linux: repositorios de pacman (vía libalpm) y AUR (vía su API RPC).
//!
//! Las lecturas usan libalpm como usuario; los cambios en el sistema pasan por el helper root (`helper_client`).

mod aur;
mod db;
mod downgrade;
mod history;
mod ignored;
mod plan;

use async_trait::async_trait;
use db::{DbError, DbResult, LocalPkg, RepoPkg};
use gekko_core::{
    ConfirmOption, Error, Gem, GemId, HistoryEntry, InfoField, MessageLevel, Package, PackageId,
    PackageInfo, PackageKind, PackageUpdate, Query, Result, SearchResult, TaskContext,
};
use pacmanconf::Config;
use raur::Raur;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use gekko_helper::client::{self as helper_client, Call};
use plan::{Plan, Request};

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
                    gekko_i18n::t!("arch-aur-no-response", error = err.to_string()),
                );
                HashMap::new()
            }
        }
    }

    /// `-Syu` sobre los paquetes de repos elegidos (los demás, con `--ignore`).
    async fn upgrade_repos(&self, repo: &[&PackageId], ctx: &TaskContext) -> Result<()> {
        // `-Syu` es la única forma segura de actualizar en Arch: lo no elegido se deja fuera con
        // `--ignore`. El plan se calcula sobre la copia fresca, que es lo que verá pacman tras sincronizar.
        ctx.status(gekko_i18n::t!("arch-computing-upgrade"));
        let selected: HashSet<String> = repo.iter().map(|id| id.name.clone()).collect();
        let own_ignored = self.ignored_names(ctx);
        let cache_dir = self.cache_dir.clone();
        let (plan, mut ignore) = self
            .blocking(move |conf| {
                let mut handle = db::fresh_handle(&conf, &cache_dir, SYNC_MAX_AGE)?;
                let locals = db::local_packages(&handle);
                let mut ignore: Vec<String> = locals
                    .iter()
                    .filter(|l| {
                        l.repo_version
                            .as_ref()
                            .is_some_and(|v| is_newer(v, &l.version))
                    })
                    .map(|l| l.name.clone())
                    .filter(|name| !selected.contains(name) || own_ignored.contains(name))
                    .collect();
                ignore.sort();
                let plan = plan::compute(&mut handle, Request::SysUpgrade { ignore: &ignore })?;
                Ok((plan, ignore))
            })
            .await?;
        if plan.is_empty() {
            ctx.message(
                MessageLevel::Info,
                "pacman",
                gekko_i18n::t!("nothing-to-update"),
            );
            return Ok(());
        }

        let answer = ctx
            .confirm(
                gekko_i18n::t!("arch-confirm-upgrade-title"),
                gekko_i18n::t!("arch-confirm-upgrade-body"),
                plan_options(&plan, true),
                true,
            )
            .await?;
        if !answer.accepted {
            return Err(Error::Cancelled);
        }
        ignore.extend(
            plan.install
                .iter()
                .filter(|p| p.installed.is_some() && !answer.selected.contains(&p.name))
                .map(|p| p.name.clone()),
        );
        helper_client::run(
            Call::SysUpgrade {
                ignore: &ignore,
                allow_removals: !plan.remove.is_empty(),
            },
            ctx,
        )
        .await
    }

    /// Si faltan las herramientas para compilar del AUR, ofrece instalarlas con el helper.
    async fn ensure_build_tools(&self, ctx: &TaskContext) -> Result<()> {
        let missing: Vec<String> = [
            ("fakeroot", "base-devel"),
            ("makepkg", "base-devel"),
            ("git", "git"),
        ]
        .into_iter()
        .filter(|(bin, _)| !std::path::Path::new("/usr/bin").join(bin).exists())
        .map(|(_, pkg)| pkg.to_string())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
        if missing.is_empty() {
            return Ok(());
        }
        let options = missing
            .iter()
            .map(|name| ConfirmOption {
                selected: true,
                locked: true,
                description: Some(gekko_i18n::t!("arch-repositories")),
                ..ConfirmOption::new(format!("repo:{name}"), name.clone())
            })
            .collect();
        let answer = ctx
            .confirm(
                gekko_i18n::t!("arch-missing-build-tools-title"),
                gekko_i18n::t!("arch-missing-build-tools-body"),
                options,
                true,
            )
            .await?;
        if !answer.accepted {
            return Err(Error::Cancelled);
        }
        helper_client::run(
            Call::Install {
                names: &missing,
                as_deps: false,
                allow_removals: false,
            },
            ctx,
        )
        .await
    }

    /// Instala o actualiza `targets` del AUR:
    /// 1. resuelve dependencias;
    /// 2. confirma el resumen;
    /// 3. descarga y deja revisar cada PKGBUILD;
    /// 4. instala las dependencias de los repos;
    /// 5. compila e instala cada base, en orden.
    async fn aur_transaction(&self, targets: Vec<String>, ctx: &TaskContext) -> Result<()> {
        self.ensure_build_tools(ctx).await?;

        ctx.status(gekko_i18n::t!("arch-resolving-aur"));
        let aur = self.aur.clone();
        let runtime = tokio::runtime::Handle::current();
        let wanted = targets.clone();
        let plan = self
            .blocking(move |conf| {
                let handle = db::system_handle(&conf)?;
                let mut env = aur::SystemEnv {
                    handle: &handle,
                    aur,
                    runtime,
                };
                aur::resolve::resolve(&wanted, &mut env).map_err(|err| DbError(err.to_string()))
            })
            .await?;

        let mut options: Vec<ConfirmOption> = plan
            .repo_deps
            .iter()
            .map(|name| ConfirmOption {
                selected: true,
                locked: true,
                description: Some(gekko_i18n::t!("arch-repo-dependency")),
                ..ConfirmOption::new(format!("repo:{name}"), name.clone())
            })
            .collect();
        options.extend(plan.steps.iter().map(|step| {
            let mut pkgs = step.explicit.clone();
            pkgs.extend(step.deps.iter().cloned());
            ConfirmOption {
                selected: true,
                locked: true,
                detail: Some(step.version.clone()),
                description: Some(gekko_i18n::t!(
                    "arch-aur-builds",
                    packages = pkgs.join(", ")
                )),
                ..ConfirmOption::new(format!("aur:{}", step.base), step.base.clone())
            }
        }));
        let answer = ctx
            .confirm(
                gekko_i18n::t!("arch-confirm-aur-title"),
                gekko_i18n::t!(
                    "arch-confirm-aur-body",
                    targets = targets.join(", "),
                    count = plan.steps.len()
                ),
                options,
                true,
            )
            .await?;
        if !answer.accepted {
            return Err(Error::Cancelled);
        }

        let root = aur::build::aur_root();
        let mut dirs = Vec::with_capacity(plan.steps.len());
        for step in &plan.steps {
            ctx.check_cancelled()?;
            ctx.status(gekko_i18n::t!(
                "arch-downloading-aur",
                name = step.base.as_str()
            ));
            let dir = aur::build::fetch(&root, &step.base, ctx).await?;
            let pkgbuild = aur::build::read_pkgbuild(&dir)?;
            let review = ctx
                .confirm(
                    gekko_i18n::t!("arch-review-pkgbuild", name = step.base.as_str()),
                    pkgbuild,
                    Vec::new(),
                    false,
                )
                .await?;
            if !review.accepted {
                return Err(Error::Cancelled);
            }
            dirs.push(dir);
        }

        if !plan.repo_deps.is_empty() {
            ctx.status(gekko_i18n::t!("arch-installing-repo-deps"));
            let names: Vec<String> = plan.repo_deps.iter().cloned().collect();
            helper_client::run(
                Call::Install {
                    names: &names,
                    as_deps: true,
                    allow_removals: false,
                },
                ctx,
            )
            .await?;
        }

        for (step, dir) in plan.steps.iter().zip(&dirs) {
            ctx.check_cancelled()?;
            ctx.status(gekko_i18n::t!("arch-building", name = step.base.as_str()));
            ctx.progress(None);
            aur::build::build(dir, ctx).await?;
            let files = aur::build::package_files(dir).await?;
            let deps = aur::build::pick_files(&files, &step.deps);
            let explicit = aur::build::pick_files(&files, &step.explicit);
            if deps.len() != step.deps.len() || explicit.len() != step.explicit.len() {
                return Err(Error::Other(gekko_i18n::t!(
                    "arch-makepkg-incomplete",
                    name = step.base.as_str(),
                    files = files.join(", ")
                )));
            }
            ctx.status(gekko_i18n::t!("task-install", name = step.base.as_str()));
            if !deps.is_empty() {
                helper_client::run(
                    Call::InstallFiles {
                        paths: &deps,
                        as_deps: true,
                    },
                    ctx,
                )
                .await?;
            }
            if !explicit.is_empty() {
                helper_client::run(
                    Call::InstallFiles {
                        paths: &explicit,
                        as_deps: false,
                    },
                    ctx,
                )
                .await?;
            }
        }
        Ok(())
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
        icon: local.icon,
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

/// Opciones del diálogo de confirmación a partir del plan. Con `selectable_upgrades`, las
/// actualizaciones de paquetes ya instalados se pueden desmarcar (quedan fuera con `--ignore`);
/// lo nuevo (dependencias) y lo que se quita va bloqueado: pacman lo necesita así.
fn plan_options(plan: &Plan, selectable_upgrades: bool) -> Vec<ConfirmOption> {
    let mut options: Vec<ConfirmOption> = plan
        .install
        .iter()
        .map(|pkg| {
            let upgrade = pkg.installed.is_some();
            ConfirmOption {
                detail: Some(match &pkg.installed {
                    Some(from) => format!("{from} → {}", pkg.version),
                    None => pkg.version.clone(),
                }),
                description: pkg.repo.clone(),
                selected: true,
                locked: !(selectable_upgrades && upgrade),
                ..ConfirmOption::new(pkg.name.clone(), pkg.name.clone())
            }
        })
        .collect();
    options.extend(plan.remove.iter().map(|pkg| ConfirmOption {
        detail: Some(gekko_i18n::t!("arch-will-be-removed")),
        description: Some(gekko_i18n::t!(
            "arch-installed-version",
            version = pkg.version.as_str()
        )),
        selected: true,
        locked: true,
        ..ConfirmOption::new(format!("remove:{}", pkg.name), pkg.name.clone())
    }));
    options
}

fn is_foreign(id: &PackageId) -> bool {
    id.origin == ORIGIN_AUR || id.origin == ORIGIN_LOCAL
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
                gekko_i18n::t!("arch-no-local-db", path = local.display().to_string()),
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
                    gekko_i18n::t!("arch-aur-search-failed", error = err.to_string()),
                ),
            }
        }

        if let Some(limit) = query.limit {
            result.available.truncate(limit);
        }
        Ok(result)
    }

    async fn installed(&self, ctx: &TaskContext) -> Result<Vec<Package>> {
        ctx.substatus(gekko_i18n::t!("arch-reading-local-db"));
        let locals = self
            .blocking(|conf| Ok(db::local_packages(&db::system_handle(&conf)?)))
            .await?;
        ctx.substatus(gekko_i18n::t!("arch-checking-aur"));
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
        ctx.status(gekko_i18n::t!("arch-syncing-databases"));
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
                gekko_i18n::t!("arch-sync-failed", error = err.to_string()),
            );
        }
        ctx.status(gekko_i18n::t!("arch-checking-aur-status"));
        let aur = self.aur_versions(&foreign_names(&locals), ctx).await;
        let ignored = self.ignored_names(ctx);
        let ignored: HashSet<&str> = ignored.iter().map(String::as_str).collect();
        Ok(compute_updates(&locals, &aur, &ignored))
    }

    async fn install(&self, id: &PackageId, ctx: &TaskContext) -> Result<()> {
        if id.origin == ORIGIN_AUR {
            return self.aur_transaction(vec![id.name.clone()], ctx).await;
        }
        if id.origin == ORIGIN_LOCAL {
            return Err(Error::Unsupported(gekko_i18n::t!(
                "arch-not-in-any-repo",
                name = id.name.as_str()
            )));
        }
        ctx.status(gekko_i18n::t!("arch-computing-dependencies"));
        let names = vec![id.name.clone()];
        let targets = names.clone();
        // `pacman -S` no sincroniza: el plan se calcula sobre las mismas bases que usará.
        let plan = self
            .blocking(move |conf| {
                let mut handle = db::system_handle(&conf)?;
                plan::compute(&mut handle, Request::Install(&targets))
            })
            .await?;
        let allow_removals = !plan.remove.is_empty();
        if plan.install.len() > 1 || allow_removals {
            let answer = ctx
                .confirm(
                    gekko_i18n::t!("arch-confirm-install-title"),
                    gekko_i18n::t!("arch-confirm-install-body", name = id.name.as_str()),
                    plan_options(&plan, false),
                    true,
                )
                .await?;
            if !answer.accepted {
                return Err(Error::Cancelled);
            }
        }
        helper_client::run(
            Call::Install {
                names: &names,
                as_deps: false,
                allow_removals,
            },
            ctx,
        )
        .await
    }

    async fn uninstall(&self, id: &PackageId, ctx: &TaskContext) -> Result<()> {
        ctx.status(gekko_i18n::t!("arch-checking-dependencies"));
        let names = vec![id.name.clone()];
        let targets = names.clone();
        let plan = self
            .blocking(move |conf| {
                let mut handle = db::system_handle(&conf)?;
                plan::compute(&mut handle, Request::Remove(&targets))
            })
            .await?;
        let answer = ctx
            .confirm(
                gekko_i18n::t!("confirm-uninstall-title"),
                gekko_i18n::t!("arch-confirm-uninstall", name = id.name.as_str()),
                if plan.remove.len() > 1 {
                    plan_options(&plan, false)
                } else {
                    Vec::new()
                },
                true,
            )
            .await?;
        if !answer.accepted {
            return Err(Error::Cancelled);
        }
        helper_client::run(Call::Remove { names: &names }, ctx).await
    }

    async fn upgrade(&self, ids: &[PackageId], ctx: &TaskContext) -> Result<()> {
        let (foreign, repo): (Vec<&PackageId>, Vec<&PackageId>) =
            ids.iter().partition(|id| is_foreign(id));
        let local_only: Vec<&str> = foreign
            .iter()
            .filter(|id| id.origin == ORIGIN_LOCAL)
            .map(|id| id.name.as_str())
            .collect();
        if !local_only.is_empty() {
            ctx.message(
                MessageLevel::Warning,
                "arch",
                gekko_i18n::t!("arch-skipped-local", names = local_only.join(", ")),
            );
        }
        let aur_targets: Vec<String> = foreign
            .iter()
            .filter(|id| id.origin == ORIGIN_AUR)
            .map(|id| id.name.clone())
            .collect();
        // Primero los repos (como yay): lo del AUR puede compilar contra lo recién actualizado.
        if !repo.is_empty() {
            self.upgrade_repos(&repo, ctx).await?;
        }
        if !aur_targets.is_empty() {
            self.aur_transaction(aur_targets, ctx).await?;
        }
        Ok(())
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
                fields.push(field("info.out_of_date", gekko_i18n::t!("value-yes")));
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
            return Err(Error::Unsupported(gekko_i18n::t!(
                "arch-in-ignorepkg",
                name = id.name.as_str()
            )));
        }
        let (path, name) = (self.ignored_file.clone(), id.name.clone());
        tokio::task::spawn_blocking(move || ignored::set(&path, &name, ignore))
            .await
            .map_err(|err| Error::Other(err.to_string()))?
            .map_err(|err| Error::Other(format!("{}: {err}", self.ignored_file.display())))
    }

    async fn downgrade(&self, id: &PackageId, version: &str, ctx: &TaskContext) -> Result<()> {
        let name = id.name.clone();
        let installed = self
            .blocking(move |conf| Ok(db::local_versions(&db::system_handle(&conf)?).remove(&name)))
            .await?
            .ok_or_else(|| {
                Error::Other(gekko_i18n::t!(
                    "arch-not-installed",
                    name = id.name.as_str()
                ))
            })?;
        if installed == version {
            return Err(Error::Other(gekko_i18n::t!(
                "arch-already-at",
                name = id.name.as_str(),
                version = version
            )));
        }

        ctx.status(gekko_i18n::t!(
            "arch-searching-version",
            name = id.name.as_str(),
            version = version
        ));
        let mut dirs: Vec<PathBuf> = self.conf.cache_dir.iter().map(PathBuf::from).collect();
        dirs.push(aur::build::aur_root().join(&id.name));
        // Lo bajado antes del Arch Linux Archive (con su .sig al lado): un reintento no lo vuelve a descargar.
        dirs.push(downgrade::download_dir());
        let cached = downgrade::find_cached(&dirs, &id.name, version);
        let from_archive = cached.is_none() && downgrade::is_official_repo(&id.origin);
        if cached.is_none() && !from_archive {
            return Err(Error::Unsupported(gekko_i18n::t!(
                "arch-version-unavailable",
                name = id.name.as_str(),
                version = version,
                origin = id.origin.as_str()
            )));
        }

        let answer = ctx
            .confirm(
                gekko_i18n::t!(
                    "arch-confirm-downgrade-title",
                    name = id.name.as_str(),
                    version = version
                ),
                gekko_i18n::t!(
                    if from_archive {
                        "arch-confirm-downgrade-from-archive"
                    } else {
                        "arch-confirm-downgrade-from-cache"
                    },
                    name = id.name.as_str(),
                    installed = installed.as_str(),
                    version = version
                ),
                vec![ConfirmOption {
                    selected: true,
                    description: Some(gekko_i18n::t!("arch-ignore-after-downgrade-why")),
                    ..ConfirmOption::new(
                        "ignore",
                        gekko_i18n::t!("arch-ignore-after-downgrade", name = id.name.as_str()),
                    )
                }],
                true,
            )
            .await?;
        if !answer.accepted {
            return Err(Error::Cancelled);
        }

        let file = match cached {
            Some(file) => file,
            None => {
                ctx.status(gekko_i18n::t!(
                    "arch-downloading-version",
                    name = id.name.as_str(),
                    version = version
                ));
                let arch = self
                    .conf
                    .architecture
                    .first()
                    .filter(|a| a.as_str() != "auto")
                    .cloned()
                    .unwrap_or_else(|| std::env::consts::ARCH.to_string());
                downgrade::download(&id.name, version, &arch, &downgrade::download_dir(), ctx)
                    .await?
            }
        };
        let paths = vec![file.to_string_lossy().into_owned()];
        helper_client::run(
            Call::InstallFiles {
                paths: &paths,
                as_deps: false,
            },
            ctx,
        )
        .await?;

        if answer.selected.iter().any(|o| o == "ignore") {
            self.set_ignore_updates(id, true).await?;
        }
        Ok(())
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
            icon: None,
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
    fn plan_options_lock_new_deps_and_removals() {
        let pkg = |name: &str, version: &str, installed: Option<&str>| plan::PlanPkg {
            name: name.into(),
            version: version.into(),
            repo: Some("extra".into()),
            installed: installed.map(Into::into),
        };
        let plan = Plan {
            install: vec![
                pkg("firefox", "133.0.3-1", Some("133.0-1")),
                pkg("nss", "3.107-1", None),
            ],
            remove: vec![plan::PlanPkg {
                repo: None,
                ..pkg("python-legacy", "1.0-1", Some("1.0-1"))
            }],
        };
        let upgrade = plan_options(&plan, true);
        assert_eq!(upgrade.len(), 3);
        assert!(!upgrade[0].locked, "una actualización se puede desmarcar");
        assert_eq!(upgrade[0].detail.as_deref(), Some("133.0-1 → 133.0.3-1"));
        assert!(upgrade[1].locked, "una dependencia nueva no");
        assert!(upgrade[2].locked && upgrade[2].id == "remove:python-legacy");
        assert!(
            plan_options(&plan, false)
                .iter()
                .all(|o| o.locked && o.selected)
        );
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
        let with_icon: Vec<_> = installed.iter().filter(|p| p.icon.is_some()).collect();
        println!("{} de {} con icono", with_icon.len(), installed.len());
        for p in with_icon.iter().take(6) {
            println!("  {} → {:?}", p.id.name, p.icon);
        }
    }
}
