//! Punto de entrada del binario `gekko-bauh` (usa `gem-arch` real por defecto, o `--mock`).

mod app;
mod confirm;
mod state;
mod theme;

use app::{AppInit, GekkoApp, PAGE_SIZE, build_package_row};
use gekko_core::{
    Backend, ConfirmOption, ConfirmRequest, Error, Event, Gem, GemId, MessageLevel, PackageId,
    Query, RequestId, TaskId,
};
use relm4::RelmApp;
use state::{
    ConfirmOptionKind, UiState, build_confirm_response, classify_confirm_option,
    is_pkgbuild_review, origin_badge_text, supports_package_history,
};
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
        match rt.block_on(build_real_backend()) {
            Ok(backend) => backend,
            Err(err) => {
                eprintln!("error al iniciar los gestores reales: {err}");
                return ExitCode::FAILURE;
            }
        }
    };

    let app = RelmApp::new("org.gekko.bauh").with_args(Vec::new());
    app.run::<GekkoApp>(AppInit { backend, is_mock });
    ExitCode::SUCCESS
}

/// Construye el backend real con `ArchGem` y `FlatpakGem` (solo si `can_work()` devuelve `Ok`).
async fn build_real_backend() -> gekko_core::Result<Backend> {
    let mut gems: Vec<Arc<dyn Gem>> = Vec::new();
    let mut first_error = None;

    match gem_arch::ArchGem::new() {
        Ok(arch) => gems.push(Arc::new(arch)),
        Err(err) => first_error = Some(err),
    }

    let flatpak = gem_flatpak::FlatpakGem::new();
    if flatpak.can_work().await.is_ok() {
        gems.push(Arc::new(flatpak));
    }

    let eopkg = gem_eopkg::EopkgGem::new();
    if eopkg.can_work().await.is_ok() {
        gems.push(Arc::new(eopkg));
    }

    if gems.is_empty()
        && let Some(err) = first_error
    {
        return Err(err);
    }

    Ok(Backend::new(gems))
}

/// Comprueba carga de CSS en GTK4 real, los flujos del mock y (salvo `--mock`) el backend real `gem-arch`.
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

    // 2. Verificar todos los flujos del mock (install, error, uninstall, upgrade, ignore, downgrade, cancel).
    let mock_result = rt.block_on(verify_mock_flows());
    if let Err(err) = mock_result {
        eprintln!("Self-test mock falló: {err}");
        return ExitCode::FAILURE;
    }

    if mock_only {
        println!("Self-test (--mock) completado.");
        return ExitCode::SUCCESS;
    }

    // 3. Verificar backend real `gem-arch`.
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

    // Instalar yay-bin (confirmación de dependencias con opción bloqueada + opcional)
    run_case_with_auto_confirm(&backend, "yay-bin", async {
        backend
            .install(PackageId::new(GemId::Arch, "aur", "yay-bin"))
            .await
    })
    .await?;

    // Instalar paquete-roto (error a mitad de camino)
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

    // Ignorar actualizaciones sobre firefox y volver a habilitarlo
    let firefox = PackageId::new(GemId::Arch, "extra", "firefox");
    backend.set_ignore_updates(&firefox, true).await?;
    assert!(!backend.updates().await?.iter().any(|u| u.id == firefox));
    backend.set_ignore_updates(&firefox, false).await?;
    assert!(backend.updates().await?.iter().any(|u| u.id == firefox));
    println!("[MOCK OK] set_ignore_updates(firefox) -> activado y desactivado");

    // Volver a versión anterior (downgrade) sobre neovim desde el historial
    let neovim = PackageId::new(GemId::Arch, "extra", "neovim");
    backend
        .downgrade(neovim.clone(), "anterior-1".into())
        .await?;
    let installed_neovim = backend
        .installed()
        .await?
        .into_iter()
        .find(|p| p.id == neovim)
        .expect("neovim sigue instalado");
    assert_eq!(
        installed_neovim.installed_version.as_deref(),
        Some("anterior-1")
    );
    println!("[MOCK OK] downgrade(neovim -> anterior-1) -> versión restaurada");

    // Desinstalar neovim (confirmación simple)
    run_case_with_auto_confirm(&backend, "desinstalar neovim", async {
        backend.uninstall(neovim).await
    })
    .await?;

    // Actualizar con lista de paquetes y paquete a eliminar
    let updates = backend.updates().await?;
    let ids: Vec<PackageId> = updates.into_iter().map(|u| u.id).collect();
    run_case_with_auto_confirm(&backend, "actualizar", async { backend.upgrade(ids).await })
        .await?;

    // Cancelar una tarea en curso con `backend.cancel(task)`
    let slow_backend = Backend::mock_with_delay(Duration::from_millis(30));
    let mut rx = slow_backend.subscribe();
    let canceller = slow_backend.clone();
    let watcher = tokio::spawn(async move {
        let mut st = UiState::new(ThemeMode::Matugen, "self-test".into());
        while let Ok(ev) = rx.recv().await {
            st.apply_event(&ev);
            if let Event::Progress {
                percent: Some(20), ..
            } = ev
                && let Some(task) = st.current_task_id()
            {
                canceller.cancel(task);
            }
            if matches!(ev, Event::TaskFinished { .. }) {
                break;
            }
        }
        st
    });
    let cancel_err = slow_backend
        .install(PackageId::new(GemId::Arch, "extra", "gimp"))
        .await
        .expect_err("la instalación cancelada debe terminar con Error::Cancelled");
    assert!(matches!(cancel_err, Error::Cancelled));
    let cancel_st = watcher.await.expect("watcher");
    assert!(cancel_st.notices.is_empty());
    println!("[MOCK OK] cancel(gimp) -> cancelado limpio sin aviso de error");

    // Verificar clasificación de diálogos AUR (repo:<n>, aur:<base>, remove:<n> y PKGBUILD)
    assert_eq!(
        classify_confirm_option(&ConfirmOption::new("repo:go", "go")),
        ConfirmOptionKind::RepoDep
    );
    assert_eq!(
        classify_confirm_option(&ConfirmOption::new("aur:yay", "yay")),
        ConfirmOptionKind::AurBuild
    );
    assert_eq!(
        classify_confirm_option(&ConfirmOption::new("remove:legacy", "legacy")),
        ConfirmOptionKind::Remove
    );
    let pkgbuild_req = ConfirmRequest {
        id: RequestId(99),
        task: TaskId(99),
        title: "Revisa el PKGBUILD de yay".into(),
        body: (1..=150)
            .map(|i| format!("# línea {i}\npkgname=yay"))
            .collect::<Vec<_>>()
            .join("\n"),
        options: Vec::new(),
        multiple: false,
        accept_label: None,
        cancel_label: None,
    };
    assert!(is_pkgbuild_review(&pkgbuild_req));
    assert_eq!(
        origin_badge_text(&PackageId::new(GemId::Arch, "chaotic-aur", "pfetch")),
        "repo: chaotic-aur"
    );
    assert_eq!(
        origin_badge_text(&PackageId::new(GemId::Arch, "aur", "pfetch")),
        "AUR"
    );
    assert_eq!(
        origin_badge_text(&PackageId::new(GemId::Eopkg, "solus", "firefox")),
        "Solus"
    );
    assert!(!supports_package_history(GemId::Eopkg));
    println!(
        "[AUR UI OK] clasificación repo:/aur:/remove:, badges repo/AUR/Solus y visor PKGBUILD verificados"
    );

    Ok(())
}

fn verify_real_arch(rt: &tokio::runtime::Runtime) -> gekko_core::Result<()> {
    let backend = rt.block_on(build_real_backend())?;
    let active_gems = backend.gem_ids();
    println!("[REAL OK] gems activas: {:?}", active_gems);

    // 3a. Cargar paquetes instalados reales (Arch + Flatpak si está disponible) y medir lote GTK4.
    let t0 = Instant::now();
    let installed = rt.block_on(backend.installed())?;
    let load_ms = t0.elapsed().as_millis();
    assert!(
        !installed.is_empty(),
        "el backend real debe devolver los paquetes instalados"
    );
    let arch_count = installed.iter().filter(|p| p.id.gem == GemId::Arch).count();
    let flatpak_count = installed
        .iter()
        .filter(|p| p.id.gem == GemId::Flatpak)
        .count();

    let t_rows = Instant::now();
    let list_box = gtk4::ListBox::new();
    for pkg in installed.iter().take(PAGE_SIZE) {
        let row = build_package_row(pkg, false, false, None);
        list_box.append(&row);
    }
    let batch_ms = t_rows.elapsed().as_millis();
    println!(
        "[REAL OK] installed -> {} paquetes (Arch: {}, Flatpak: {}) en {} ms; primer lote de {} filas GTK4 en {} ms",
        installed.len(),
        arch_count,
        flatpak_count,
        load_ms,
        installed.len().min(PAGE_SIZE),
        batch_ms
    );

    if let Some(fp) = installed.iter().find(|p| p.id.gem == GemId::Flatpak) {
        let fp_row = build_package_row(fp, false, false, None);
        list_box.append(&fp_row);
        println!(
            "[REAL OK] flatpak ejemplo -> título: «{}», origen: «{}»",
            fp.display_name,
            origin_badge_text(&fp.id)
        );
    }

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

    // 3d. Comprobar aviso (no error rojo) en downgrade sobre chaotic-aur (`Error::Unsupported`).
    let chaotic_id = PackageId::new(GemId::Arch, "chaotic-aur", &pacman_id.name);
    let (downgrade_err, mut st) = rt.block_on(async {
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
            .downgrade(chaotic_id.clone(), "0.0-1".into())
            .await
            .expect_err("downgrade en chaotic-aur sin caché debe devolver Error::Unsupported");
        let st = observer.await.expect("observer");
        (err, st)
    });
    assert!(
        matches!(downgrade_err, Error::Unsupported(_)),
        "se esperaba Error::Unsupported, llegó: {downgrade_err:?}"
    );
    if let Error::Unsupported(reason) = &downgrade_err {
        st.record_unsupported_warning("Aviso", reason);
    }
    assert!(
        st.notices.iter().any(|n| n.level == MessageLevel::Warning),
        "el motivo de Error::Unsupported debe mostrarse como aviso (Warning)"
    );
    assert!(
        !st.notices.iter().any(|n| n.level == MessageLevel::Error),
        "Error::Unsupported no debe mostrarse como error rojo"
    );
    println!("[REAL OK] downgrade({chaotic_id}) -> aviso amarillo (no error): {downgrade_err}");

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
