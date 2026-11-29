//! Punto de entrada del binario `gekko-bauh` (usa `gem-arch` real por defecto, o `--mock`).

mod app;
mod confirm;
mod state;
mod theme;

use app::{AppInit, GekkoApp, PAGE_SIZE, build_package_row};
use gekko_core::{Backend, Event, GemId, MessageLevel, PackageId, Query};
use relm4::RelmApp;
use state::{UiState, build_confirm_response};
use std::cell::RefCell;
use std::process::ExitCode;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};
use theme::{ThemeMode, build_css, resolve_palette};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let is_mock = args.iter().any(|a| a == "--mock");
    let is_self_test = args.iter().any(|a| a == "--self-test");

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("no se pudo iniciar el runtime tokio");
    let _guard = rt.enter();

    if is_self_test {
        return run_self_test(&rt, is_mock);
    }

    let backend = if is_mock {
        Backend::mock()
    } else {
        match gem_arch::ArchGem::new() {
            Ok(arch) => Backend::new(vec![Arc::new(arch)]),
            Err(err) => {
                eprintln!("error al iniciar gem-arch: {err}");
                return ExitCode::FAILURE;
            }
        }
    };

    let app = RelmApp::new("org.gekko.bauh").with_args(Vec::new());
    app.run::<GekkoApp>(AppInit { backend, is_mock });
    ExitCode::SUCCESS
}

/// Comprueba carga de CSS en GTK4 real, los 4 casos del mock y (salvo `--mock`) el backend real `gem-arch`.
fn run_self_test(rt: &tokio::runtime::Runtime, mock_only: bool) -> ExitCode {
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

    // 2. Verificar los 4 casos de negocio del mock.
    let mock_result = rt.block_on(verify_mock_flows());
    if let Err(err) = mock_result {
        eprintln!("Self-test mock falló: {err}");
        return ExitCode::FAILURE;
    }

    if mock_only {
        println!("Self-test (--mock) completado.");
        return ExitCode::SUCCESS;
    }

    // 3. Verificar backend real `gem-arch` (paquetes reales, paginación GTK4, búsqueda repos+AUR y error al instalar).
    match verify_real_arch(rt) {
        Ok(()) => {
            println!("Self-test completo: CSS GTK4, mock y backend real gem-arch verificados.");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("Self-test real (gem-arch) falló: {err}");
            ExitCode::FAILURE
        }
    }
}

async fn verify_mock_flows() -> gekko_core::Result<()> {
    let backend = Backend::mock_with_delay(Duration::ZERO);

    run_case_with_auto_confirm(&backend, "yay-bin", async {
        backend
            .install(PackageId::new(GemId::Arch, "aur", "yay-bin"))
            .await
    })
    .await?;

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

    run_case_with_auto_confirm(&backend, "desinstalar neovim", async {
        backend
            .uninstall(PackageId::new(GemId::Arch, "extra", "neovim"))
            .await
    })
    .await?;

    let updates = backend.updates().await?;
    let ids: Vec<PackageId> = updates.into_iter().map(|u| u.id).collect();
    run_case_with_auto_confirm(&backend, "actualizar", async { backend.upgrade(ids).await })
        .await?;

    Ok(())
}

fn verify_real_arch(rt: &tokio::runtime::Runtime) -> gekko_core::Result<()> {
    let arch = gem_arch::ArchGem::new()?;
    let backend = Backend::new(vec![Arc::new(arch)]);

    // 3a. Cargar paquetes instalados reales (~970) y medir creación del primer lote GTK4.
    let t0 = Instant::now();
    let installed = rt.block_on(backend.installed())?;
    let load_ms = t0.elapsed().as_millis();
    assert!(
        !installed.is_empty(),
        "ArchGem::installed debe devolver los paquetes instalados"
    );

    let t_rows = Instant::now();
    let list_box = gtk4::ListBox::new();
    for pkg in installed.iter().take(PAGE_SIZE) {
        let row = build_package_row(pkg, false, None);
        list_box.append(&row);
    }
    let batch_ms = t_rows.elapsed().as_millis();
    println!(
        "[REAL OK] installed -> {} paquetes leídos en {} ms; primer lote de {} filas GTK4 en {} ms",
        installed.len(),
        load_ms,
        installed.len().min(PAGE_SIZE),
        batch_ms
    );

    // 3b. Búsqueda combinando repos oficiales y AUR.
    let t_search = Instant::now();
    let search_res = rt.block_on(backend.search(Query::new("firefox")))?;
    let search_ms = t_search.elapsed().as_millis();
    let all_found: Vec<_> = search_res
        .installed
        .iter()
        .chain(&search_res.available)
        .collect();
    let repo_count = all_found
        .iter()
        .filter(|p| p.id.origin != gem_arch::ORIGIN_AUR && p.id.origin != gem_arch::ORIGIN_LOCAL)
        .count();
    let aur_count = all_found
        .iter()
        .filter(|p| p.id.origin == gem_arch::ORIGIN_AUR)
        .count();
    println!(
        "[REAL OK] search(\"firefox\") -> {} instalados + {} disponibles en {} ms (repos: {}, AUR: {})",
        search_res.installed.len(),
        search_res.available.len(),
        search_ms,
        repo_count,
        aur_count
    );

    // 3c. Comprobar información e historial de un paquete real (pacman).
    let pacman_id = installed
        .iter()
        .find(|p| p.id.name == "pacman")
        .map(|p| p.id.clone())
        .unwrap_or_else(|| installed[0].id.clone());
    let info = rt.block_on(backend.info(&pacman_id))?;
    let history = rt.block_on(backend.history(&pacman_id))?;
    println!(
        "[REAL OK] info/history({}) -> {} campos, {} entradas en pacman.log",
        pacman_id,
        info.fields.len(),
        history.len()
    );

    // 3d. Probar el error esperado al intentar instalar en Fase 1 y verificar el banner de error.
    let err_notice = rt.block_on(async {
        let mut rx = backend.subscribe();
        let observer = tokio::spawn(async move {
            let mut st = UiState::new(ThemeMode::Matugen, "real".into());
            while let Ok(ev) = rx.recv().await {
                st.apply_event(&ev);
                if matches!(ev, Event::TaskFinished { .. }) {
                    break;
                }
            }
            st
        });
        let err = backend
            .install(pacman_id.clone())
            .await
            .expect_err("instalar en fase 1 debe devolver error");
        let st = observer.await.expect("observer");
        (err, st)
    });
    assert!(
        err_notice
            .1
            .notices
            .iter()
            .any(|n| n.level == MessageLevel::Error && n.body.contains("fase 2")),
        "debe generarse el banner de error de Fase 1 al intentar instalar"
    );
    println!(
        "[REAL OK] install({}) -> error esperado en banner: {}",
        pacman_id, err_notice.0
    );

    Ok(())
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
