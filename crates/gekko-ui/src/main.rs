//! Punto de entrada del binario `gekko-bauh` (usa `gekko-gems` real por defecto, o `--mock`).

mod app;
mod confirm;
mod icons;
mod settings;
mod state;
mod theme;

use app::{AppInit, GekkoApp, PAGE_SIZE, build_appimage_file_dialog, build_package_row};
use gekko_core::{
    Backend, Config, ConfirmOption, ConfirmRequest, Error, Event, GemId, InfoField, MessageLevel,
    Package, PackageId, PackageInfo, PackageKind, Query, RequestId, TaskId,
};
use gekko_i18n::t;
use gtk4::prelude::{ButtonExt, CheckButtonExt, GtkWindowExt};
use relm4::RelmApp;
use state::{
    ConfirmOptionKind, UiState, build_confirm_response, classify_confirm_option, gems_to_config,
    info_update_url, is_aur_package, is_pkgbuild_review, origin_badge_text,
    search_placeholder_text, supports_package_history, supports_update_url,
    supports_upgrade_from_file, translate_info_key, translate_info_key_for_gem,
};
use std::cell::RefCell;
use std::process::ExitCode;
use std::rc::Rc;
use std::time::{Duration, Instant};
use theme::{ThemeMode, build_css, resolve_palette};

fn main() -> ExitCode {
    let config = Config::load_or_default();
    gekko_i18n::init(config.locale.as_deref());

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
        match rt.block_on(gekko_gems::backend()) {
            Ok(backend) => backend,
            Err(err) => {
                eprintln!("{}", t!("ui-startup-error", error = err.to_string()));
                return ExitCode::FAILURE;
            }
        }
    };

    let app = RelmApp::new("org.gekko.bauh").with_args(Vec::new());
    app.run::<GekkoApp>(AppInit {
        backend,
        config,
        is_mock,
    });
    ExitCode::SUCCESS
}

/// Comprueba carga de CSS en GTK4 real, los flujos del mock y (salvo `--mock`) el backend real `gekko-gems`.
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

    // 1b. Verificar creación de la ventana GTK4 de ajustes y mapeos de `Config` sin escribir en disco.
    let settings_win = settings::build_settings_window(None, &Config::default(), None);
    let expected_settings_title = t!("settings-title");
    assert_eq!(
        settings_win.title().as_deref(),
        Some(expected_settings_title.as_str())
    );
    assert_eq!(gems_to_config(&GemId::ALL), None);
    assert_eq!(
        ThemeMode::from_config_str(Some("aurora")),
        ThemeMode::Aurora
    );
    let en = gekko_i18n::Localizer::new("en");
    let es = gekko_i18n::Localizer::new("es");
    assert_eq!(en.format("settings-title", None), "Settings");
    assert_eq!(es.format("settings-title", None), "Ajustes");
    println!(
        "[SETTINGS OK] ventana GTK4 de ajustes, Config e i18n (idioma activo: {}) verificados",
        gekko_i18n::language()
    );

    // 1c. Verificar diálogo FileDialog para importar *.AppImage y clasificador de iconos.
    let import_dialog = build_appimage_file_dialog();
    assert!(import_dialog.default_filter().is_some());
    assert_eq!(
        icons::classify_icon_source(Some("/tmp/icon.svg")),
        icons::IconSource::FilePath("/tmp/icon.svg")
    );
    assert_eq!(
        icons::classify_icon_source(Some("firefox")),
        icons::IconSource::ThemeName("firefox")
    );
    assert_eq!(
        icons::classify_icon_source(None),
        icons::IconSource::Fallback
    );
    println!("[IMPORT/ICONS OK] FileDialog (*.AppImage) y clasificador de iconos verificados");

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

    // 3. Verificar backend real `gekko-gems`.
    match verify_real_arch(rt) {
        Ok(()) => {
            println!("Self-test completo: CSS GTK4, mock y backend real gekko-gems verificados.");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("Self-test real (gekko-gems) falló: {err}");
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
        t!("origin-repo", repo = "chaotic-aur")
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
    assert_eq!(
        origin_badge_text(&PackageId::new(GemId::AppImage, "appimage", "localsend")),
        "AppImage"
    );
    assert_eq!(
        origin_badge_text(&PackageId::new(
            GemId::AppImage,
            "imported",
            "epic_games_launcher"
        )),
        t!("origin-imported")
    );
    assert_eq!(
        origin_badge_text(&PackageId::new(GemId::AppImage, "appimagehub", "Obsidian")),
        "AppImageHub"
    );
    assert!(!supports_package_history(GemId::AppImage));
    assert!(!t!("ui-btn-upgrade-from-file").is_empty());
    let ai_installed_sample = Package {
        id: PackageId::new(GemId::AppImage, "imported", "epic_games_launcher"),
        display_name: "Epic Games Launcher".into(),
        summary: None,
        kind: PackageKind::App,
        installed_version: Some("1.0".into()),
        latest_version: Some("1.0".into()),
        icon: None,
        installed_size: None,
        ignored_updates: false,
    };
    let ai_available_sample = Package {
        id: PackageId::new(GemId::AppImage, "appimagehub", "Obsidian"),
        installed_version: None,
        ..ai_installed_sample.clone()
    };
    assert!(supports_upgrade_from_file(&ai_installed_sample));
    assert!(!supports_upgrade_from_file(&ai_available_sample));
    assert!(supports_update_url(&ai_installed_sample));
    assert!(!supports_update_url(&ai_available_sample));
    assert_eq!(translate_info_key("info.update_url"), t!("info-update-url"));
    assert!(!t!("ui-update-url-save").is_empty());
    assert!(!t!("ui-update-url-clear").is_empty());
    let sample_info_url = PackageInfo {
        fields: vec![InfoField {
            key: "info.update_url".into(),
            value: "https://example.com/App-x86_64.AppImage".into(),
        }],
        ..PackageInfo::default()
    };
    assert_eq!(
        info_update_url(&sample_info_url),
        Some("https://example.com/App-x86_64.AppImage")
    );
    assert_eq!(translate_info_key("info.file"), t!("info-file"));
    assert_eq!(
        translate_info_key("info.update_source"),
        t!("info-update-source")
    );
    assert_eq!(translate_info_key("info.categories"), t!("info-categories"));
    let _shot_widget = icons::build_screenshot_widget("/nonexistent/gekko-bauh-shot.png");
    assert_eq!(
        origin_badge_text(&PackageId::new(
            GemId::Github,
            "github",
            "dylanaraps/pfetch"
        )),
        "GitHub"
    );
    assert!(!supports_package_history(GemId::Github));
    assert_eq!(translate_info_key("info.repository"), t!("info-repository"));
    assert_eq!(translate_info_key("info.branch"), t!("info-branch"));
    assert_eq!(
        translate_info_key("info.last_commit"),
        t!("info-last-commit")
    );
    assert_eq!(translate_info_key("info.stars"), t!("info-stars"));
    assert_eq!(translate_info_key("info.archived"), t!("info-archived"));
    assert_eq!(
        translate_info_key("info.build_method"),
        t!("info-build-method")
    );
    assert_eq!(translate_info_key("info.artifacts"), t!("info-artifacts"));
    assert_eq!(
        translate_info_key_for_gem(GemId::Github, "info.file"),
        t!("info-file-github")
    );

    // Verificar diálogo GTK4 real de compilación de GitHub: radio (multiple = false),
    // comando literal en description y banner de advertencia del cuerpo.
    let gh_build_req = ConfirmRequest {
        id: RequestId(100),
        task: TaskId(100),
        title: "¿Compilar yo/hola?".into(),
        body: "yo/hola ya está clonado. También se puede compilar e instalar con Cargo (Rust):\n\ncargo install --path . --locked --force\n\nCompilar ejecuta código del repositorio en tu equipo (como tu usuario, nunca como root). Hazlo solo si confías en yo/hola.".into(),
        options: vec![
            ConfirmOption {
                selected: true,
                ..ConfirmOption::new("clone-only", "Solo clonar (sin compilar)")
            },
            ConfirmOption {
                selected: false,
                description: Some("cargo install --path . --locked --force".into()),
                ..ConfirmOption::new("build", "Compilar e instalar con Cargo (Rust)")
            },
        ],
        multiple: false,
        accept_label: None,
        cancel_label: None,
    };
    let built_confirm = confirm::build_confirm_window(None, gh_build_req, backend.clone());
    assert!(built_confirm.has_warning_banner);
    assert_eq!(built_confirm.checks.len(), 2);
    assert_eq!(built_confirm.checks[0].0, "clone-only");
    assert_eq!(built_confirm.checks[1].0, "build");
    assert!(built_confirm.checks[0].1.is_active());
    assert!(!built_confirm.checks[1].1.is_active());
    let expected_accept = t!("confirm-accept");
    assert_eq!(
        built_confirm.accept_btn.label().as_deref(),
        Some(expected_accept.as_str())
    );
    built_confirm.checks[1].1.set_active(true);
    assert!(!built_confirm.checks[0].1.is_active());
    assert!(built_confirm.checks[1].1.is_active());
    let expected_build = t!("confirm-build");
    assert_eq!(
        built_confirm.accept_btn.label().as_deref(),
        Some(expected_build.as_str())
    );
    assert_eq!(
        search_placeholder_text(false, None),
        t!("search-placeholder-all")
    );
    assert_eq!(
        search_placeholder_text(false, Some(GemId::Github)),
        t!("search-placeholder-github")
    );
    let gh_sample = Package {
        id: PackageId::new(GemId::Github, "github", "dylanaraps/pfetch"),
        display_name: "dylanaraps/pfetch".into(),
        summary: Some("https://github.com/dylanaraps/pfetch".into()),
        kind: PackageKind::Other,
        installed_version: Some("master@8912397".into()),
        latest_version: Some("master@8912397".into()),
        icon: None,
        installed_size: None,
        ignored_updates: false,
    };
    let _gh_row = build_package_row(&gh_sample, false, false, None);
    println!(
        "[AUR UI OK] clasificación repo:/aur:/remove:, badges repo/AUR/Solus/AppImage/GitHub y visor PKGBUILD verificados"
    );

    Ok(())
}

fn verify_real_arch(rt: &tokio::runtime::Runtime) -> gekko_core::Result<()> {
    let backend = rt.block_on(gekko_gems::backend())?;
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
    let appimage_count = installed
        .iter()
        .filter(|p| p.id.gem == GemId::AppImage)
        .count();
    let github_count = installed
        .iter()
        .filter(|p| p.id.gem == GemId::Github)
        .count();
    let file_icon_count = installed
        .iter()
        .filter(|p| {
            matches!(
                icons::classify_icon_source(p.icon.as_deref()),
                icons::IconSource::FilePath(_)
            )
        })
        .count();
    let theme_icon_count = installed
        .iter()
        .filter(|p| {
            matches!(
                icons::classify_icon_source(p.icon.as_deref()),
                icons::IconSource::ThemeName(_)
            )
        })
        .count();

    let t_rows = Instant::now();
    let list_box = gtk4::ListBox::new();
    for pkg in installed.iter().take(PAGE_SIZE) {
        let row = build_package_row(pkg, false, false, None);
        list_box.append(&row);
    }
    let batch_ms = t_rows.elapsed().as_millis();
    println!(
        "[REAL OK] installed -> {} paquetes (Arch: {}, Flatpak: {}, AppImage: {}, GitHub: {}; iconos archivo: {}, tema: {}) en {} ms; primer lote de {} filas GTK4 en {} ms",
        installed.len(),
        arch_count,
        flatpak_count,
        appimage_count,
        github_count,
        file_icon_count,
        theme_icon_count,
        load_ms,
        installed.len().min(PAGE_SIZE),
        batch_ms
    );

    if let Some(pkg_with_file_icon) = installed.iter().find(|p| {
        matches!(
            icons::classify_icon_source(p.icon.as_deref()),
            icons::IconSource::FilePath(_)
        )
    }) {
        let path = pkg_with_file_icon.icon.as_deref().unwrap_or_default();
        let tex_loaded = icons::load_texture_sync(path).is_some();
        let _img = icons::build_package_icon(pkg_with_file_icon, 48);
        println!(
            "[REAL OK] icono archivo ({}) -> textura cargada: {} ({path})",
            pkg_with_file_icon.display_name, tex_loaded
        );
    }
    assert!(icons::load_texture_sync("/nonexistent/gekko-bauh-icon.svg").is_none());

    if let Some(fp) = installed.iter().find(|p| p.id.gem == GemId::Flatpak) {
        let fp_row = build_package_row(fp, false, false, None);
        list_box.append(&fp_row);
        println!(
            "[REAL OK] flatpak ejemplo -> título: «{}», origen: «{}»",
            fp.display_name,
            origin_badge_text(&fp.id)
        );
    }

    if let Some(ai) = installed.iter().find(|p| p.id.gem == GemId::AppImage) {
        let ai_row = build_package_row(ai, false, false, None);
        list_box.append(&ai_row);
        let ai_info = rt.block_on(backend.info(&ai.id))?;
        println!(
            "[REAL OK] appimage ejemplo -> título: «{}», origen: «{}», {} campos",
            ai.display_name,
            origin_badge_text(&ai.id),
            ai_info.fields.len()
        );
    }

    if let Some(gh) = installed.iter().find(|p| p.id.gem == GemId::Github) {
        let gh_row = build_package_row(gh, false, false, None);
        list_box.append(&gh_row);
        let gh_info = rt.block_on(backend.info(&gh.id))?;
        println!(
            "[REAL OK] github ejemplo -> título: «{}», versión: {:?}, {} campos",
            gh.display_name,
            gh.installed_version,
            gh_info.fields.len()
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
        .filter(|p| !is_aur_package(p) && p.id.origin != "local")
        .count();
    let aur_count = all_found.iter().filter(|p| is_aur_package(p)).count();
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

    // 3e. Si AppImage está activa, comprobar el catálogo de AppImageHub (búsqueda, origen y ficha).
    if active_gems.contains(&GemId::AppImage) {
        let mut ai_query = Query::new("obsidian");
        ai_query.gems.push(GemId::AppImage);
        ai_query.limit = Some(5);
        let ai_res = rt.block_on(backend.search(ai_query))?;
        if let Some(sample) = ai_res.available.first() {
            assert_eq!(sample.id.origin, "appimagehub");
            assert_eq!(origin_badge_text(&sample.id), "AppImageHub");
            let _row = build_package_row(sample, false, false, None);
            let ai_info = rt.block_on(backend.info(&sample.id))?;
            println!(
                "[REAL OK] catálogo AppImageHub ({}) -> {} disponibles, {} campos, {} capturas",
                sample.display_name,
                ai_res.available.len(),
                ai_info.fields.len(),
                ai_info.screenshots.len()
            );
        } else {
            println!(
                "[REAL OK] catálogo AppImageHub -> {} instalados, 0 disponibles para 'obsidian'",
                ai_res.installed.len()
            );
        }
    }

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
