//! Gem de Flatpak: apps y runtimes de las instalaciones de sistema y de usuario.
//!
//! Lecturas con libflatpak (`refs`), búsqueda y transacciones con el ejecutable `flatpak` (`cli`).

mod cli;
mod icons;
mod refs;

use async_trait::async_trait;
use gekko_core::{
    Error, Gem, GemId, HistoryEntry, InfoField, Package, PackageId, PackageInfo, PackageKind,
    PackageUpdate, Query, Result, SearchResult, TaskContext,
};
use refs::{Installed, Scope, origin, parse_origin, short_commit};
use std::collections::{BTreeMap, HashMap};

/// Tipo aproximado de un resultado de búsqueda (solo para mostrarlo): las extensiones de los
/// runtimes de freedesktop, GNOME y KDE se llaman `<runtime>.Platform.*` o `<runtime>.Sdk.*`.
fn guess_kind(id: &str) -> PackageKind {
    if id.contains(".Platform.")
        || id.contains(".Sdk.")
        || id.ends_with(".Platform")
        || id.ends_with(".Sdk")
    {
        PackageKind::Runtime
    } else {
        PackageKind::App
    }
}

#[derive(Default)]
pub struct FlatpakGem;

impl FlatpakGem {
    pub fn new() -> Self {
        Self
    }

    async fn blocking<T, F>(op: F) -> Result<T>
    where
        T: Send + 'static,
        F: FnOnce() -> std::result::Result<T, String> + Send + 'static,
    {
        tokio::task::spawn_blocking(op)
            .await
            .map_err(|err| Error::Other(err.to_string()))?
            .map_err(|err| Error::Other(format!("flatpak: {err}")))
    }

    fn scope_of(id: &PackageId) -> Result<(Scope, String)> {
        parse_origin(&id.origin)
            .map(|(scope, remote)| (scope, remote.to_string()))
            .ok_or_else(|| {
                Error::Other(gekko_i18n::t!(
                    "flatpak-invalid-origin",
                    origin = id.origin.as_str()
                ))
            })
    }
}

fn to_package(r: &Installed) -> Package {
    let version = r.display_version();
    Package {
        id: PackageId::new(
            GemId::Flatpak,
            origin(r.scope, &r.remote),
            r.full_ref.clone(),
        ),
        display_name: r.name.clone().unwrap_or_else(|| r.id.clone()),
        summary: r.summary.clone(),
        kind: if r.is_app {
            PackageKind::App
        } else {
            PackageKind::Runtime
        },
        installed_version: Some(version.clone()),
        latest_version: Some(version),
        // Los runtimes y extensiones no traen icono: no vale la pena buscarlo.
        icon: r
            .is_app
            .then(|| icons::for_installed(r.scope, &r.id, &r.remote))
            .flatten(),
        installed_size: Some(r.installed_size),
        ignored_updates: false,
    }
}

fn field(key: &str, value: impl Into<String>) -> InfoField {
    InfoField {
        key: key.into(),
        value: value.into(),
    }
}

#[async_trait]
impl Gem for FlatpakGem {
    fn id(&self) -> GemId {
        GemId::Flatpak
    }

    async fn can_work(&self) -> Result<()> {
        if std::path::Path::new("/usr/bin/flatpak").exists() {
            Ok(())
        } else {
            Err(Error::GemUnavailable(
                GemId::Flatpak,
                gekko_i18n::t!("error-not-installed", tool = "flatpak"),
            ))
        }
    }

    async fn search(&self, query: &Query, ctx: &TaskContext) -> Result<SearchResult> {
        let text = query.text.trim();
        if text.is_empty() {
            return Ok(SearchResult::default());
        }
        ctx.substatus(gekko_i18n::t!("substatus-searching", gem = "flatpak"));
        let installed = Self::blocking(refs::list_installed).await?;
        let by_id_branch: HashMap<(&str, &str), &Installed> = installed
            .iter()
            .map(|r| ((r.id.as_str(), r.branch.as_str()), r))
            .collect();
        let hits = cli::search(text).await?;

        let mut result = SearchResult::default();
        for hit in hits {
            let Some(remote) = hit.remotes.first() else {
                continue;
            };
            // La búsqueda no dice si es app o runtime: ref parcial, que `flatpak install` resuelve.
            let partial = format!("{}//{}", hit.id, hit.branch);
            match by_id_branch.get(&(hit.id.as_str(), hit.branch.as_str())) {
                Some(local) => result.installed.push(Package {
                    latest_version: Some(hit.version.clone()).filter(|v| !v.is_empty()),
                    ..to_package(local)
                }),
                None => result.available.push(Package {
                    // Lo nuevo va a la instalación de sistema, como `flatpak install` por defecto.
                    kind: guess_kind(&hit.id),
                    id: PackageId::new(GemId::Flatpak, origin(Scope::System, remote), partial),
                    display_name: hit.name,
                    summary: Some(hit.summary).filter(|s| !s.is_empty()),
                    installed_version: None,
                    icon: icons::for_search_hit(&hit.id, remote),
                    latest_version: Some(hit.version).filter(|v| !v.is_empty()),
                    installed_size: None,
                    ignored_updates: false,
                }),
            }
        }
        if let Some(limit) = query.limit {
            result.available.truncate(limit);
        }
        Ok(result)
    }

    async fn installed(&self, _ctx: &TaskContext) -> Result<Vec<Package>> {
        let installed = Self::blocking(refs::list_installed).await?;
        Ok(installed.iter().map(to_package).collect())
    }

    async fn updates(&self, ctx: &TaskContext) -> Result<Vec<PackageUpdate>> {
        ctx.substatus(gekko_i18n::t!("flatpak-checking-remotes"));
        let updates = Self::blocking(refs::list_updates).await?;
        Ok(updates
            .iter()
            .filter(|r| !refs::is_hidden_extension(&r.id))
            .map(|r| PackageUpdate {
                id: PackageId::new(
                    GemId::Flatpak,
                    origin(r.scope, &r.remote),
                    r.full_ref.clone(),
                ),
                from_version: r.display_version(),
                to_version: r
                    .latest_commit
                    .as_deref()
                    .map(short_commit)
                    .unwrap_or_else(|| "nueva".into()),
            })
            .collect())
    }

    async fn install(&self, id: &PackageId, ctx: &TaskContext) -> Result<()> {
        let (scope, remote) = Self::scope_of(id)?;
        ctx.status(gekko_i18n::t!("task-install", name = id.name.as_str()));
        cli::run(
            cli::Op::Install {
                remote: &remote,
                full_ref: &id.name,
            },
            scope,
            ctx,
        )
        .await
    }

    async fn uninstall(&self, id: &PackageId, ctx: &TaskContext) -> Result<()> {
        let (scope, _) = Self::scope_of(id)?;
        let answer = ctx
            .confirm(
                gekko_i18n::t!("confirm-uninstall-title"),
                gekko_i18n::t!("flatpak-confirm-uninstall", name = id.name.as_str()),
                Vec::new(),
                false,
            )
            .await?;
        if !answer.accepted {
            return Err(Error::Cancelled);
        }
        ctx.status(gekko_i18n::t!("task-uninstall", name = id.name.as_str()));
        cli::run(cli::Op::Uninstall { full_ref: &id.name }, scope, ctx).await
    }

    async fn upgrade(&self, ids: &[PackageId], ctx: &TaskContext) -> Result<()> {
        // Por instalación. Las extensiones .Locale/.Debug pendientes van con lo elegido.
        let pending = Self::blocking(refs::list_updates).await?;
        let mut by_scope: BTreeMap<&'static str, (Scope, Vec<String>)> = BTreeMap::new();
        for id in ids {
            let (scope, _) = Self::scope_of(id)?;
            by_scope
                .entry(scope.as_str())
                .or_insert_with(|| (scope, Vec::new()))
                .1
                .push(id.name.clone());
        }
        for (scope, refs_to_update) in by_scope.values_mut() {
            refs_to_update.extend(
                pending
                    .iter()
                    .filter(|r| r.scope == *scope && refs::is_hidden_extension(&r.id))
                    .map(|r| r.full_ref.clone()),
            );
            refs_to_update.sort();
            refs_to_update.dedup();
        }
        for (scope, refs_to_update) in by_scope.values() {
            ctx.status(gekko_i18n::t!(
                "flatpak-upgrading-scope",
                scope = scope.as_str()
            ));
            cli::run(
                cli::Op::Update {
                    refs: refs_to_update,
                },
                *scope,
                ctx,
            )
            .await?;
        }
        Ok(())
    }

    async fn info(&self, id: &PackageId) -> Result<PackageInfo> {
        let installed = Self::blocking(refs::list_installed).await?;
        let Some(r) = installed
            .into_iter()
            .find(|r| r.full_ref == id.name && origin(r.scope, &r.remote) == id.origin)
        else {
            return Ok(PackageInfo {
                fields: vec![
                    field("info.origin", &id.origin),
                    field("info.ref", &id.name),
                ],
                ..PackageInfo::default()
            });
        };
        let mut fields = vec![
            field("info.origin", origin(r.scope, &r.remote)),
            field("info.ref", &r.full_ref),
            field("info.version", r.display_version()),
        ];
        if let Some(commit) = &r.commit {
            fields.push(field("info.commit", short_commit(commit)));
        }
        if let Some(eol) = &r.eol {
            fields.push(field("info.eol", eol));
        }
        Ok(PackageInfo {
            description: r.summary,
            homepage: None,
            license: r.license,
            screenshots: Vec::new(),
            fields,
        })
    }

    async fn history(&self, id: &PackageId) -> Result<Vec<HistoryEntry>> {
        // Flatpak no guarda un historial local de versiones; el de los remotos llegará con el downgrade.
        let installed = Self::blocking(refs::list_installed).await?;
        Ok(installed
            .into_iter()
            .filter(|r| r.full_ref == id.name)
            .map(|r| HistoryEntry {
                version: r.display_version(),
                date: None,
                is_current: true,
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Contra el sistema real: `cargo test -p gem-flatpak -- --ignored --nocapture`.
    #[tokio::test]
    #[ignore = "lee Flatpak del sistema y busca en Flathub"]
    async fn real_installed_updates_and_search() {
        let backend = gekko_core::Backend::new(vec![std::sync::Arc::new(FlatpakGem::new())]);
        let installed = backend.installed().await.unwrap();
        println!("{} instalados", installed.len());
        let updates = backend.updates().await.unwrap();
        println!("{} actualizaciones", updates.len());
        for u in &updates {
            println!("  {} {} → {}", u.id, u.from_version, u.to_version);
        }
        let found = backend.search(Query::new("firefox")).await.unwrap();
        println!(
            "búsqueda: {} instalados, {} disponibles",
            found.installed.len(),
            found.available.len()
        );
        assert!(!found.is_empty());
    }
}
