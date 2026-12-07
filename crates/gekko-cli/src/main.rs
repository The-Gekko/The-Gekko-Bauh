//! CLI mínima: `search`, `installed` y `updates` contra el sistema real o, con `--mock`, contra el
//! backend simulado.

use gekko_core::{Backend, Event, PackageId, Query};
use std::process::ExitCode;

#[tokio::main]
async fn main() -> ExitCode {
    gekko_i18n::init(gekko_core::Config::load_or_default().locale.as_deref());
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (backend, rest) = match args.strip_prefix(&["--mock".to_string()]) {
        Some(rest) => (Backend::mock(), rest),
        None => match gekko_gems::available().await {
            Ok(gems) => (Backend::new(gems), args.as_slice()),
            Err(err) => {
                eprintln!("error: {err}");
                return ExitCode::FAILURE;
            }
        },
    };
    let mut events = backend.subscribe();
    let responder = backend.clone();
    tokio::spawn(async move {
        while let Ok(event) = events.recv().await {
            match event {
                Event::Message { title, body, .. } => eprintln!("[{title}] {body}"),
                Event::Status { text, .. } => eprintln!(":: {text}"),
                Event::Log { line, .. } => eprintln!("   {line}"),
                Event::Confirm(req) => {
                    let response = ask(&req).await;
                    responder.respond(response);
                }
                _ => {}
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
        [cmd, name] if cmd == "install" => match find(&backend, name).await {
            Some(id) => backend.install(id).await,
            None => not_found(name),
        },
        [cmd, name] if cmd == "remove" => match find(&backend, name).await {
            Some(id) => backend.uninstall(id).await,
            None => not_found(name),
        },
        [cmd, names @ ..] if cmd == "upgrade" => match backend.updates().await {
            Ok(updates) => {
                let ids: Vec<PackageId> = updates
                    .into_iter()
                    .map(|u| u.id)
                    .filter(|id| names.is_empty() || names.contains(&id.name))
                    .collect();
                if ids.is_empty() {
                    eprintln!("{}", gekko_i18n::t!("cli-nothing-to-apply"));
                    Ok(())
                } else {
                    backend.upgrade(ids).await
                }
            }
            Err(err) => Err(err),
        },
        [cmd, name] if cmd == "history" => match find(&backend, name).await {
            Some(id) => backend.history(&id).await.map(|entries| {
                for entry in entries {
                    let mark = if entry.is_current { "*" } else { " " };
                    out(format_args!(
                        "{mark} {}  {}",
                        entry.version,
                        entry.date.as_deref().unwrap_or("-")
                    ));
                }
            }),
            None => not_found(name),
        },
        [cmd, gem, file] if cmd == "install-file" => {
            match gekko_core::GemId::ALL
                .into_iter()
                .find(|g| g.as_str() == gem)
            {
                Some(gem) => backend.install_file(gem, file.into()).await,
                None => not_found(gem),
            }
        }
        [cmd, name, rest @ ..] if cmd == "set-update-url" && rest.len() <= 1 => {
            match find(&backend, name).await {
                Some(id) => {
                    let url = rest.first().cloned();
                    let result = backend.set_update_url(&id, url.clone()).await;
                    if result.is_ok() {
                        let line = match &url {
                            Some(url) => gekko_i18n::t!(
                                "cli-update-url-set",
                                name = name.as_str(),
                                url = url.as_str()
                            ),
                            None => gekko_i18n::t!("cli-update-url-cleared", name = name.as_str()),
                        };
                        out(format_args!("{line}"));
                    }
                    result
                }
                None => not_found(name),
            }
        }
        [cmd, name, file] if cmd == "upgrade-file" => match find(&backend, name).await {
            Some(id) => backend.upgrade_from_file(id, file.into()).await,
            None => not_found(name),
        },
        [cmd, name, version] if cmd == "downgrade" => match find(&backend, name).await {
            Some(id) => backend.downgrade(id, version.clone()).await,
            None => not_found(name),
        },
        [cmd] if cmd == "updates" => backend.updates().await.map(|ups| {
            ups.iter().for_each(|u| {
                out(format_args!(
                    "{}  {} → {}",
                    u.id, u.from_version, u.to_version
                ))
            });
        }),
        _ => {
            eprintln!("{}", gekko_i18n::t!("cli-usage"));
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

/// Busca un paquete por nombre exacto: primero lo instalado, luego los repos y el AUR.
/// Con `origen/nombre` (`aur/pfetch`, `extra/firefox`) se elige de dónde, como en pacman.
///
/// Los refs de Flatpak (`app/<id>/<arch>/<rama>`, `<id>//<rama>`) llevan `/`: primero se prueba el
/// texto completo como nombre, y solo si no aparece se lee como `origen/nombre`.
async fn find(backend: &Backend, target: &str) -> Option<PackageId> {
    // Primero con el nombre corto (`aur/pfetch` → `pfetch`); si nada coincide, con el texto tal cual,
    // que es lo que entiende GitHub (`dueño/repo`).
    let short = search_term(target);
    let mut terms = vec![short];
    if short != target {
        terms.push(target);
    }
    for term in terms {
        let Ok(result) = backend.search(Query::new(term)).await else {
            continue;
        };
        let ids: Vec<PackageId> = result
            .installed
            .into_iter()
            .chain(result.available)
            .map(|p| p.id)
            .collect();
        if let Some(id) = ids.iter().find(|id| id.name == target) {
            return Some(id.clone());
        }
        if let Some((origin, name)) = target.split_once('/')
            && let Some(id) = ids.iter().find(|id| id.name == name && id.origin == origin)
        {
            return Some(id.clone());
        }
    }
    None
}

fn not_found(name: &str) -> gekko_core::Result<()> {
    eprintln!("{}", gekko_i18n::t!("cli-package-not-found", name = name));
    Err(gekko_core::Error::Cancelled)
}

/// Muestra una pregunta en la terminal y acepta con «s» o «y». Las opciones se aceptan tal como
/// vienen marcadas: la CLI no permite desmarcarlas.
async fn ask(req: &gekko_core::ConfirmRequest) -> gekko_core::ConfirmResponse {
    eprintln!("\n{}\n{}", req.title, req.body);
    for option in &req.options {
        let mark = if option.selected { "x" } else { " " };
        eprintln!(
            "  [{mark}] {}  {}",
            option.label,
            option.detail.as_deref().unwrap_or_default()
        );
    }
    eprint!("{} ", gekko_i18n::t!("cli-continue"));
    let line = tokio::task::spawn_blocking(|| {
        let mut line = String::new();
        std::io::stdin().read_line(&mut line).map(|_| line)
    })
    .await
    .ok()
    .and_then(Result::ok)
    .unwrap_or_default();
    let accepted = matches!(
        line.trim().to_lowercase().as_str(),
        "s" | "si" | "sí" | "sì" | "sim" | "y" | "yes" | "j" | "ja" | "o" | "oui"
    );
    gekko_core::ConfirmResponse {
        id: req.id,
        accepted,
        selected: req
            .options
            .iter()
            .filter(|o| o.selected)
            .map(|o| o.id.clone())
            .collect(),
    }
}

/// Las gems que funcionan en este sistema. Si ninguna puede trabajar, devuelve el primer error.
/// Lo que se le pide al buscador para encontrar `target`:
/// `pfetch` y `aur/pfetch` → `pfetch`; `org.x.App//stable` y `app/org.x.App/x86_64/stable` → `org.x.App`.
fn search_term(target: &str) -> &str {
    if let Some((id, _branch)) = target.split_once("//") {
        return id;
    }
    let parts: Vec<&str> = target.split('/').collect();
    match parts.as_slice() {
        [_kind, id, _arch, _branch] => id,
        [.., name] => name,
        [] => target,
    }
}

#[cfg(test)]
mod tests {
    use super::search_term;

    #[test]
    fn search_term_for_each_target_form() {
        assert_eq!(search_term("pfetch"), "pfetch");
        assert_eq!(search_term("aur/pfetch"), "pfetch");
        assert_eq!(
            search_term("com.github.tchx84.Flatseal//stable"),
            "com.github.tchx84.Flatseal"
        );
        assert_eq!(
            search_term("app/org.mozilla.firefox/x86_64/stable"),
            "org.mozilla.firefox"
        );
    }
}
