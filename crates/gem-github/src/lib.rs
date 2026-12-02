//! Gem de GitHub: clonar repositorios y seguirles el paso.
//!
//! - **Instalados:** los clones de `repos_dir` (mismo lugar y formato que la versión Python).
//! - **Instalar:** `git clone` superficial. Solo clona: compilar un repo arbitrario ejecuta código
//!   de terceros, y eso llega después con confirmación explícita (como en Python, `clone_only`).
//! - **Actualizaciones:** commits que trae la rama remota; el `fetch` se repite como mucho cada hora.
//! - **Actualizar:** `git pull --ff-only`.
//! - **Quitar:** borra el clon, salvo que tenga cambios sin guardar.
//! - **Buscar:** solo si se pide de forma explícita (`dueño/repo`, una URL de GitHub o `gh:texto`):
//!   la API sin token da 60 consultas por hora, y buscar en cada tecla las gastaría en un minuto.

mod api;
mod build;
mod compile;
mod git;
mod repo;

use std::path::{Path, PathBuf};
use std::time::Duration;

use async_trait::async_trait;
use gekko_core::{
    Error, Gem, GemId, HistoryEntry, InfoField, Package, PackageId, PackageInfo, PackageKind,
    PackageUpdate, Query, Result, SearchResult, TaskContext,
};

pub const ORIGIN: &str = "github";
/// Prefijo que pide buscar texto libre en GitHub (como en la versión Python).
pub const SEARCH_PREFIX: &str = "gh:";
const DEFAULT_SEARCH_LIMIT: usize = 10;
const FETCH_MAX_AGE: Duration = Duration::from_secs(60 * 60);

#[derive(Debug, Default)]
pub struct GithubGem;

impl GithubGem {
    pub fn new() -> Self {
        Self
    }
}

fn root() -> Result<PathBuf> {
    repo::repos_dir().ok_or_else(|| Error::Other(gekko_i18n::t!("error-no-home")))
}

async fn blocking<T, F>(op: F) -> Result<T>
where
    T: Send + 'static,
    F: FnOnce() -> std::result::Result<T, String> + Send + 'static,
{
    tokio::task::spawn_blocking(op)
        .await
        .map_err(|err| Error::Other(err.to_string()))?
        .map_err(|err| Error::Other(format!("GitHub: {err}")))
}

fn field(key: &str, value: impl Into<String>) -> InfoField {
    InfoField {
        key: key.into(),
        value: value.into(),
    }
}

fn find(id: &PackageId) -> Result<repo::Clone> {
    repo::find(&root()?, &id.name).ok_or_else(|| Error::PackageNotFound(id.clone()))
}

fn version_of(branch: Option<&str>, head: &str) -> String {
    match branch {
        Some(branch) => format!("{branch}@{head}"),
        None => head.to_owned(),
    }
}

async fn installed_package(clone: &repo::Clone) -> Package {
    let head = git::head(&clone.path).await.unwrap_or_else(|_| "?".into());
    let version = version_of(repo::branch(&clone.path).as_deref(), &head);
    Package {
        id: PackageId::new(GemId::Github, ORIGIN, clone.key.clone()),
        display_name: clone.key.clone(),
        summary: repo::origin_url(&clone.path),
        kind: PackageKind::Other,
        installed_version: Some(version.clone()),
        latest_version: Some(version),
        icon: None,
        installed_size: None,
        ignored_updates: false,
    }
}

fn available_package(found: &api::Repository) -> Option<Package> {
    let (owner, name) = found.owner_and_name()?;
    Some(Package {
        id: PackageId::new(GemId::Github, ORIGIN, format!("{owner}/{name}")),
        display_name: found.full_name.clone(),
        summary: found.description.clone(),
        kind: PackageKind::Other,
        installed_version: None,
        latest_version: None,
        icon: None,
        installed_size: None,
        ignored_updates: false,
    })
}

/// Lo que pidió el usuario: `dueño/repo` o URL → ese repo; `gh:texto` → búsqueda; otra cosa, nada.
#[derive(Debug, PartialEq, Eq)]
enum Wanted {
    Repository(String, String),
    Search(String),
    Nothing,
}

fn wanted(text: &str) -> Wanted {
    let text = text.trim();
    let (forced, rest) = match text.get(..SEARCH_PREFIX.len()) {
        Some(prefix) if prefix.eq_ignore_ascii_case(SEARCH_PREFIX) => {
            (true, text[SEARCH_PREFIX.len()..].trim())
        }
        _ => (false, text),
    };
    if let Some((owner, name)) = repo::parse_github(rest) {
        Wanted::Repository(owner, name)
    } else if forced && !rest.is_empty() {
        Wanted::Search(rest.to_owned())
    } else {
        Wanted::Nothing
    }
}

const OPTION_CLONE_ONLY: &str = "clone-only";
const OPTION_BUILD: &str = "build";

/// Después de clonar: si el repo se sabe compilar, lo ofrece (por defecto, solo clonar).
async fn offer_build(key: &str, dir: &Path, ctx: &TaskContext) -> Result<()> {
    let Some(method) = build::detect(dir) else {
        ctx.log(gekko_i18n::t!("github-no-build-method", repo = key));
        return Ok(());
    };
    if build::find_tool(method.tool()).is_none() {
        ctx.message(
            gekko_core::MessageLevel::Info,
            "GitHub",
            gekko_i18n::t!(
                "github-tool-missing",
                repo = key,
                method = method.as_str(),
                tool = method.tool()
            ),
        );
        return Ok(());
    }
    let options = vec![
        gekko_core::ConfirmOption {
            selected: true,
            ..gekko_core::ConfirmOption::new(
                OPTION_CLONE_ONLY,
                gekko_i18n::t!("github-option-clone-only"),
            )
        },
        gekko_core::ConfirmOption {
            selected: false,
            description: Some(method.command_line().to_owned()),
            ..gekko_core::ConfirmOption::new(
                OPTION_BUILD,
                gekko_i18n::t!("github-option-build", method = method.as_str()),
            )
        },
    ];
    let answer = ctx
        .confirm(
            gekko_i18n::t!("github-build-title", repo = key),
            gekko_i18n::t!(
                "github-build-body",
                repo = key,
                method = method.as_str(),
                command = method.command_line()
            ),
            options,
            false,
        )
        .await?;
    if !answer.accepted || !answer.selected.iter().any(|o| o == OPTION_BUILD) {
        return Ok(());
    }
    build_and_record(key, dir, method, ctx).await
}

async fn build_and_record(
    key: &str,
    dir: &Path,
    method: build::Method,
    ctx: &TaskContext,
) -> Result<()> {
    let artifacts = compile::build_and_install(method, dir, key, ctx).await?;
    let entry = build::Entry {
        build_method: Some(method.as_str().to_owned()),
        artifacts,
        clone_path: Some(dir.to_string_lossy().into_owned()),
        repo_url: repo::origin_url(dir),
    };
    let path = build::registry_path();
    build::set_entry(&path, key, Some(entry))
        .map_err(|err| Error::Other(format!("{}: {err}", path.display())))
}

/// Lo que se compiló de este clon, si se compiló.
fn built_entry(key: &str) -> Option<build::Entry> {
    build::read_registry(&build::registry_path())
        .remove(key)
        .filter(|e| e.method().is_some())
}

#[async_trait]
impl Gem for GithubGem {
    fn id(&self) -> GemId {
        GemId::Github
    }

    async fn can_work(&self) -> Result<()> {
        if std::path::Path::new("/usr/bin/git").exists() {
            Ok(())
        } else {
            Err(Error::GemUnavailable(
                GemId::Github,
                gekko_i18n::t!("error-not-installed", tool = "git"),
            ))
        }
    }

    async fn search(&self, query: &Query, ctx: &TaskContext) -> Result<SearchResult> {
        let found: Vec<api::Repository> = match wanted(&query.text) {
            Wanted::Nothing => return Ok(SearchResult::default()),
            Wanted::Repository(owner, name) => {
                blocking(move || api::repository(&owner, &name).map(|r| vec![r])).await?
            }
            Wanted::Search(text) => {
                let limit = query.limit.unwrap_or(DEFAULT_SEARCH_LIMIT);
                blocking(move || api::search(&text, limit)).await?
            }
        };
        let root = root()?;
        let mut result = SearchResult::default();
        for repository in &found {
            ctx.check_cancelled()?;
            let Some(package) = available_package(repository) else {
                continue;
            };
            match repo::find(&root, &package.id.name) {
                Some(clone) => result.installed.push(installed_package(&clone).await),
                None => result.available.push(package),
            }
        }
        Ok(result)
    }

    async fn installed(&self, _ctx: &TaskContext) -> Result<Vec<Package>> {
        let mut out = Vec::new();
        for clone in repo::list(&root()?) {
            out.push(installed_package(&clone).await);
        }
        Ok(out)
    }

    async fn updates(&self, ctx: &TaskContext) -> Result<Vec<PackageUpdate>> {
        let mut out = Vec::new();
        for clone in repo::list(&root()?) {
            ctx.check_cancelled()?;
            // Un repo borrado o sin red no debe esconder las actualizaciones de los demás.
            if git::fetch_is_stale(&clone.path, FETCH_MAX_AGE)
                && let Err(err) = git::fetch(&clone.path).await
            {
                ctx.log(format!("[github] {}: {err}", clone.key));
                continue;
            }
            match git::behind(&clone.path).await {
                Ok(Some((count, upstream))) if count > 0 => {
                    let head = git::head(&clone.path).await?;
                    let branch = repo::branch(&clone.path);
                    out.push(PackageUpdate {
                        id: PackageId::new(GemId::Github, ORIGIN, clone.key.clone()),
                        from_version: version_of(branch.as_deref(), &head),
                        to_version: version_of(branch.as_deref(), &upstream),
                    });
                }
                Ok(_) => {}
                Err(err) => ctx.log(format!("[github] {}: {err}", clone.key)),
            }
        }
        Ok(out)
    }

    async fn install(&self, id: &PackageId, ctx: &TaskContext) -> Result<()> {
        let (owner, name) = repo::parse_github(&id.name).ok_or_else(|| {
            Error::Other(gekko_i18n::t!("github-not-a-repo", name = id.name.as_str()))
        })?;
        let target = repo::target(&root()?, &owner, &name).ok_or_else(|| {
            Error::Other(gekko_i18n::t!(
                "github-invalid-name",
                name = id.name.as_str()
            ))
        })?;
        if target.exists() {
            return Err(Error::Other(gekko_i18n::t!(
                "github-target-exists",
                path = target.display().to_string()
            )));
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|err| Error::Other(format!("{}: {err}", parent.display())))?;
        }
        ctx.substatus(gekko_i18n::t!(
            "github-cloning",
            repo = format!("{owner}/{name}")
        ));
        let result = git::clone(&repo::clone_url(&owner, &name), &target, ctx).await;
        if result.is_err() {
            // Un clon a medias (cancelado o sin red) no debe quedar como «instalado».
            let _ = std::fs::remove_dir_all(&target);
            return result;
        }
        // Si no se compila (o la compilación falla), el clon se queda: ya está instalado como clon.
        offer_build(&format!("{owner}/{name}"), &target, ctx).await
    }

    async fn uninstall(&self, id: &PackageId, ctx: &TaskContext) -> Result<()> {
        let clone = find(id)?;
        if git::is_dirty(&clone.path).await? {
            return Err(Error::Other(gekko_i18n::t!(
                "github-dirty",
                repo = clone.key.as_str(),
                path = clone.path.display().to_string()
            )));
        }
        if let Some(entry) = built_entry(&clone.key)
            && let Some(method) = entry.method()
            && !entry.artifacts.is_empty()
        {
            let answer = ctx
                .confirm(
                    gekko_i18n::t!("confirm-uninstall-title"),
                    gekko_i18n::t!(
                        "github-uninstall-built-body",
                        repo = clone.key.as_str(),
                        method = method.as_str(),
                        artifacts = entry.artifacts.join(", ")
                    ),
                    Vec::new(),
                    false,
                )
                .await?;
            if !answer.accepted {
                return Err(Error::Cancelled);
            }
            compile::uninstall_artifacts(method, &entry.artifacts, ctx).await?;
        }
        ctx.substatus(gekko_i18n::t!("status-removing", name = clone.key.as_str()));
        let _ = build::set_entry(&build::registry_path(), &clone.key, None);
        std::fs::remove_dir_all(&clone.path)
            .map_err(|err| Error::Other(format!("{}: {err}", clone.path.display())))?;
        // Si era el último repo de ese dueño, su carpeta vacía tampoco sirve.
        if let Some(owner_dir) = clone.path.parent()
            && owner_dir != root()?
        {
            let _ = std::fs::remove_dir(owner_dir);
        }
        Ok(())
    }

    async fn upgrade(&self, ids: &[PackageId], ctx: &TaskContext) -> Result<()> {
        let total = ids.len().max(1);
        for (done, id) in ids.iter().enumerate() {
            ctx.check_cancelled()?;
            let clone = find(id)?;
            ctx.status(gekko_i18n::t!(
                "status-upgrading-name",
                name = clone.key.as_str()
            ));
            ctx.progress(u8::try_from(done * 100 / total).ok());
            git::pull(&clone.path, ctx).await?;
            if let Some(method) = built_entry(&clone.key).and_then(|e| e.method()) {
                let answer = ctx
                    .confirm(
                        gekko_i18n::t!("github-rebuild-title", repo = clone.key.as_str()),
                        gekko_i18n::t!(
                            "github-rebuild-body",
                            repo = clone.key.as_str(),
                            method = method.as_str(),
                            command = method.command_line()
                        ),
                        Vec::new(),
                        false,
                    )
                    .await?;
                if answer.accepted {
                    build_and_record(&clone.key, &clone.path, method, ctx).await?;
                }
            }
        }
        ctx.progress(Some(100));
        Ok(())
    }

    async fn info(&self, id: &PackageId) -> Result<PackageInfo> {
        if let Some(clone) = repo::find(&root()?, &id.name) {
            let mut fields = vec![field("info.origin", ORIGIN)];
            if let Some(url) = repo::origin_url(&clone.path) {
                fields.push(field("info.repository", url));
            }
            if let Some(branch) = repo::branch(&clone.path) {
                fields.push(field("info.branch", branch));
            }
            if let Ok(last) = git::last_commit(&clone.path).await {
                fields.push(field("info.last_commit", last.replace('\t', " · ")));
            }
            fields.push(field("info.file", clone.path.to_string_lossy()));
            if let Some(entry) = built_entry(&clone.key)
                && let Some(method) = entry.method()
            {
                fields.push(field("info.build_method", method.as_str()));
                fields.push(field("info.artifacts", entry.artifacts.join(", ")));
            }
            return Ok(PackageInfo {
                homepage: repo::origin_url(&clone.path),
                fields,
                ..PackageInfo::default()
            });
        }
        // No clonado: lo que diga GitHub.
        let (owner, name) =
            repo::parse_github(&id.name).ok_or_else(|| Error::PackageNotFound(id.clone()))?;
        let found = blocking(move || api::repository(&owner, &name)).await?;
        let mut fields = vec![
            field("info.origin", ORIGIN),
            field("info.stars", found.stargazers_count.to_string()),
        ];
        if found.archived {
            fields.push(field("info.archived", gekko_i18n::t!("value-yes")));
        }
        Ok(PackageInfo {
            description: found.description.clone(),
            homepage: Some(format!("https://github.com/{}", found.full_name)),
            license: found.license_id().map(str::to_owned),
            screenshots: Vec::new(),
            fields,
        })
    }

    async fn history(&self, _id: &PackageId) -> Result<Vec<HistoryEntry>> {
        Ok(Vec::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_only_when_asked() {
        assert_eq!(
            wanted("The-Gekko/The-Gekko-Bauh"),
            Wanted::Repository("The-Gekko".into(), "The-Gekko-Bauh".into())
        );
        assert_eq!(
            wanted("gh: https://github.com/a/b"),
            Wanted::Repository("a".into(), "b".into())
        );
        assert_eq!(wanted("GH:rust gui"), Wanted::Search("rust gui".into()));
        assert_eq!(
            wanted("firefox"),
            Wanted::Nothing,
            "texto suelto: no gasta la API"
        );
        assert_eq!(wanted("gh:"), Wanted::Nothing);
        assert_eq!(
            wanted("ñ"),
            Wanted::Nothing,
            "un prefijo cortado a media letra no truena"
        );
    }

    #[test]
    fn versions_show_branch_and_commit() {
        assert_eq!(version_of(Some("main"), "abc1234"), "main@abc1234");
        assert_eq!(version_of(None, "abc1234"), "abc1234");
    }
}
