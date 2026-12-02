//! Órdenes de `git` para los clones.
//!
//! - Nunca piden credenciales (`GIT_TERMINAL_PROMPT=0`): un repo privado o borrado falla en vez de
//!   dejar la tarea colgada esperando un usuario que no va a escribir nada.
//! - Salida en inglés (`LC_ALL=C`) y con tiempo límite.
//! - `pull` solo avanza (`--ff-only`): si el clon tiene cambios propios, nunca hace un merge.

use std::path::Path;
use std::time::{Duration, SystemTime};

use gekko_core::{Error, Result, TaskContext};
use tokio::process::Command;

/// Clonar o traer cambios de un repo grande puede tardar; consultar es casi instantáneo.
const NETWORK_TIMEOUT: Duration = Duration::from_secs(10 * 60);
const LOCAL_TIMEOUT: Duration = Duration::from_secs(30);

fn git(dir: Option<&Path>) -> Command {
    let mut cmd = Command::new("git");
    if let Some(dir) = dir {
        cmd.arg("-C").arg(dir);
    }
    cmd.env("GIT_TERMINAL_PROMPT", "0")
        .env("LC_ALL", "C")
        .stdin(std::process::Stdio::null())
        .kill_on_drop(true);
    cmd
}

async fn run(mut cmd: Command, timeout: Duration, ctx: Option<&TaskContext>) -> Result<String> {
    let child = cmd
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|err| Error::Other(format!("git: {err}")))?;
    let wait = tokio::time::timeout(timeout, child.wait_with_output());
    let output = match ctx {
        Some(ctx) => tokio::select! {
            out = wait => out,
            _ = ctx.cancelled() => return Err(Error::Cancelled),
        },
        None => wait.await,
    }
    .map_err(|_| Error::Other(gekko_i18n::t!("github-git-timeout")))?
    .map_err(|err| Error::Other(format!("git: {err}")))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
    } else {
        Err(Error::Command {
            command: "git".into(),
            message: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        })
    }
}

/// Clon superficial (solo el último commit): para seguir un proyecto no hace falta su historia.
pub async fn clone(url: &str, dest: &Path, ctx: &TaskContext) -> Result<()> {
    let mut cmd = git(None);
    cmd.args(["clone", "--depth", "1", "--quiet", "--", url])
        .arg(dest);
    run(cmd, NETWORK_TIMEOUT, Some(ctx)).await.map(drop)
}

/// ¿Pasó más de `max_age` desde el último `fetch`? (`git` deja la fecha en `.git/FETCH_HEAD`; un
/// clon recién hecho no lo tiene, y se toma la de `.git/HEAD`).
pub fn fetch_is_stale(dir: &Path, max_age: Duration) -> bool {
    let stamp = ["FETCH_HEAD", "HEAD"].iter().find_map(|f| {
        std::fs::metadata(dir.join(".git").join(f))
            .ok()?
            .modified()
            .ok()
    });
    stamp
        .and_then(|at| SystemTime::now().duration_since(at).ok())
        .is_none_or(|age| age >= max_age)
}

pub async fn fetch(dir: &Path) -> Result<()> {
    let mut cmd = git(Some(dir));
    cmd.args(["fetch", "--quiet"]);
    run(cmd, NETWORK_TIMEOUT, None).await.map(drop)
}

/// Commits que trae la rama remota y no tiene la local, y el commit remoto abreviado. `None` si la
/// rama no sigue a ninguna remota.
pub async fn behind(dir: &Path) -> Result<Option<(u32, String)>> {
    let mut count = git(Some(dir));
    count.args(["rev-list", "--count", "HEAD..@{u}"]);
    let Ok(count) = run(count, LOCAL_TIMEOUT, None).await else {
        return Ok(None);
    };
    let count: u32 = count
        .parse()
        .map_err(|_| Error::Other(format!("git rev-list: {count:?}")))?;
    let mut upstream = git(Some(dir));
    upstream.args(["rev-parse", "--short", "@{u}"]);
    Ok(Some((count, run(upstream, LOCAL_TIMEOUT, None).await?)))
}

pub async fn head(dir: &Path) -> Result<String> {
    let mut cmd = git(Some(dir));
    cmd.args(["rev-parse", "--short", "HEAD"]);
    run(cmd, LOCAL_TIMEOUT, None).await
}

/// `hash\tfecha\tasunto` del último commit.
pub async fn last_commit(dir: &Path) -> Result<String> {
    let mut cmd = git(Some(dir));
    cmd.args(["log", "-1", "--format=%h%x09%cs%x09%s"]);
    run(cmd, LOCAL_TIMEOUT, None).await
}

/// ¿Hay cambios sin commitear o archivos nuevos? (lo que se perdería al borrar el clon).
pub async fn is_dirty(dir: &Path) -> Result<bool> {
    let mut cmd = git(Some(dir));
    cmd.args(["status", "--porcelain"]);
    Ok(!run(cmd, LOCAL_TIMEOUT, None).await?.is_empty())
}

pub async fn pull(dir: &Path, ctx: &TaskContext) -> Result<()> {
    let mut cmd = git(Some(dir));
    cmd.args(["pull", "--ff-only", "--quiet"]);
    run(cmd, NETWORK_TIMEOUT, Some(ctx)).await.map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn sh(dir: &Path, args: &[&str]) {
        let mut cmd = git(Some(dir));
        cmd.args(args)
            .env("GIT_AUTHOR_NAME", "t")
            .env("GIT_AUTHOR_EMAIL", "t@t")
            .env("GIT_COMMITTER_NAME", "t")
            .env("GIT_COMMITTER_EMAIL", "t@t");
        run(cmd, LOCAL_TIMEOUT, None).await.unwrap();
    }

    /// Un «remoto» local con un commit, un clon, y un commit nuevo en el remoto.
    #[tokio::test]
    async fn sees_and_pulls_new_commits() {
        let base = std::env::temp_dir().join(format!("gekko-git-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let upstream = base.join("upstream");
        std::fs::create_dir_all(&upstream).unwrap();
        sh(&upstream, &["init", "--quiet", "-b", "main"]).await;
        std::fs::write(upstream.join("a"), "1").unwrap();
        sh(&upstream, &["add", "a"]).await;
        sh(&upstream, &["commit", "--quiet", "-m", "uno"]).await;

        let ctx = TaskContext::detached();
        let clone_dir = base.join("clon");
        // `file://` para que `--depth` aplique como con un remoto de verdad.
        clone(&format!("file://{}", upstream.display()), &clone_dir, &ctx)
            .await
            .unwrap();
        assert_eq!(behind(&clone_dir).await.unwrap().map(|b| b.0), Some(0));

        std::fs::write(upstream.join("a"), "2").unwrap();
        sh(&upstream, &["commit", "--quiet", "-am", "dos"]).await;
        fetch(&clone_dir).await.unwrap();
        assert!(!fetch_is_stale(&clone_dir, Duration::from_secs(60)));
        let (count, upstream_head) = behind(&clone_dir).await.unwrap().unwrap();
        assert_eq!(count, 1);

        pull(&clone_dir, &ctx).await.unwrap();
        assert_eq!(head(&clone_dir).await.unwrap(), upstream_head);
        assert_eq!(behind(&clone_dir).await.unwrap().map(|b| b.0), Some(0));
        assert!(last_commit(&clone_dir).await.unwrap().ends_with("\tdos"));
        assert!(!is_dirty(&clone_dir).await.unwrap());
        std::fs::write(clone_dir.join("nuevo"), "x").unwrap();
        assert!(is_dirty(&clone_dir).await.unwrap());
        let _ = std::fs::remove_dir_all(&base);
    }
}
