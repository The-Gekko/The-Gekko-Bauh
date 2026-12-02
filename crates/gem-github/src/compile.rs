//! Ejecutar la compilación y la desinstalación (ver `build.rs` para qué y por qué).
//!
//! Todo corre como el usuario, con su entorno (para que `cargo` y `pipx` encuentren lo suyo). Lo
//! único que pide root (las dependencias de un PKGBUILD, `pacman -U`, `pacman -R`) va por el helper.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use gekko_core::{Error, Result, TaskContext};
use gekko_helper::client::{self as helper, Call};
use gekko_i18n::t;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

use crate::build::{self, Method};

/// Compilar un proyecto grande puede tardar mucho; colgado para siempre, no.
const BUILD_TIMEOUT: Duration = Duration::from_secs(60 * 60);
/// La salida se guarda para sacar de ella los nombres instalados; con esto alcanza de sobra.
const MAX_OUTPUT: usize = 1 << 20;

/// Corre `program` en `dir`, pasa cada línea al log y devuelve toda la salida. Error si termina mal.
async fn run(
    program: &Path,
    args: &[&str],
    dir: &Path,
    envs: &[(&str, PathBuf)],
    ctx: &TaskContext,
) -> Result<String> {
    let what = format!(
        "{} {}",
        program.file_name().unwrap_or_default().to_string_lossy(),
        args.join(" ")
    );
    let mut child = Command::new(program)
        .args(args)
        .envs(envs.iter().map(|(k, v)| (*k, v.as_os_str())))
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|err| Error::Command {
            command: what.clone(),
            message: err.to_string(),
        })?;
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<String>();
    for stream in [
        child
            .stdout
            .take()
            .map(|s| Box::new(s) as Box<dyn tokio::io::AsyncRead + Send + Unpin>),
        child
            .stderr
            .take()
            .map(|s| Box::new(s) as Box<dyn tokio::io::AsyncRead + Send + Unpin>),
    ]
    .into_iter()
    .flatten()
    {
        let tx = tx.clone();
        tokio::spawn(async move {
            let mut lines = BufReader::new(stream).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
    }
    drop(tx);

    let mut output = String::new();
    let collect = async {
        while let Some(line) = rx.recv().await {
            ctx.log(line.clone());
            if output.len() < MAX_OUTPUT {
                output.push_str(&line);
                output.push('\n');
            }
        }
        child.wait().await
    };
    let status = tokio::select! {
        status = tokio::time::timeout(BUILD_TIMEOUT, collect) => status
            .map_err(|_| Error::Command { command: what.clone(), message: t!("github-build-timeout") })?
            .map_err(|err| Error::Command { command: what.clone(), message: err.to_string() })?,
        _ = ctx.cancelled() => return Err(Error::Cancelled),
    };
    if status.success() {
        Ok(output)
    } else {
        Err(Error::Command {
            command: what,
            message: t!("command-exit-status", status = status.to_string()),
        })
    }
}

/// Salida de un comando corto, aunque termine con error (`pacman -T` sale con 127 si falta algo).
async fn quiet_output(
    program: &str,
    args: &[&str],
    dir: &Path,
    envs: &[(&str, PathBuf)],
) -> Result<String> {
    let out = Command::new(program)
        .args(args)
        .envs(envs.iter().map(|(k, v)| (*k, v.as_os_str())))
        .current_dir(dir)
        .stdin(Stdio::null())
        .output()
        .await
        .map_err(|err| Error::Command {
            command: program.into(),
            message: err.to_string(),
        })?;
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn tool(method: Method) -> Result<std::path::PathBuf> {
    build::find_tool(method.tool())
        .ok_or_else(|| Error::Unsupported(t!("error-not-installed", tool = method.tool())))
}

/// Compila e instala; devuelve lo que quedó instalado (para poder desinstalarlo).
pub async fn build_and_install(
    method: Method,
    dir: &Path,
    repo_key: &str,
    ctx: &TaskContext,
) -> Result<Vec<String>> {
    let repo = repo_key.rsplit('/').next().unwrap_or(repo_key);
    let tool = tool(method)?;
    ctx.status(t!("github-building", repo = repo, method = method.as_str()));
    let names = match method {
        Method::Pkgbuild => {
            // Paquetes, fuentes y `src/` fuera del clon (como paru): así el clon queda limpio y
            // «quitar» no lo ve con cambios.
            let work = build::work_dir(repo_key);
            std::fs::create_dir_all(&work)
                .map_err(|err| Error::Other(format!("{}: {err}", work.display())))?;
            let envs = [
                ("PKGDEST", work.clone()),
                ("SRCDEST", work.clone()),
                ("BUILDDIR", work.clone()),
            ];
            let srcinfo = run(&tool, &["--printsrcinfo"], dir, &envs, ctx).await?;
            let info = build::parse_srcinfo(&srcinfo, std::env::consts::ARCH);
            if !info.deps.is_empty() {
                let deps: Vec<&str> = info.deps.iter().map(String::as_str).collect();
                let mut args = vec!["-T"];
                args.extend(deps);
                let missing: Vec<String> = quiet_output("pacman", &args, dir, &[])
                    .await?
                    .lines()
                    .map(str::trim)
                    .filter(|l| !l.is_empty())
                    .map(str::to_owned)
                    .collect();
                if !missing.is_empty() {
                    ctx.status(t!("github-installing-deps", repo = repo));
                    helper::run(
                        Call::Install {
                            names: &missing,
                            as_deps: true,
                            allow_removals: false,
                        },
                        ctx,
                    )
                    .await?;
                }
            }
            ctx.status(t!("github-building", repo = repo, method = method.as_str()));
            run(
                &tool,
                &["-f", "-c", "--noconfirm", "--nocheck", "--noprogressbar"],
                dir,
                &envs,
                ctx,
            )
            .await?;
            let list = quiet_output("makepkg", &["--packagelist"], dir, &envs).await?;
            let files: Vec<String> = list
                .lines()
                .map(str::trim)
                .filter(|f| Path::new(f).is_file())
                .map(str::to_owned)
                .collect();
            if files.is_empty() {
                return Err(Error::Other(t!(
                    "github-no-package-built",
                    path = dir.display().to_string()
                )));
            }
            ctx.status(t!("github-installing-build", repo = repo));
            helper::run(
                Call::InstallFiles {
                    paths: &files,
                    as_deps: false,
                },
                ctx,
            )
            .await?;
            info.pkgnames
        }
        Method::Pipx => {
            let out = run(&tool, &["install", "--force", "."], dir, &[], ctx).await?;
            build::pipx_installed(&out)
        }
        Method::Cargo => {
            let out = run(
                &tool,
                &["install", "--path", ".", "--locked", "--force"],
                dir,
                &[],
                ctx,
            )
            .await?;
            let names = build::cargo_installed(&out);
            if names.is_empty() {
                std::fs::read_to_string(dir.join("Cargo.toml"))
                    .ok()
                    .and_then(|toml| build::cargo_package_name(&toml))
                    .into_iter()
                    .collect()
            } else {
                names
            }
        }
    };
    let mut names: Vec<String> = names
        .into_iter()
        .filter(|n| build::valid_artifact(n))
        .collect();
    if names.is_empty() && build::valid_artifact(repo) {
        names.push(repo.to_owned());
    }
    Ok(names)
}

/// Deshace lo que instaló `build_and_install`.
pub async fn uninstall_artifacts(
    method: Method,
    artifacts: &[String],
    ctx: &TaskContext,
) -> Result<()> {
    let names: Vec<String> = artifacts
        .iter()
        .filter(|n| build::valid_artifact(n))
        .cloned()
        .collect();
    if names.is_empty() {
        return Ok(());
    }
    ctx.status(t!(
        "github-uninstalling-artifacts",
        artifacts = names.join(", ")
    ));
    match method {
        Method::Pkgbuild => helper::run(Call::Remove { names: &names }, ctx).await,
        Method::Pipx | Method::Cargo => {
            let tool = tool(method)?;
            let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
            let dir = home.as_deref().unwrap_or(Path::new("/"));
            for name in &names {
                run(&tool, &["uninstall", name.as_str()], dir, &[], ctx).await?;
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    /// Compila e instala de verdad dos proyectos mínimos escritos aquí mismo (nada de terceros) y
    /// luego los desinstala. Instala en `$HOME/.cargo/bin` y con pipx en `$HOME/.local`, así que solo
    /// corre con un `HOME` de prueba y `GEKKO_BUILD_TEST=1`:
    /// `GEKKO_BUILD_TEST=1 HOME=<prueba> RUSTUP_HOME=~/.rustup cargo test -p gem-github builds_ -- --ignored`
    #[tokio::test]
    #[ignore = "compila e instala de verdad con cargo y pipx"]
    async fn builds_and_uninstalls_own_projects() {
        assert_eq!(
            std::env::var("GEKKO_BUILD_TEST").as_deref(),
            Ok("1"),
            "solo con GEKKO_BUILD_TEST=1 y un HOME de prueba"
        );
        let home = PathBuf::from(std::env::var("HOME").unwrap());
        let ctx = TaskContext::detached();

        let rs = home.join("hola-rs");
        write(
            &rs.join("Cargo.toml"),
            "[package]\nname = \"gekko-hola\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        );
        write(
            &rs.join("src/main.rs"),
            "fn main() { println!(\"hola\"); }\n",
        );
        write(
            &rs.join("Cargo.lock"),
            "version = 4\n\n[[package]]\nname = \"gekko-hola\"\nversion = \"0.1.0\"\n",
        );
        assert_eq!(build::detect(&rs), Some(Method::Cargo));
        let names = build_and_install(Method::Cargo, &rs, "yo/hola-rs", &ctx)
            .await
            .unwrap();
        assert_eq!(names, ["gekko-hola"]);
        let bin = home.join(".cargo/bin/gekko-hola");
        assert!(bin.is_file(), "cargo instaló {}", bin.display());
        uninstall_artifacts(Method::Cargo, &names, &ctx)
            .await
            .unwrap();
        assert!(!bin.exists(), "cargo uninstall lo quitó");

        let py = home.join("hola-py");
        write(
            &py.join("pyproject.toml"),
            "[build-system]\nrequires = [\"setuptools>=61\"]\nbuild-backend = \"setuptools.build_meta\"\n\n[project]\nname = \"gekko-hola-py\"\nversion = \"0.1.0\"\n\n[project.scripts]\ngekko-hola-py = \"hola:main\"\n\n[tool.setuptools]\npy-modules = [\"hola\"]\n",
        );
        write(&py.join("hola.py"), "def main():\n    print(\"hola\")\n");
        assert_eq!(build::detect(&py), Some(Method::Pipx));
        let names = build_and_install(Method::Pipx, &py, "yo/hola-py", &ctx)
            .await
            .unwrap();
        assert_eq!(names, ["gekko-hola-py"]);
        let script = home.join(".local/bin/gekko-hola-py");
        assert!(script.exists(), "pipx instaló {}", script.display());
        uninstall_artifacts(Method::Pipx, &names, &ctx)
            .await
            .unwrap();
        assert!(!script.exists(), "pipx uninstall lo quitó");
    }
}
