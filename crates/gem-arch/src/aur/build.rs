//! Descarga y compilación de paquetes del AUR, siempre como el usuario (nunca root).
//!
//! Cada `pkgbase` vive en `~/.cache/gekko-bauh/aur/<pkgbase>`, un clon de
//! `https://aur.archlinux.org/<pkgbase>.git`. `makepkg` compila ahí sin `-s` (las dependencias ya
//! las instaló el helper) y `makepkg --packagelist` dice qué archivos salieron.

use gekko_core::{Error, Result, TaskContext};
use gekko_helper::ops::validate_name;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::process::Command;
use tokio::sync::mpsc;

const AUR_GIT: &str = "https://aur.archlinux.org";

pub fn aur_root() -> PathBuf {
    let base = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")))
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    base.join("gekko-bauh").join("aur")
}

/// Ruta del clon de `base`. El nombre se valida porque forma parte de una ruta y de una URL.
pub fn base_dir(root: &Path, base: &str) -> Result<PathBuf> {
    validate_name(base).map_err(|err| Error::Other(err.to_string()))?;
    Ok(root.join(base))
}

async fn forward<R: AsyncRead + Unpin>(reader: R, tx: mpsc::UnboundedSender<String>) {
    let mut lines = BufReader::new(reader).lines();
    while let Ok(Some(line)) = lines.next_line().await {
        if tx.send(line).is_err() {
            break;
        }
    }
}

/// Ejecuta `cmd` mandando su salida al log. Si se cancela la tarea, mata el proceso: compilar es
/// trabajo del usuario en su caché, cortarlo no deja nada roto.
async fn run_streaming(mut cmd: Command, what: &str, ctx: &TaskContext) -> Result<()> {
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|err| Error::Command {
            command: what.into(),
            message: err.to_string(),
        })?;
    let (tx, mut rx) = mpsc::unbounded_channel();
    if let Some(out) = child.stdout.take() {
        tokio::spawn(forward(out, tx.clone()));
    }
    if let Some(err) = child.stderr.take() {
        tokio::spawn(forward(err, tx.clone()));
    }
    drop(tx);

    let mut tail: Vec<String> = Vec::new();
    loop {
        tokio::select! {
            line = rx.recv() => match line {
                Some(line) => {
                    ctx.log(line.clone());
                    if tail.len() == 8 {
                        tail.remove(0);
                    }
                    tail.push(line);
                }
                None => break,
            },
            () = ctx.cancelled() => {
                let _ = child.kill().await;
                return Err(Error::Cancelled);
            }
        }
    }
    let status = child.wait().await.map_err(|err| Error::Command {
        command: what.into(),
        message: err.to_string(),
    })?;
    if status.success() {
        Ok(())
    } else {
        Err(Error::Command {
            command: what.into(),
            message: format!(
                "{}:\n{}",
                gekko_i18n::t!("command-exit-status", status = status.to_string()),
                tail.join("\n")
            ),
        })
    }
}

/// Clona `base` o, si ya estaba, lo pone al día con lo que hay en el AUR.
pub async fn fetch(root: &Path, base: &str, ctx: &TaskContext) -> Result<PathBuf> {
    let dir = base_dir(root, base)?;
    std::fs::create_dir_all(root)
        .map_err(|err| Error::Other(format!("{}: {err}", root.display())))?;
    if dir.join(".git").is_dir() {
        let mut fetch = Command::new("git");
        fetch
            .arg("-C")
            .arg(&dir)
            .args(["fetch", "--quiet", "origin"]);
        run_streaming(fetch, "git fetch", ctx).await?;
        // El clon es caché nuestra: lo que manda es el AUR.
        let mut reset = Command::new("git");
        reset
            .arg("-C")
            .arg(&dir)
            .args(["reset", "--quiet", "--hard", "origin/master"]);
        run_streaming(reset, "git reset", ctx).await?;
    } else {
        let mut clone = Command::new("git");
        clone
            .args(["clone", "--quiet", &format!("{AUR_GIT}/{base}.git")])
            .arg(&dir);
        run_streaming(clone, "git clone", ctx).await?;
    }
    if !dir.join("PKGBUILD").is_file() {
        return Err(Error::Other(gekko_i18n::t!(
            "arch-aur-no-pkgbuild",
            name = base
        )));
    }
    Ok(dir)
}

pub fn read_pkgbuild(dir: &Path) -> Result<String> {
    std::fs::read_to_string(dir.join("PKGBUILD"))
        .map_err(|err| Error::Other(format!("{}: {err}", dir.display())))
}

/// `makepkg -f -c --noconfirm --nocheck` en el clon.
pub async fn build(dir: &Path, ctx: &TaskContext) -> Result<()> {
    let mut makepkg = Command::new("makepkg");
    makepkg
        .current_dir(dir)
        .args(["-f", "-c", "--noconfirm", "--nocheck", "--noprogressbar"]);
    run_streaming(makepkg, "makepkg", ctx).await
}

/// Archivos que produce (o produjo) `makepkg` en `dir`.
pub async fn package_files(dir: &Path) -> Result<Vec<String>> {
    let out = Command::new("makepkg")
        .current_dir(dir)
        .arg("--packagelist")
        .output()
        .await
        .map_err(|err| Error::Command {
            command: "makepkg --packagelist".into(),
            message: err.to_string(),
        })?;
    if !out.status.success() {
        return Err(Error::Command {
            command: "makepkg --packagelist".into(),
            message: String::from_utf8_lossy(&out.stderr).into_owned(),
        });
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect())
}

/// `pkgname` de `/ruta/foo-bar-1.2-3-x86_64.pkg.tar.zst` → `foo-bar` (lo que queda al quitar
/// arquitectura, pkgrel y pkgver, que nunca llevan guiones).
pub fn pkgname_of(path: &str) -> Option<&str> {
    let file = path.rsplit('/').next()?;
    let stem = file.split(".pkg.tar").next()?;
    let mut parts = stem.rsplitn(4, '-');
    let (_arch, _rel, _ver) = (parts.next()?, parts.next()?, parts.next()?);
    parts.next().filter(|name| !name.is_empty())
}

/// De los archivos de un `pkgbase`, los de `names` (deja fuera `-debug` y paquetes divididos
/// que nadie pidió).
pub fn pick_files(files: &[String], names: &[String]) -> Vec<String> {
    files
        .iter()
        .filter(|f| pkgname_of(f).is_some_and(|n| names.iter().any(|want| want == n)))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pkgname_from_built_file() {
        assert_eq!(
            pkgname_of("/c/aur/yay-bin/yay-bin-13.1.0-1-x86_64.pkg.tar.zst"),
            Some("yay-bin")
        );
        assert_eq!(
            pkgname_of("/x/foo-1:2.0.r3.gabc-2-any.pkg.tar.xz"),
            Some("foo")
        );
        assert_eq!(
            pkgname_of("/x/a-b-c-debug-1.0-1-x86_64.pkg.tar.zst"),
            Some("a-b-c-debug")
        );
        assert_eq!(pkgname_of("/x/raro.pkg.tar.zst"), None);
    }

    #[test]
    fn pick_only_requested_split_packages() {
        let files = vec![
            "/c/foo/foo-core-1.0-1-x86_64.pkg.tar.zst".to_string(),
            "/c/foo/foo-gui-1.0-1-x86_64.pkg.tar.zst".to_string(),
            "/c/foo/foo-core-debug-1.0-1-x86_64.pkg.tar.zst".to_string(),
        ];
        assert_eq!(
            pick_files(&files, &["foo-gui".to_string()]),
            ["/c/foo/foo-gui-1.0-1-x86_64.pkg.tar.zst"]
        );
    }

    #[test]
    fn base_dir_rejects_path_tricks() {
        let root = Path::new("/c/aur");
        assert_eq!(
            base_dir(root, "yay-bin").unwrap(),
            Path::new("/c/aur/yay-bin")
        );
        for bad in ["../etc", "a/b", "-x", ""] {
            assert!(base_dir(root, bad).is_err(), "{bad:?}");
        }
    }
}
