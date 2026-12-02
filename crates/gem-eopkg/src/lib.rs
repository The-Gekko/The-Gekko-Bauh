//! Gem de eopkg (Solus).
//!
//! - Lecturas (`sr`, `li`, `list-upgrades`, `info`) como usuario y con la locale C, analizadas con
//!   `parsers` (port de la versión Python, con sus mismos tests).
//! - Cambios (`ur`, `it`, `rmf`, `up`) por el helper root de gekko-bauh, autorizados por polkit.
//! - Antes de actualizar se sincroniza el índice si el mirror publicó uno nuevo (`index`): si no,
//!   `list-upgrades` no ve lo que Solus sacó desde el último `eopkg ur`.

mod index;
mod parsers;

use async_trait::async_trait;
use gekko_core::{
    ConfirmOption, Error, Gem, GemId, HistoryEntry, InfoField, MessageLevel, Package, PackageId,
    PackageInfo, PackageKind, PackageUpdate, Query, Result, SearchResult, TaskContext,
};
use gekko_helper::client::{self as helper, Call};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::time::{Duration, SystemTime};
use tokio::process::Command;

const EOPKG: &str = "/usr/bin/eopkg";
/// Origen de todos los paquetes: los repositorios de Solus.
const ORIGIN: &str = "solus";
/// `eopkg info` con muchos paquetes a la vez es lento; por encima de esto no se piden versiones nuevas.
const MAX_INFO_BATCH: usize = 60;
/// Tiempo máximo de una lectura: un eopkg bloqueado no debe colgar la interfaz.
const READ_TIMEOUT: Duration = Duration::from_secs(120);
const DEFAULT_SEARCH_LIMIT: usize = 100;
const REMOTE_TIMEOUT_SECS: &str = "10";

#[derive(Default)]
pub struct EopkgGem;

impl EopkgGem {
    pub fn new() -> Self {
        Self
    }
}

/// Ejecuta una lectura de eopkg como usuario, con la locale C para analizar la salida en inglés.
async fn read(args: &[&str]) -> Result<String> {
    let mut cmd = Command::new(EOPKG);
    cmd.args(args)
        .arg("--no-color")
        .env("LANG", "C.UTF-8")
        .env("LC_ALL", "C.UTF-8")
        .env("LANGUAGE", "C")
        .stdin(std::process::Stdio::null())
        .kill_on_drop(true);
    let what = format!("eopkg {}", args.first().copied().unwrap_or_default());
    let out = tokio::time::timeout(READ_TIMEOUT, cmd.output())
        .await
        .map_err(|_| Error::Command {
            command: what.clone(),
            message: gekko_i18n::t!("eopkg-timeout"),
        })?
        .map_err(|err| Error::Command {
            command: what.clone(),
            message: err.to_string(),
        })?;
    if !out.status.success() {
        return Err(Error::Command {
            command: what,
            message: parsers::strip_ansi(&String::from_utf8_lossy(&out.stderr)),
        });
    }
    Ok(parsers::strip_ansi(&String::from_utf8_lossy(&out.stdout)))
}

#[derive(Debug, Clone, Default)]
struct InstalledData {
    version: Option<String>,
    summary: String,
}

/// `nombre → versión y resumen` de lo instalado: `li` trae el resumen y `li --install-info` la versión.
async fn installed_index() -> Result<HashMap<String, InstalledData>> {
    let (classic, detailed) = tokio::join!(read(&["li"]), read(&["li", "--install-info"]));
    if let (Err(err), Err(_)) = (&classic, &detailed) {
        return Err(Error::Other(err.to_string()));
    }
    let mut index: HashMap<String, InstalledData> = HashMap::new();
    for entry in classic
        .as_deref()
        .map(parsers::parse_package_list)
        .unwrap_or_default()
    {
        index.entry(entry.name).or_default().summary = entry.summary;
    }
    for entry in detailed
        .as_deref()
        .map(parsers::parse_package_list)
        .unwrap_or_default()
    {
        let version = parsers::format_version(entry.version.as_deref(), entry.release.as_deref());
        let data = index.entry(entry.name).or_default();
        if version.is_some() {
            data.version = version;
        }
    }
    Ok(index)
}

async fn upgradable() -> Result<Vec<String>> {
    Ok(parsers::parse_upgradable(&read(&["list-upgrades"]).await?))
}

/// Versiones disponibles en el repositorio, con una sola llamada a `eopkg info`.
async fn repository_versions(names: &[String]) -> BTreeMap<String, String> {
    if names.is_empty() || names.len() > MAX_INFO_BATCH {
        return BTreeMap::new();
    }
    let mut args = vec!["info"];
    args.extend(names.iter().map(String::as_str));
    let Ok(output) = read(&args).await else {
        return BTreeMap::new();
    };
    parsers::index_info_blocks(parsers::parse_info_blocks(&output))
        .into_iter()
        .filter_map(|(name, sections)| Some((name, sections.repository?.display_version()?)))
        .collect()
}

fn package(
    name: &str,
    summary: &str,
    installed: Option<String>,
    latest: Option<String>,
) -> Package {
    Package {
        id: PackageId::new(GemId::Eopkg, ORIGIN, name),
        display_name: name.to_string(),
        summary: Some(summary.to_string()).filter(|s| !s.is_empty()),
        kind: PackageKind::Other,
        latest_version: latest.or_else(|| installed.clone()),
        installed_version: installed,
        icon: None,
        installed_size: None,
        ignored_updates: false,
    }
}

/// Descarga un `.sha1sum` con curl (sin root, con tiempo máximo).
fn fetch_text(url: &str) -> Option<String> {
    let out = std::process::Command::new("curl")
        .args([
            "--fail",
            "--location",
            "--silent",
            "--max-time",
            REMOTE_TIMEOUT_SECS,
            url,
        ])
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// ¿Toca `eopkg ur`? Bloqueante (lee el índice y consulta el mirror): va en `spawn_blocking`.
fn needs_sync() -> bool {
    let index_dir = Path::new(index::INDEX_DIR);
    let now = SystemTime::now();
    let remote = index::remote_changed(index_dir, fetch_text);
    index::should_sync(
        remote,
        index::last_sync(index_dir, &index::sync_stamp(), now),
        now,
    )
}

fn field(key: &str, value: impl Into<String>) -> InfoField {
    InfoField {
        key: key.into(),
        value: value.into(),
    }
}

#[async_trait]
impl Gem for EopkgGem {
    fn id(&self) -> GemId {
        GemId::Eopkg
    }

    async fn can_work(&self) -> Result<()> {
        if Path::new(EOPKG).exists() {
            Ok(())
        } else {
            Err(Error::GemUnavailable(
                GemId::Eopkg,
                gekko_i18n::t!("error-not-installed", tool = "eopkg"),
            ))
        }
    }

    async fn search(&self, query: &Query, ctx: &TaskContext) -> Result<SearchResult> {
        let words: Vec<&str> = query.text.split_whitespace().collect();
        if words.is_empty() {
            return Ok(SearchResult::default());
        }
        ctx.substatus(gekko_i18n::t!("substatus-searching", gem = "eopkg"));
        let mut args = vec!["sr"];
        args.extend(&words);
        let (found, installed) = tokio::join!(read(&args), installed_index());
        let installed = installed.unwrap_or_default();
        let limit = query.limit.unwrap_or(DEFAULT_SEARCH_LIMIT);
        let mut result = SearchResult::default();
        for entry in parsers::parse_search(&found?).into_iter().take(limit) {
            match installed.get(&entry.name) {
                Some(data) => {
                    let summary = if entry.summary.is_empty() {
                        &data.summary
                    } else {
                        &entry.summary
                    };
                    result.installed.push(package(
                        &entry.name,
                        summary,
                        data.version.clone(),
                        None,
                    ));
                }
                None => result
                    .available
                    .push(package(&entry.name, &entry.summary, None, None)),
            }
        }
        Ok(result)
    }

    async fn installed(&self, ctx: &TaskContext) -> Result<Vec<Package>> {
        ctx.substatus(gekko_i18n::t!("eopkg-reading-installed"));
        let index = installed_index().await?;
        let upgradable = upgradable().await.unwrap_or_default();
        let latest = repository_versions(&upgradable).await;
        Ok(index
            .iter()
            .map(|(name, data)| {
                package(
                    name,
                    &data.summary,
                    data.version.clone(),
                    latest.get(name).cloned(),
                )
            })
            .collect())
    }

    async fn updates(&self, ctx: &TaskContext) -> Result<Vec<PackageUpdate>> {
        ctx.substatus(gekko_i18n::t!("eopkg-checking-updates"));
        if tokio::task::spawn_blocking(needs_sync)
            .await
            .unwrap_or(true)
        {
            ctx.message(
                MessageLevel::Warning,
                "Solus",
                gekko_i18n::t!("eopkg-index-stale"),
            );
        }
        let names = upgradable().await?;
        let (installed, latest) = tokio::join!(installed_index(), repository_versions(&names));
        let installed = installed.unwrap_or_default();
        Ok(names
            .into_iter()
            .map(|name| PackageUpdate {
                from_version: installed
                    .get(&name)
                    .and_then(|d| d.version.clone())
                    .unwrap_or_else(|| "-".into()),
                to_version: latest.get(&name).cloned().unwrap_or_else(|| "nueva".into()),
                id: PackageId::new(GemId::Eopkg, ORIGIN, name),
            })
            .collect())
    }

    async fn install(&self, id: &PackageId, ctx: &TaskContext) -> Result<()> {
        ctx.status(gekko_i18n::t!("task-install", name = id.name.as_str()));
        let names = vec![id.name.clone()];
        // eopkg instala también las dependencias: se enseña cuál va en cada momento.
        helper::run_observed(Call::EopkgInstall { names: &names }, ctx, |ctx, line| {
            if let Some(pkg) = parsers::parse_installing_package(line) {
                ctx.substatus(format!("{} {}-{}", pkg.name, pkg.version, pkg.release));
            }
        })
        .await
    }

    async fn uninstall(&self, id: &PackageId, ctx: &TaskContext) -> Result<()> {
        let answer = ctx
            .confirm(
                gekko_i18n::t!("confirm-uninstall-title"),
                gekko_i18n::t!("eopkg-confirm-uninstall", name = id.name.as_str()),
                Vec::new(),
                false,
            )
            .await?;
        if !answer.accepted {
            return Err(Error::Cancelled);
        }
        ctx.status(gekko_i18n::t!("task-uninstall", name = id.name.as_str()));
        let names = vec![id.name.clone()];
        // `rmf` anuncia la lista (el paquete y sus huérfanas) antes de actuar: se enseña en cuanto está.
        let mut collector = parsers::TransactionTargetsCollector::removal();
        helper::run_observed(
            Call::EopkgRemove { names: &names },
            ctx,
            move |ctx, line| {
                if collector.feed(line) {
                    ctx.substatus(gekko_i18n::t!(
                        "eopkg-removing-list",
                        packages = collector.targets.join(", ")
                    ));
                }
            },
        )
        .await
    }

    /// Sincroniza antes de actualizar: la lista que vio el usuario sale del índice local, y si
    /// Solus publicó algo después, `eopkg up` lo dejaría fuera (Solus solo admite actualizaciones
    /// completas). Lo que aparece al sincronizar se añade al resumen.
    async fn upgrade(&self, ids: &[PackageId], ctx: &TaskContext) -> Result<()> {
        let known: HashSet<String> = upgradable().await.unwrap_or_default().into_iter().collect();
        if tokio::task::spawn_blocking(needs_sync)
            .await
            .unwrap_or(true)
        {
            ctx.status(gekko_i18n::t!("eopkg-syncing"));
            helper::run(Call::EopkgSync, ctx).await?;
            let _ = index::register_sync(&index::sync_stamp(), SystemTime::now());
        }
        let now_upgradable = upgradable().await?;
        let selected: HashSet<&str> = ids.iter().map(|id| id.name.as_str()).collect();
        let mut names: Vec<String> = now_upgradable
            .iter()
            .filter(|n| selected.contains(n.as_str()) || !known.contains(*n))
            .cloned()
            .collect();
        if names.is_empty() {
            ctx.message(
                MessageLevel::Info,
                "Solus",
                gekko_i18n::t!("nothing-to-update"),
            );
            return Ok(());
        }
        names.sort();
        let latest = repository_versions(&names).await;
        let options = names
            .iter()
            .map(|name| ConfirmOption {
                selected: true,
                locked: true,
                detail: latest.get(name).cloned(),
                description: (!known.contains(name) && !selected.contains(name.as_str()))
                    .then(|| gekko_i18n::t!("eopkg-appeared-on-sync")),
                ..ConfirmOption::new(name.clone(), name.clone())
            })
            .collect();
        let answer = ctx
            .confirm(
                gekko_i18n::t!("eopkg-confirm-upgrade-title"),
                gekko_i18n::t!("eopkg-confirm-upgrade-body"),
                options,
                true,
            )
            .await?;
        if !answer.accepted {
            return Err(Error::Cancelled);
        }
        ctx.status(gekko_i18n::t!(
            "status-upgrading-count",
            count = names.len()
        ));
        helper::run(Call::EopkgUpgrade { names: &names }, ctx).await
    }

    async fn info(&self, id: &PackageId) -> Result<PackageInfo> {
        let output = read(&["info", &id.name]).await?;
        let mut index = parsers::index_info_blocks(parsers::parse_info_blocks(&output));
        let sections = index.remove(&id.name).unwrap_or_default();
        let latest = sections
            .repository
            .as_ref()
            .and_then(|b| b.display_version());
        let Some(block) = sections.installed.or(sections.repository) else {
            return Err(Error::PackageNotFound(id.clone()));
        };
        let mut fields = vec![field("info.origin", ORIGIN)];
        if let Some(version) = block.display_version() {
            fields.push(field("info.version", version));
        }
        if let Some(latest) = latest {
            fields.push(field("info.latest", latest));
        }
        for (key, info_key) in [
            ("component", "info.component"),
            ("dependencies", "info.depends"),
            ("installed_size", "info.installed_size"),
            ("distribution", "info.distribution"),
        ] {
            if let Some(value) = block.get(key) {
                fields.push(field(info_key, value));
            }
        }
        Ok(PackageInfo {
            description: block
                .get("description")
                .or(block.get("summary"))
                .map(str::to_string),
            homepage: block.get("homepage").map(str::to_string),
            license: block.get("licenses").map(str::to_string),
            screenshots: Vec::new(),
            fields,
        })
    }

    async fn history(&self, _id: &PackageId) -> Result<Vec<HistoryEntry>> {
        // eopkg no lleva un historial de versiones por paquete (`eopkg hs` es por transacción).
        Ok(Vec::new())
    }
}
