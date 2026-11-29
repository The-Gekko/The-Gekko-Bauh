//! CLI mínima: `search`, `installed` y `updates` contra el sistema real o, con `--mock`, contra el
//! backend simulado.

use gekko_core::{Backend, Event, PackageId, Query};
use std::process::ExitCode;
use std::sync::Arc;

const USAGE: &str = "uso: gekko-bauh-cli [--mock] <search TEXTO | installed | updates>";

#[tokio::main]
async fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (backend, rest) = match args.strip_prefix(&["--mock".to_string()]) {
        Some(rest) => (Backend::mock(), rest),
        None => match gem_arch::ArchGem::new() {
            Ok(arch) => (Backend::new(vec![Arc::new(arch)]), args.as_slice()),
            Err(err) => {
                eprintln!("error: {err}");
                return ExitCode::FAILURE;
            }
        },
    };
    let mut events = backend.subscribe();
    tokio::spawn(async move {
        while let Ok(event) = events.recv().await {
            if let Event::Message { title, body, .. } = event {
                eprintln!("[{title}] {body}");
            }
        }
    });

    let outcome = match rest {
        [cmd, text @ ..] if cmd == "search" => {
            backend.search(Query::new(text.join(" "))).await.map(|r| {
                r.installed
                    .iter()
                    .chain(&r.available)
                    .for_each(|p| print_pkg(p.is_installed(), &p.id, p.latest_version.as_deref()));
            })
        }
        [cmd] if cmd == "installed" => backend.installed().await.map(|pkgs| {
            pkgs.iter()
                .for_each(|p| print_pkg(true, &p.id, p.installed_version.as_deref()));
        }),
        [cmd] if cmd == "updates" => backend.updates().await.map(|ups| {
            ups.iter().for_each(|u| {
                out(format_args!(
                    "{}  {} → {}",
                    u.id, u.from_version, u.to_version
                ))
            });
        }),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };

    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn print_pkg(installed: bool, id: &PackageId, version: Option<&str>) {
    let mark = if installed { "[i]" } else { "   " };
    out(format_args!("{mark} {id}  {}", version.unwrap_or("-")));
}

/// Escribe una línea en stdout. Si la salida se cerró (p. ej. `| head`), termina sin error en
/// vez de entrar en pánico como `println!`.
fn out(line: std::fmt::Arguments<'_>) {
    use std::io::Write;
    if writeln!(std::io::stdout().lock(), "{line}").is_err() {
        std::process::exit(0);
    }
}
