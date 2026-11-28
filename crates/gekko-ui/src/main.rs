//! Punto de entrada del binario `gekko-bauh` (Fase 1 contra `Backend::mock()`).

mod app;
mod confirm;
mod state;
mod theme;

use app::GekkoApp;
use gekko_core::{Backend, Event, GemId, MessageLevel, PackageId};
use relm4::RelmApp;
use state::{UiState, build_confirm_response};
use std::cell::RefCell;
use std::process::ExitCode;
use std::rc::Rc;
use std::time::Duration;
use theme::{ThemeMode, build_css, resolve_palette};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("no se pudo iniciar el runtime tokio");
    let _guard = rt.enter();

    if args.iter().any(|a| a == "--self-test") {
        return run_self_test(&rt);
    }

    let backend = Backend::mock();
    let app = RelmApp::new("org.gekko.bauh").with_args(Vec::new());
    app.run::<GekkoApp>(backend);
    ExitCode::SUCCESS
}

/// Comprueba carga de CSS en GTK4 real (0 errores de sintaxis) y los 4 casos del mock.
fn run_self_test(rt: &tokio::runtime::Runtime) -> ExitCode {
    if let Err(err) = gtk4::init() {
        eprintln!("No se pudo inicializar GTK4: {err}");
        return ExitCode::FAILURE;
    }

    // 1. Verificar sintaxis CSS en GTK4 para los 3 modos (Matugen, Aurora, Claro).
    let css_errors: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let provider = gtk4::CssProvider::new();
    {
        let errs = Rc::clone(&css_errors);
        provider.connect_parsing_error(move |_, section, err| {
            errs.borrow_mut()
                .push(format!("{}: {err}", section.to_str()));
        });
    }
    for mode in ThemeMode::ALL {
        let palette = resolve_palette(mode);
        let css = build_css(&palette);
        provider.load_from_string(&css);
        println!(
            "[CSS OK] {:?} -> fuente: {}, acento: {}",
            mode, palette.source_label, palette.accent
        );
    }
    if !css_errors.borrow().is_empty() {
        eprintln!("Errores de CSS en GTK4: {:?}", css_errors.borrow());
        return ExitCode::FAILURE;
    }

    // 2. Verificar los 4 casos de negocio del mock a través de `UiState` + `Backend::mock`.
    let result = rt.block_on(async {
        let backend = Backend::mock_with_delay(Duration::ZERO);

        // Caso 1: instalar yay-bin (dependencias con git bloqueado y go opcional)
        run_case_with_auto_confirm(&backend, "yay-bin", async {
            backend
                .install(PackageId::new(GemId::Arch, "aur", "yay-bin"))
                .await
        })
        .await?;

        // Caso 2: instalar paquete-roto (falla a mitad de camino con aviso de error)
        let mut rx = backend.subscribe();
        let state_task = tokio::spawn(async move {
            let mut st = UiState::new(ThemeMode::Matugen, "self-test".into());
            while let Ok(ev) = rx.recv().await {
                st.apply_event(&ev);
                if matches!(ev, Event::TaskFinished { .. }) {
                    break;
                }
            }
            st
        });
        let broken_err = backend
            .install(PackageId::new(GemId::Arch, "aur", "paquete-roto"))
            .await
            .expect_err("paquete-roto debe fallar");
        let st = state_task.await.expect("observer");
        assert!(
            st.notices
                .iter()
                .any(|n| n.level == MessageLevel::Error && n.body.contains("/usr/bin/roto")),
            "debe registrarse el aviso de error de paquete-roto"
        );
        println!("[MOCK OK] paquete-roto -> error capturado: {broken_err}");

        // Caso 3: desinstalar neovim (confirmación simple)
        run_case_with_auto_confirm(&backend, "desinstalar neovim", async {
            backend
                .uninstall(PackageId::new(GemId::Arch, "extra", "neovim"))
                .await
        })
        .await?;

        // Caso 4: actualizar (lista de paquetes + python-legacy a eliminar)
        let updates = backend.updates().await?;
        let ids: Vec<PackageId> = updates.into_iter().map(|u| u.id).collect();
        run_case_with_auto_confirm(&backend, "actualizar", async { backend.upgrade(ids).await })
            .await?;

        Ok::<(), gekko_core::Error>(())
    });

    match result {
        Ok(()) => {
            println!("Self-test completado: GTK4 CSS limpio y los 4 casos del mock verificados.");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("Self-test falló: {err}");
            ExitCode::FAILURE
        }
    }
}

async fn run_case_with_auto_confirm<F>(
    backend: &Backend,
    label: &str,
    fut: F,
) -> gekko_core::Result<()>
where
    F: std::future::Future<Output = gekko_core::Result<()>>,
{
    let mut rx = backend.subscribe();
    let responder = backend.clone();
    let listener = tokio::spawn(async move {
        let mut st = UiState::new(ThemeMode::Matugen, "self-test".into());
        let mut confirms = 0usize;
        while let Ok(ev) = rx.recv().await {
            st.apply_event(&ev);
            if let Event::Confirm(req) = &ev {
                confirms += 1;
                let selected: Vec<String> = req
                    .options
                    .iter()
                    .filter(|o| o.selected)
                    .map(|o| o.id.clone())
                    .collect();
                let resp = build_confirm_response(req, true, &selected);
                responder.respond(resp);
            }
            if matches!(ev, Event::TaskFinished { .. }) {
                break;
            }
        }
        (st, confirms)
    });

    fut.await?;
    let (st, confirms) = listener.await.expect("listener");
    println!(
        "[MOCK OK] {label} -> confirmaciones: {confirms}, logs: {}",
        st.logs.len()
    );
    Ok(())
}
