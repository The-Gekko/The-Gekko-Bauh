//! Lo que se hace con el ejecutable `flatpak`: buscar en AppStream (libflatpak no busca) y las
//! transacciones. Corre como el usuario. Para la instalación de sistema, flatpak pide permiso él
//! mismo con su helper y polkit (`org.freedesktop.Flatpak.*`), así que no hace falta el helper de
//! gekko-bauh.
//!
//! Se respeta el idioma del usuario (sin `LANG=C`): así flatpak calcula bien qué traducciones
//! hacen falta. Solo se parsea la salida de `--columns`, separada por tabuladores.

use crate::refs::{Scope, valid_install_ref, valid_ref, valid_token};
use gekko_core::{Error, Result, TaskContext};
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::process::Command;
use tokio::sync::mpsc;

const FLATPAK: &str = "/usr/bin/flatpak";
const SEARCH_COLUMNS: &str = "application,name,description,version,branch,remotes";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHit {
    pub id: String,
    pub name: String,
    pub summary: String,
    pub version: String,
    pub branch: String,
    pub remotes: Vec<String>,
}

/// Una línea de `flatpak search --columns=…`. Las que no tienen el formato se descartan
/// (p. ej. «No matches found»).
pub fn parse_search_line(line: &str) -> Option<SearchHit> {
    let cols: Vec<&str> = line.split('\t').collect();
    let [id, name, summary, version, branch, remotes] = cols.as_slice() else {
        return None;
    };
    if !valid_token(id) || !valid_token(branch) {
        return None;
    }
    Some(SearchHit {
        id: id.to_string(),
        name: name.to_string(),
        summary: summary.to_string(),
        version: version.to_string(),
        branch: branch.to_string(),
        remotes: remotes
            .split(',')
            .map(str::trim)
            .filter(|r| valid_token(r))
            .map(str::to_string)
            .collect(),
    })
}

pub async fn search(text: &str) -> Result<Vec<SearchHit>> {
    let out = Command::new(FLATPAK)
        .args(["search", &format!("--columns={SEARCH_COLUMNS}"), "--"])
        .arg(text)
        .stdin(Stdio::null())
        .output()
        .await
        .map_err(|err| Error::Command {
            command: "flatpak search".into(),
            message: err.to_string(),
        })?;
    if !out.status.success() {
        return Err(Error::Command {
            command: "flatpak search".into(),
            message: String::from_utf8_lossy(&out.stderr).into_owned(),
        });
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(parse_search_line)
        .collect())
}

/// Porcentaje de una línea de progreso de flatpak («Installing… 45%»), si lo trae.
pub fn percent_in(line: &str) -> Option<u8> {
    let pos = line.rfind('%')?;
    let digits: String = line[..pos]
        .chars()
        .rev()
        .take_while(char::is_ascii_digit)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    digits.parse::<u8>().ok().filter(|p| *p <= 100)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Op<'a> {
    Install { remote: &'a str, full_ref: &'a str },
    Uninstall { full_ref: &'a str },
    Update { refs: &'a [String] },
}

/// Argumentos de `flatpak` para `op`. Todo lo que viene de fuera se valida y va después de `--`.
pub fn args(op: &Op<'_>, scope: Scope) -> Result<Vec<String>> {
    let invalid = |what: &str| {
        Error::Other(gekko_i18n::t!(
            "flatpak-invalid-value",
            value = format!("{what:?}")
        ))
    };
    let mut args: Vec<String> = match op {
        Op::Install { .. } => vec!["install".into()],
        Op::Uninstall { .. } => vec!["uninstall".into()],
        Op::Update { .. } => vec!["update".into()],
    };
    args.extend([scope.flag(), "--noninteractive", "-y"].map(String::from));
    args.push("--".into());
    match op {
        Op::Install { remote, full_ref } => {
            if !valid_token(remote) {
                return Err(invalid(remote));
            }
            if !valid_install_ref(full_ref) {
                return Err(invalid(full_ref));
            }
            args.push(remote.to_string());
            args.push(full_ref.to_string());
        }
        Op::Uninstall { full_ref } => {
            if !valid_ref(full_ref) {
                return Err(invalid(full_ref));
            }
            args.push(full_ref.to_string());
        }
        Op::Update { refs } => {
            if refs.is_empty() {
                return Err(Error::Other(gekko_i18n::t!("nothing-to-update")));
            }
            if let Some(bad) = refs.iter().find(|r| !valid_ref(r)) {
                return Err(invalid(bad));
            }
            args.extend(refs.iter().cloned());
        }
    }
    Ok(args)
}

async fn forward<R: AsyncRead + Unpin>(reader: R, tx: mpsc::UnboundedSender<String>) {
    let mut lines = BufReader::new(reader).lines();
    while let Ok(Some(line)) = lines.next_line().await {
        if tx.send(line).is_err() {
            break;
        }
    }
}

/// Ejecuta una transacción y manda su salida al log. Cancelar mata `flatpak`: sus despliegues
/// son atómicos (OSTree), así que no deja una app a medias.
pub async fn run(op: Op<'_>, scope: Scope, ctx: &TaskContext) -> Result<()> {
    let args = args(&op, scope)?;
    ctx.check_cancelled()?;
    let mut child = Command::new(FLATPAK)
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|err| Error::Command {
            command: "flatpak".into(),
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
                    if let Some(percent) = percent_in(&line) {
                        ctx.progress(Some(percent));
                    }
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
    ctx.progress(None);
    let status = child.wait().await.map_err(|err| Error::Command {
        command: "flatpak".into(),
        message: err.to_string(),
    })?;
    if status.success() {
        Ok(())
    } else {
        Err(Error::Command {
            command: format!("flatpak {}", args[0]),
            message: format!(
                "{}:\n{}",
                gekko_i18n::t!("command-exit-status", status = status.to_string()),
                tail.join("\n")
            ),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_real_search_output() {
        let line = "org.mozilla.firefox\tFirefox\tFast, Private & Safe Web Browser\t161.0\tstable\tflathub";
        let hit = parse_search_line(line).unwrap();
        assert_eq!(hit.id, "org.mozilla.firefox");
        assert_eq!(hit.name, "Firefox");
        assert_eq!(hit.version, "161.0");
        assert_eq!(hit.remotes, ["flathub"]);
        let two = parse_search_line("a.b.C\tC\tx\t1\tstable\tflathub,flathub-beta").unwrap();
        assert_eq!(two.remotes, ["flathub", "flathub-beta"]);
    }

    #[test]
    fn ignores_non_result_lines_and_unsafe_values() {
        assert_eq!(parse_search_line("No matches found"), None);
        assert_eq!(parse_search_line(""), None);
        assert_eq!(parse_search_line("--evil\tX\ty\t1\tstable\tflathub"), None);
        let hit = parse_search_line("a.b.C\tC\tx\t1\tstable\tflathub,--evil").unwrap();
        assert_eq!(hit.remotes, ["flathub"]);
    }

    #[test]
    fn percent_from_progress_lines() {
        assert_eq!(
            percent_in("Installing 1/2… ████████▍ 45%  1.2 MB/s"),
            Some(45)
        );
        assert_eq!(percent_in("Updating… 100%"), Some(100));
        assert_eq!(percent_in("Installation complete."), None);
        assert_eq!(percent_in("raro 250%"), None);
    }

    #[test]
    fn install_accepts_partial_refs_from_search() {
        let args = args(
            &Op::Install {
                remote: "flathub",
                full_ref: "a.b.C//24.08",
            },
            Scope::System,
        )
        .unwrap();
        assert_eq!(args.last().unwrap(), "a.b.C//24.08");
    }

    #[test]
    fn transaction_args_are_closed_and_validated() {
        let firefox = "app/org.mozilla.firefox/x86_64/stable";
        assert_eq!(
            args(
                &Op::Install {
                    remote: "flathub",
                    full_ref: firefox
                },
                Scope::System
            )
            .unwrap(),
            [
                "install",
                "--system",
                "--noninteractive",
                "-y",
                "--",
                "flathub",
                firefox
            ]
        );
        assert_eq!(
            args(&Op::Uninstall { full_ref: firefox }, Scope::User).unwrap()[..2],
            ["uninstall", "--user"]
        );
        assert!(
            args(
                &Op::Install {
                    remote: "--x",
                    full_ref: firefox
                },
                Scope::System
            )
            .is_err()
        );
        assert!(
            args(
                &Op::Uninstall {
                    full_ref: "--delete-data"
                },
                Scope::System
            )
            .is_err()
        );
        assert!(args(&Op::Update { refs: &[] }, Scope::System).is_err());
    }
}
