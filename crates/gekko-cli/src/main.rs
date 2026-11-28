//! CLI mínima. Por ahora solo funciona con el backend simulado (`--mock`).

use gekko_core::{Backend, Event, PackageId, Query};
use std::process::ExitCode;

const USAGE: &str = "uso: gekko-bauh-cli --mock <search TEXTO | installed | updates>";

#[tokio::main]
async fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(rest) = args.strip_prefix(&["--mock".to_string()]) else {
        eprintln!("{USAGE}\n(el backend real llega en la fase 1)");
        return ExitCode::from(2);
    };

    let backend = Backend::mock();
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
            ups.iter()
                .for_each(|u| println!("{}  {} → {}", u.id, u.from_version, u.to_version));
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
    println!("{mark} {id}  {}", version.unwrap_or("-"));
}
