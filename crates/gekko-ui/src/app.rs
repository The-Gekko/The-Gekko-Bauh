//! Ventana principal de `gekko-bauh` (GTK4 + relm4, con `gekko-gems` real o `--mock`).

use crate::confirm::show_confirm_dialog;
use crate::icons::{build_package_icon, build_screenshot_widget, invalidate_icon_cache};
use crate::settings::show_settings_dialog;
use crate::state::{
    StatusFilter, UiState, format_appimage_origin, format_flatpak_origin, format_github_origin,
    format_size, gems_changed, info_update_url, is_appimagehub_package, is_aur_package,
    is_imported_appimage, kind_label, origin_badge_text, search_placeholder_text,
    short_technical_id, supports_package_history, supports_update_url, supports_upgrade_from_file,
    translate_info_key, translate_info_key_for_gem,
};
use crate::theme::{ThemeMode, apply_theme, attach_provider};
use gekko_core::{
    Backend, Config, Error, Event, GemId, HistoryEntry, MessageLevel, Package, PackageId,
    PackageInfo, PackageUpdate, SearchResult,
};
use gekko_i18n::t;
use gtk4::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender};
use std::fmt;
use std::path::PathBuf;
use std::time::Duration;
use tokio::sync::broadcast::error::RecvError;

/// Envoltorio con `Debug` para enviar un `Backend` reconstruido por el canal de `relm4`.
pub struct RebuiltBackend(pub Backend);

impl fmt::Debug for RebuiltBackend {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("RebuiltBackend")
            .field(&self.0.gem_ids())
            .finish()
    }
}

/// Número de filas creadas por lote en `gtk4::ListBox` para mantener la tabla fluida con ~1000+ paquetes.
pub const PAGE_SIZE: usize = 80;
/// Espera tras escribir en la búsqueda antes de consultar libalpm y el RPC del AUR.
const SEARCH_DEBOUNCE_MS: u64 = 280;

pub struct AppInit {
    pub backend: Backend,
    pub config: Config,
    pub is_mock: bool,
}

pub struct GekkoApp {
    backend: Backend,
    config: Config,
    is_mock: bool,
    provider: gtk4::CssProvider,
    state: UiState,
    mutation_running: bool,
    update_url_saving: Option<PackageId>,
    update_url_draft: Option<(PackageId, String)>,
    update_url_error: Option<(PackageId, String)>,
    log_visible: bool,
    search_seq: u64,
    visible_limit: usize,
    // Contadores de revisión para evitar reconstrucciones innecesarias de widgets.
    list_rev: u64,
    inspector_rev: u64,
    notices_rev: u64,
    logs_rev: u64,
    filters_rev: u64,
}

#[derive(Debug)]
pub enum AppInput {
    Refresh,
    SearchChanged(String),
    SearchSubmit(String),
    RunSearch(u64),
    SetStatusFilter(StatusFilter),
    SetGemFilter(Option<GemId>),
    LoadMoreRows,
    SelectPackage(PackageId),
    Install(PackageId),
    OpenImportAppImage,
    InstallFile {
        gem: GemId,
        path: PathBuf,
    },
    OpenUpgradeAppImageFile(PackageId),
    UpgradeFromFile {
        id: PackageId,
        path: PathBuf,
    },
    Uninstall(PackageId),
    Upgrade(Vec<PackageId>),
    UpgradeAll,
    Downgrade {
        id: PackageId,
        version: String,
    },
    SetIgnoreUpdates {
        id: PackageId,
        ignore: bool,
    },
    IgnoreUpdatesDone {
        id: PackageId,
        ignore: bool,
        result: Result<(), Error>,
    },
    SetUpdateUrl {
        id: PackageId,
        url: Option<String>,
    },
    UpdateUrlDone {
        id: PackageId,
        cleared: bool,
        result: Result<(), Error>,
    },
    CancelActiveTask,
    OpenSettings,
    SaveSettings(Config),
    BackendRebuilt(Result<RebuiltBackend, String>),
    SetTheme(ThemeMode),
    ReloadTheme,
    DismissNotice(u64),
    ToggleLog(bool),
    ClearLog,
    // Resultados asíncronos desde `Backend`.
    SearchLoaded {
        seq: u64,
        result: SearchResult,
    },
    UpdatesLoaded(Vec<PackageUpdate>),
    DetailsLoaded {
        id: PackageId,
        info: Option<PackageInfo>,
        history: Vec<HistoryEntry>,
    },
    MutationDone(Option<String>),
    BackendEvent(Event),
}

pub struct AppWidgets {
    subtitle: gtk4::Label,
    theme_dropdown: gtk4::DropDown,
    upgrade_all_btn: gtk4::Button,
    refresh_btn: gtk4::Button,
    search_entry: gtk4::SearchEntry,
    status_all_btn: gtk4::ToggleButton,
    status_installed_btn: gtk4::ToggleButton,
    status_available_btn: gtk4::ToggleButton,
    status_updates_btn: gtk4::ToggleButton,
    gem_chips_box: gtk4::Box,
    gem_buttons: Vec<(Option<GemId>, gtk4::ToggleButton)>,
    import_appimage_btn: gtk4::Button,
    notices_box: gtk4::Box,
    col_pkg_label: gtk4::Label,
    list_box: gtk4::ListBox,
    empty_list_label: gtk4::Label,
    load_more_row: Option<gtk4::ListBoxRow>,
    rendered_rows: usize,
    inspector_header: gtk4::Box,
    inspector_stack: gtk4::Stack,
    inspector_switcher: gtk4::StackSwitcher,
    inspector_info_box: gtk4::Box,
    inspector_history_scroller: gtk4::ScrolledWindow,
    inspector_history_box: gtk4::Box,
    spinner: gtk4::Spinner,
    status_label: gtk4::Label,
    substatus_label: gtk4::Label,
    progress_bar: gtk4::ProgressBar,
    cancel_btn: gtk4::Button,
    log_toggle: gtk4::ToggleButton,
    log_revealer: gtk4::Revealer,
    log_view: gtk4::TextView,
    log_buffer: gtk4::TextBuffer,
    // Últimas revisiones pintadas.
    rendered_list_rev: u64,
    rendered_inspector_rev: u64,
    rendered_notices_rev: u64,
    rendered_logs_rev: u64,
    rendered_log_gen: u64,
    rendered_log_count: usize,
    rendered_filters_rev: u64,
}

impl GekkoApp {
    fn mode_badge(&self) -> String {
        if self.is_mock {
            t!("ui-mode-mock")
        } else {
            let names: Vec<&str> = self
                .backend
                .gem_ids()
                .into_iter()
                .map(gem_display_name)
                .collect();
            if names.is_empty() {
                t!("ui-mode-real")
            } else {
                names.join(" + ")
            }
        }
    }

    fn spawn_load_catalog(&self, seq: u64, sender: &ComponentSender<Self>) {
        let query = self.state.build_query();
        let backend = self.backend.clone();
        let is_mock = self.is_mock;
        let tx = sender.input_sender().clone();

        tokio::spawn(async move {
            let outcome = if !is_mock && query.text.is_empty() {
                backend.installed().await.map(|installed| SearchResult {
                    installed,
                    available: Vec::new(),
                })
            } else {
                backend.search(query).await
            };
            if let Ok(result) = outcome {
                let _ = tx.send(AppInput::SearchLoaded { seq, result });
            }
        });
    }

    fn spawn_load_updates(&self, sender: &ComponentSender<Self>) {
        let backend = self.backend.clone();
        let tx = sender.input_sender().clone();
        tokio::spawn(async move {
            if let Ok(updates) = backend.updates().await {
                let _ = tx.send(AppInput::UpdatesLoaded(updates));
            }
        });
    }

    fn spawn_refresh(&mut self, sender: &ComponentSender<Self>) {
        self.search_seq += 1;
        let seq = self.search_seq;
        self.spawn_load_catalog(seq, sender);
        self.spawn_load_updates(sender);
    }

    fn spawn_load_details(&self, id: PackageId, sender: &ComponentSender<Self>) {
        let backend = self.backend.clone();
        let tx = sender.input_sender().clone();
        tokio::spawn(async move {
            let info = backend.info(&id).await.ok();
            let history = if supports_package_history(id.gem) {
                backend.history(&id).await.unwrap_or_default()
            } else {
                Vec::new()
            };
            let _ = tx.send(AppInput::DetailsLoaded { id, info, history });
        });
    }
}

impl Component for GekkoApp {
    type CommandOutput = ();
    type Init = AppInit;
    type Input = AppInput;
    type Output = ();
    type Root = gtk4::Window;
    type Widgets = AppWidgets;

    fn init_root() -> Self::Root {
        let window = gtk4::Window::builder()
            .title("Gekko Bauh")
            .default_width(1180)
            .default_height(760)
            .build();
        window.add_css_class("gekko-window");
        window
    }

    fn init(
        init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let AppInit {
            backend,
            config,
            is_mock,
        } = init;
        let theme_mode = ThemeMode::from_config_str(config.ui.theme.as_deref());
        let (provider, palette) = attach_provider(theme_mode);
        let gems = backend.gem_ids();

        // Suscripción permanente al flujo de eventos del backend.
        spawn_backend_listener(&backend, &sender);

        let main_vbox = gtk4::Box::new(gtk4::Orientation::Vertical, 0);

        // ── 1. Cabecera superior ─────────────────────────────────────────────
        let header = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
        header.add_css_class("gekko-header");
        header.set_valign(gtk4::Align::Center);

        let brand_box = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
        brand_box.set_hexpand(true);

        let title = gtk4::Label::new(Some("Gekko Bauh"));
        title.add_css_class("gekko-title");
        title.set_halign(gtk4::Align::Start);

        let initial_mode = if is_mock {
            t!("ui-mode-mock")
        } else if gems.is_empty() {
            t!("ui-mode-real")
        } else {
            gems.iter()
                .map(|g| gem_display_name(*g))
                .collect::<Vec<_>>()
                .join(" + ")
        };
        let subtitle_text = t!(
            "ui-header-subtitle",
            theme = palette.source_label.as_str(),
            mode = initial_mode.as_str()
        );
        let subtitle = gtk4::Label::new(Some(&subtitle_text));
        subtitle.add_css_class("gekko-subtitle");
        subtitle.set_halign(gtk4::Align::Start);

        brand_box.append(&title);
        brand_box.append(&subtitle);
        header.append(&brand_box);

        let theme_labels: Vec<String> = ThemeMode::ALL.iter().map(|m| m.label()).collect();
        let theme_label_refs: Vec<&str> = theme_labels.iter().map(String::as_str).collect();
        let theme_dropdown = gtk4::DropDown::from_strings(&theme_label_refs);
        theme_dropdown.set_selected(theme_mode.to_index());
        {
            let tx = sender.input_sender().clone();
            theme_dropdown.connect_selected_notify(move |dd| {
                let _ = tx.send(AppInput::SetTheme(ThemeMode::from_index(dd.selected())));
            });
        }
        header.append(&theme_dropdown);

        let reload_theme_btn = gtk4::Button::with_label(&t!("ui-reload-theme"));
        reload_theme_btn.add_css_class("gekko-btn");
        {
            let tx = sender.input_sender().clone();
            reload_theme_btn.connect_clicked(move |_| {
                let _ = tx.send(AppInput::ReloadTheme);
            });
        }
        header.append(&reload_theme_btn);

        let settings_btn = gtk4::Button::with_label(&t!("settings-title"));
        settings_btn.add_css_class("gekko-btn");
        {
            let tx = sender.input_sender().clone();
            settings_btn.connect_clicked(move |_| {
                let _ = tx.send(AppInput::OpenSettings);
            });
        }
        header.append(&settings_btn);

        let refresh_btn = gtk4::Button::with_label(&t!("ui-refresh"));
        refresh_btn.add_css_class("gekko-btn");
        {
            let tx = sender.input_sender().clone();
            refresh_btn.connect_clicked(move |_| {
                let _ = tx.send(AppInput::Refresh);
            });
        }
        header.append(&refresh_btn);

        let upgrade_all_btn = gtk4::Button::with_label(&t!("ui-upgrade-all", count = 0));
        upgrade_all_btn.add_css_class("gekko-btn-primary");
        upgrade_all_btn.set_sensitive(false);
        {
            let tx = sender.input_sender().clone();
            upgrade_all_btn.connect_clicked(move |_| {
                let _ = tx.send(AppInput::UpgradeAll);
            });
        }
        header.append(&upgrade_all_btn);

        main_vbox.append(&header);

        // ── 2. Barra de búsqueda y filtros ───────────────────────────────────
        let toolbar = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
        toolbar.add_css_class("gekko-toolbar");

        let top_controls = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);

        let search_entry = gtk4::SearchEntry::new();
        search_entry.add_css_class("gekko-search");
        let initial_placeholder = search_placeholder_text(is_mock, None);
        search_entry.set_placeholder_text(Some(&initial_placeholder));
        if !is_mock {
            let tip = t!("search-tooltip-github");
            search_entry.set_tooltip_text(Some(&tip));
        }
        search_entry.set_hexpand(true);
        {
            let tx = sender.input_sender().clone();
            search_entry.connect_search_changed(move |entry| {
                let _ = tx.send(AppInput::SearchChanged(entry.text().to_string()));
            });
        }
        {
            let tx = sender.input_sender().clone();
            search_entry.connect_activate(move |entry| {
                let _ = tx.send(AppInput::SearchSubmit(entry.text().to_string()));
            });
        }
        top_controls.append(&search_entry);

        let status_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
        let status_all_btn = make_status_chip(StatusFilter::All, true, &sender);
        let status_installed_btn = make_status_chip(StatusFilter::Installed, false, &sender);
        let status_available_btn = make_status_chip(StatusFilter::Available, false, &sender);
        let status_updates_btn = make_status_chip(StatusFilter::Updates, false, &sender);
        status_box.append(&status_all_btn);
        status_box.append(&status_installed_btn);
        status_box.append(&status_available_btn);
        status_box.append(&status_updates_btn);
        top_controls.append(&status_box);

        toolbar.append(&top_controls);

        // Segunda fila: chips por gem (+ accesos rápidos en modo `--mock`).
        let second_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);

        let gem_caption = gtk4::Label::new(Some(&t!("ui-gem-caption")));
        gem_caption.add_css_class("gekko-subtitle");
        second_row.append(&gem_caption);

        let gem_chips_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
        let mut gem_buttons = Vec::new();
        let all_gems_label = t!("filter-gem-all");
        let all_gems_btn = make_gem_chip(None, &all_gems_label, true, &sender);
        gem_chips_box.append(&all_gems_btn);
        gem_buttons.push((None, all_gems_btn));

        for gem in &gems {
            let label = gem_display_name(*gem);
            let btn = make_gem_chip(Some(*gem), label, false, &sender);
            gem_chips_box.append(&btn);
            gem_buttons.push((Some(*gem), btn));
        }
        second_row.append(&gem_chips_box);

        let import_appimage_btn = gtk4::Button::with_label(&t!("ui-import-appimage"));
        import_appimage_btn.add_css_class("gekko-btn");
        import_appimage_btn.set_visible(is_mock || gems.contains(&GemId::AppImage));
        {
            let tx = sender.input_sender().clone();
            import_appimage_btn.connect_clicked(move |_| {
                let _ = tx.send(AppInput::OpenImportAppImage);
            });
        }
        second_row.append(&import_appimage_btn);

        if is_mock {
            let spacer = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
            spacer.set_hexpand(true);
            second_row.append(&spacer);

            let mock_label = gtk4::Label::new(Some(&t!("ui-mock-caption")));
            mock_label.add_css_class("gekko-subtitle");
            second_row.append(&mock_label);

            second_row.append(&make_quick_btn(
                &t!("ui-mock-install-yay"),
                AppInput::Install(PackageId::new(GemId::Arch, "aur", "yay-bin")),
                &sender,
            ));
            second_row.append(&make_quick_btn(
                &t!("ui-mock-install-broken"),
                AppInput::Install(PackageId::new(GemId::Arch, "aur", "paquete-roto")),
                &sender,
            ));
            second_row.append(&make_quick_btn(
                &t!("ui-mock-uninstall-neovim"),
                AppInput::Uninstall(PackageId::new(GemId::Arch, "extra", "neovim")),
                &sender,
            ));
        }

        toolbar.append(&second_row);
        main_vbox.append(&toolbar);

        // ── 3. Avisos no bloqueantes (`Event::Message`) ──────────────────────
        let notices_box = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
        notices_box.set_margin_top(6);
        notices_box.set_margin_start(12);
        notices_box.set_margin_end(12);
        notices_box.set_visible(false);
        main_vbox.append(&notices_box);

        // ── 4. Panel central dividido: tabla a la izquierda, ficha a la derecha ─
        let paned = gtk4::Paned::new(gtk4::Orientation::Horizontal);
        paned.set_vexpand(true);
        paned.set_hexpand(true);
        paned.set_position(740);
        paned.set_shrink_start_child(false);
        paned.set_shrink_end_child(false);

        // Izquierda: cabecera + tabla de paquetes
        let left_pane = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        left_pane.set_hexpand(true);
        left_pane.set_vexpand(true);

        let table_header = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
        table_header.add_css_class("gekko-table-header");

        let col_pkg_label = gtk4::Label::new(Some(&t!("ui-col-package")));
        col_pkg_label.set_hexpand(true);
        col_pkg_label.set_halign(gtk4::Align::Start);
        let col_gem = gtk4::Label::new(Some(&t!("ui-col-gem")));
        col_gem.set_width_chars(16);
        col_gem.set_halign(gtk4::Align::Start);
        let col_kind = gtk4::Label::new(Some(&t!("ui-col-kind")));
        col_kind.set_width_chars(10);
        col_kind.set_halign(gtk4::Align::Start);
        let col_ver = gtk4::Label::new(Some(&t!("ui-col-version")));
        col_ver.set_width_chars(20);
        col_ver.set_halign(gtk4::Align::Start);
        let col_act = gtk4::Label::new(Some(&t!("ui-col-action")));
        col_act.set_width_chars(18);
        col_act.set_halign(gtk4::Align::End);

        table_header.append(&col_pkg_label);
        table_header.append(&col_gem);
        table_header.append(&col_kind);
        table_header.append(&col_ver);
        table_header.append(&col_act);
        left_pane.append(&table_header);

        let empty_list_label = gtk4::Label::new(Some(&t!("ui-empty-default")));
        empty_list_label.add_css_class("gekko-pkg-summary");
        empty_list_label.set_margin_top(24);
        empty_list_label.set_visible(false);
        left_pane.append(&empty_list_label);

        let list_box = gtk4::ListBox::new();
        list_box.add_css_class("gekko-list");
        list_box.set_selection_mode(gtk4::SelectionMode::Single);

        let list_scroller = gtk4::ScrolledWindow::builder()
            .hexpand(true)
            .vexpand(true)
            .child(&list_box)
            .build();
        {
            let tx = sender.input_sender().clone();
            list_scroller.connect_edge_reached(move |_, pos| {
                if pos == gtk4::PositionType::Bottom {
                    let _ = tx.send(AppInput::LoadMoreRows);
                }
            });
        }
        left_pane.append(&list_scroller);
        paned.set_start_child(Some(&left_pane));

        // Derecha: ficha de información e historial
        let inspector = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
        inspector.add_css_class("gekko-inspector");
        inspector.set_width_request(340);

        let inspector_header = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
        inspector.append(&inspector_header);

        let stack = gtk4::Stack::new();
        stack.set_vexpand(true);
        stack.set_hexpand(true);

        let switcher = gtk4::StackSwitcher::new();
        switcher.set_stack(Some(&stack));
        switcher.set_halign(gtk4::Align::Start);
        inspector.append(&switcher);

        let inspector_info_box = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
        let info_scroller = gtk4::ScrolledWindow::builder()
            .hexpand(true)
            .vexpand(true)
            .child(&inspector_info_box)
            .build();
        stack.add_titled(&info_scroller, Some("info"), &t!("ui-tab-info"));

        let inspector_history_box = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
        let history_scroller = gtk4::ScrolledWindow::builder()
            .hexpand(true)
            .vexpand(true)
            .child(&inspector_history_box)
            .build();
        stack.add_titled(&history_scroller, Some("history"), &t!("ui-tab-history"));

        inspector.append(&stack);
        paned.set_end_child(Some(&inspector));

        main_vbox.append(&paned);

        // ── 5. Panel de log en vivo desplegable ──────────────────────────────
        let log_revealer = gtk4::Revealer::new();
        log_revealer.set_transition_type(gtk4::RevealerTransitionType::SlideUp);
        log_revealer.set_reveal_child(false);

        let log_frame = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
        log_frame.add_css_class("gekko-log-frame");

        let log_header = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
        let log_title = gtk4::Label::new(Some(&t!("ui-log-title")));
        log_title.add_css_class("gekko-pkg-name");
        log_title.set_hexpand(true);
        log_title.set_halign(gtk4::Align::Start);

        let clear_log_btn = gtk4::Button::with_label(&t!("ui-log-clear"));
        clear_log_btn.add_css_class("gekko-btn");
        {
            let tx = sender.input_sender().clone();
            clear_log_btn.connect_clicked(move |_| {
                let _ = tx.send(AppInput::ClearLog);
            });
        }
        log_header.append(&log_title);
        log_header.append(&clear_log_btn);
        log_frame.append(&log_header);

        let log_buffer = gtk4::TextBuffer::new(None);
        let log_view = gtk4::TextView::with_buffer(&log_buffer);
        log_view.add_css_class("gekko-log");
        log_view.set_editable(false);
        log_view.set_cursor_visible(false);
        log_view.set_monospace(true);
        log_view.set_wrap_mode(gtk4::WrapMode::WordChar);

        let log_scroller = gtk4::ScrolledWindow::builder()
            .hexpand(true)
            .min_content_height(150)
            .max_content_height(220)
            .child(&log_view)
            .build();
        log_frame.append(&log_scroller);
        log_revealer.set_child(Some(&log_frame));
        main_vbox.append(&log_revealer);

        // ── 6. Barra de estado y progreso ────────────────────────────────────
        let statusbar = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
        statusbar.add_css_class("gekko-statusbar");
        statusbar.set_valign(gtk4::Align::Center);

        let spinner = gtk4::Spinner::new();
        spinner.set_visible(false);
        statusbar.append(&spinner);

        let status_texts = gtk4::Box::new(gtk4::Orientation::Vertical, 1);
        status_texts.set_hexpand(true);

        let status_label = gtk4::Label::new(Some(&t!("status-ready")));
        status_label.add_css_class("gekko-pkg-name");
        status_label.set_halign(gtk4::Align::Start);

        let substatus_label = gtk4::Label::new(None);
        substatus_label.add_css_class("gekko-subtitle");
        substatus_label.set_halign(gtk4::Align::Start);
        substatus_label.set_visible(false);

        status_texts.append(&status_label);
        status_texts.append(&substatus_label);
        statusbar.append(&status_texts);

        let progress_bar = gtk4::ProgressBar::new();
        progress_bar.add_css_class("gekko-progress");
        progress_bar.set_width_request(220);
        progress_bar.set_show_text(true);
        progress_bar.set_visible(false);
        statusbar.append(&progress_bar);

        let cancel_btn = gtk4::Button::with_label(&t!("ui-cancel"));
        cancel_btn.add_css_class("gekko-btn-danger");
        cancel_btn.set_visible(false);
        {
            let tx = sender.input_sender().clone();
            cancel_btn.connect_clicked(move |_| {
                let _ = tx.send(AppInput::CancelActiveTask);
            });
        }
        statusbar.append(&cancel_btn);

        let log_toggle = gtk4::ToggleButton::with_label(&t!("ui-log-toggle", count = 0));
        log_toggle.add_css_class("gekko-btn");
        {
            let tx = sender.input_sender().clone();
            log_toggle.connect_toggled(move |btn| {
                let _ = tx.send(AppInput::ToggleLog(btn.is_active()));
            });
        }
        statusbar.append(&log_toggle);

        main_vbox.append(&statusbar);
        root.set_child(Some(&main_vbox));

        let mut model = Self {
            backend,
            config,
            is_mock,
            provider,
            state: UiState::new(theme_mode, palette.source_label),
            mutation_running: false,
            update_url_saving: None,
            update_url_draft: None,
            update_url_error: None,
            log_visible: false,
            search_seq: 0,
            visible_limit: PAGE_SIZE,
            list_rev: 1,
            inspector_rev: 1,
            notices_rev: 1,
            logs_rev: 1,
            filters_rev: 1,
        };

        // Carga inicial del catálogo (instalados + actualizaciones).
        model.spawn_refresh(&sender);

        let widgets = AppWidgets {
            subtitle,
            theme_dropdown,
            upgrade_all_btn,
            refresh_btn,
            search_entry,
            status_all_btn,
            status_installed_btn,
            status_available_btn,
            status_updates_btn,
            gem_chips_box,
            gem_buttons,
            import_appimage_btn,
            notices_box,
            col_pkg_label,
            list_box,
            empty_list_label,
            load_more_row: None,
            rendered_rows: 0,
            inspector_header,
            inspector_stack: stack,
            inspector_switcher: switcher,
            inspector_info_box,
            inspector_history_scroller: history_scroller,
            inspector_history_box,
            spinner,
            status_label,
            substatus_label,
            progress_bar,
            cancel_btn,
            log_toggle,
            log_revealer,
            log_view,
            log_buffer,
            rendered_list_rev: 0,
            rendered_inspector_rev: 0,
            rendered_notices_rev: 0,
            rendered_logs_rev: 0,
            rendered_log_gen: 0,
            rendered_log_count: 0,
            rendered_filters_rev: 0,
        };

        ComponentParts { model, widgets }
    }

    fn update(&mut self, msg: Self::Input, sender: ComponentSender<Self>, root: &Self::Root) {
        match msg {
            AppInput::Refresh => {
                self.spawn_refresh(&sender);
            }
            AppInput::SearchChanged(text) => {
                self.state.search_text = text;
                self.search_seq += 1;
                let seq = self.search_seq;
                let tx = sender.input_sender().clone();
                tokio::spawn(async move {
                    tokio::time::sleep(Duration::from_millis(SEARCH_DEBOUNCE_MS)).await;
                    let _ = tx.send(AppInput::RunSearch(seq));
                });
            }
            AppInput::SearchSubmit(text) => {
                self.state.search_text = text;
                self.search_seq += 1;
                let seq = self.search_seq;
                self.spawn_load_catalog(seq, &sender);
            }
            AppInput::RunSearch(seq) => {
                if seq == self.search_seq {
                    self.spawn_load_catalog(seq, &sender);
                }
            }
            AppInput::SetStatusFilter(filter) => {
                self.filters_rev += 1;
                if self.state.status_filter != filter {
                    self.state.status_filter = filter;
                    self.visible_limit = PAGE_SIZE;
                    self.list_rev += 1;
                }
            }
            AppInput::SetGemFilter(gem) => {
                self.filters_rev += 1;
                if self.state.selected_gem != gem {
                    self.state.selected_gem = gem;
                    self.visible_limit = PAGE_SIZE;
                    self.search_seq += 1;
                    let seq = self.search_seq;
                    self.spawn_load_catalog(seq, &sender);
                }
            }
            AppInput::LoadMoreRows => {
                let total = self.state.filtered_packages().len();
                if self.visible_limit < total {
                    self.visible_limit = (self.visible_limit + PAGE_SIZE).min(total);
                }
            }
            AppInput::SelectPackage(id) => {
                if self
                    .update_url_draft
                    .as_ref()
                    .is_some_and(|(pkg_id, _)| pkg_id != &id)
                {
                    self.update_url_draft = None;
                }
                if self
                    .update_url_error
                    .as_ref()
                    .is_some_and(|(pkg_id, _)| pkg_id != &id)
                {
                    self.update_url_error = None;
                }
                self.state.selected_pkg = Some(id.clone());
                self.state.selected_info = None;
                self.state.selected_history.clear();
                self.inspector_rev += 1;
                self.spawn_load_details(id, &sender);
            }
            AppInput::Install(id) => {
                if self.mutation_running {
                    return;
                }
                self.mutation_running = true;
                self.log_visible = true;
                self.list_rev += 1;
                let backend = self.backend.clone();
                let tx = sender.input_sender().clone();
                tokio::spawn(async move {
                    let unsupported = finish_mutation(backend.install(id).await).await;
                    let _ = tx.send(AppInput::MutationDone(unsupported));
                });
            }
            AppInput::OpenImportAppImage => {
                if self.mutation_running {
                    return;
                }
                let dialog = build_appimage_file_dialog();
                let tx = sender.input_sender().clone();
                dialog.open(Some(root), gtk4::gio::Cancellable::NONE, move |res| {
                    if let Ok(file) = res
                        && let Some(path) = file.path()
                    {
                        let _ = tx.send(AppInput::InstallFile {
                            gem: GemId::AppImage,
                            path,
                        });
                    }
                });
            }
            AppInput::InstallFile { gem, path } => {
                if self.mutation_running {
                    return;
                }
                self.mutation_running = true;
                self.log_visible = true;
                self.list_rev += 1;
                let backend = self.backend.clone();
                let tx = sender.input_sender().clone();
                tokio::spawn(async move {
                    let unsupported = finish_mutation(backend.install_file(gem, path).await).await;
                    let _ = tx.send(AppInput::MutationDone(unsupported));
                });
            }
            AppInput::OpenUpgradeAppImageFile(id) => {
                if self.mutation_running {
                    return;
                }
                let dialog = build_appimage_file_dialog();
                dialog.set_title(&t!("ui-btn-upgrade-from-file"));
                let tx = sender.input_sender().clone();
                dialog.open(Some(root), gtk4::gio::Cancellable::NONE, move |res| {
                    if let Ok(file) = res
                        && let Some(path) = file.path()
                    {
                        let _ = tx.send(AppInput::UpgradeFromFile { id, path });
                    }
                });
            }
            AppInput::UpgradeFromFile { id, path } => {
                if self.mutation_running {
                    return;
                }
                self.mutation_running = true;
                self.log_visible = true;
                self.list_rev += 1;
                self.inspector_rev += 1;
                let backend = self.backend.clone();
                let tx = sender.input_sender().clone();
                tokio::spawn(async move {
                    let unsupported =
                        finish_mutation(backend.upgrade_from_file(id, path).await).await;
                    let _ = tx.send(AppInput::MutationDone(unsupported));
                });
            }
            AppInput::Uninstall(id) => {
                if self.mutation_running {
                    return;
                }
                self.mutation_running = true;
                self.log_visible = true;
                self.list_rev += 1;
                let backend = self.backend.clone();
                let tx = sender.input_sender().clone();
                tokio::spawn(async move {
                    let unsupported = finish_mutation(backend.uninstall(id).await).await;
                    let _ = tx.send(AppInput::MutationDone(unsupported));
                });
            }
            AppInput::Upgrade(ids) => {
                if self.mutation_running || ids.is_empty() {
                    return;
                }
                self.mutation_running = true;
                self.log_visible = true;
                self.list_rev += 1;
                let backend = self.backend.clone();
                let tx = sender.input_sender().clone();
                tokio::spawn(async move {
                    let unsupported = finish_mutation(backend.upgrade(ids).await).await;
                    let _ = tx.send(AppInput::MutationDone(unsupported));
                });
            }
            AppInput::UpgradeAll => {
                let ids = self.state.update_package_ids();
                if !ids.is_empty() {
                    let _ = sender.input_sender().send(AppInput::Upgrade(ids));
                }
            }
            AppInput::Downgrade { id, version } => {
                if self.mutation_running {
                    return;
                }
                self.mutation_running = true;
                self.log_visible = true;
                self.list_rev += 1;
                self.inspector_rev += 1;
                let backend = self.backend.clone();
                let tx = sender.input_sender().clone();
                tokio::spawn(async move {
                    let unsupported = finish_mutation(backend.downgrade(id, version).await).await;
                    let _ = tx.send(AppInput::MutationDone(unsupported));
                });
            }
            AppInput::SetIgnoreUpdates { id, ignore } => {
                let backend = self.backend.clone();
                let tx = sender.input_sender().clone();
                tokio::spawn(async move {
                    let result = backend.set_ignore_updates(&id, ignore).await;
                    let _ = tx.send(AppInput::IgnoreUpdatesDone { id, ignore, result });
                });
            }
            AppInput::IgnoreUpdatesDone { id, ignore, result } => match result {
                Ok(()) => {
                    if let Some(pkg) = self.state.packages.iter_mut().find(|p| p.id == id) {
                        pkg.ignored_updates = ignore;
                    }
                    self.list_rev += 1;
                    self.inspector_rev += 1;
                    self.spawn_refresh(&sender);
                }
                Err(Error::Unsupported(reason)) => {
                    self.state
                        .push_notice(MessageLevel::Warning, t!("ui-ignore-updates"), reason);
                    self.notices_rev += 1;
                    self.logs_rev += 1;
                    self.inspector_rev += 1;
                }
                Err(err) => {
                    self.state.push_notice(
                        MessageLevel::Error,
                        t!("notice-error-title"),
                        err.to_string(),
                    );
                    self.notices_rev += 1;
                    self.logs_rev += 1;
                    self.inspector_rev += 1;
                }
            },
            AppInput::SetUpdateUrl { id, url } => {
                if self.update_url_saving.is_some() {
                    return;
                }
                let normalized = url.map(|u| u.trim().to_owned()).filter(|u| !u.is_empty());
                let cleared = normalized.is_none();
                self.update_url_saving = Some(id.clone());
                self.update_url_error = None;
                if let Some(ref text) = normalized {
                    self.update_url_draft = Some((id.clone(), text.clone()));
                }
                self.inspector_rev += 1;
                let backend = self.backend.clone();
                let tx = sender.input_sender().clone();
                tokio::spawn(async move {
                    let result = backend.set_update_url(&id, normalized).await;
                    if result.is_ok() {
                        let _ = gekko_helper::tray::request_recheck().await;
                    }
                    let _ = tx.send(AppInput::UpdateUrlDone {
                        id,
                        cleared,
                        result,
                    });
                });
            }
            AppInput::UpdateUrlDone {
                id,
                cleared,
                result,
            } => {
                if self.update_url_saving.as_ref() == Some(&id) {
                    self.update_url_saving = None;
                }
                match result {
                    Ok(()) => {
                        self.update_url_error = None;
                        if cleared {
                            self.update_url_draft = Some((id.clone(), String::new()));
                        }
                        if self.state.selected_pkg.as_ref() == Some(&id) {
                            self.spawn_load_details(id, &sender);
                        }
                        self.spawn_refresh(&sender);
                        self.inspector_rev += 1;
                    }
                    Err(err) => {
                        self.update_url_error = Some((id, err.to_string()));
                        self.inspector_rev += 1;
                    }
                }
            }
            AppInput::CancelActiveTask => {
                if let Some(task_id) = self.state.current_task_id()
                    && self.backend.cancel(task_id)
                {
                    self.state
                        .push_log(t!("log-cancel-requested", task = task_id.0));
                    self.logs_rev += 1;
                }
            }
            AppInput::OpenSettings => {
                let cfg = Config::load_or_default();
                self.config = cfg.clone();
                show_settings_dialog(root, cfg, sender);
            }
            AppInput::SaveSettings(new_config) => {
                let rebuild_gems = gems_changed(&self.config, &new_config);
                let locale_changed = self.config.locale != new_config.locale;
                let tray_changed = rebuild_gems || self.config.updates != new_config.updates;
                if let Err(err) = new_config.save() {
                    self.state.push_notice(
                        MessageLevel::Error,
                        t!("settings-save-error-title"),
                        err.to_string(),
                    );
                    self.notices_rev += 1;
                    self.logs_rev += 1;
                    return;
                }

                self.config = new_config;
                let next_theme = ThemeMode::from_config_str(self.config.ui.theme.as_deref());
                self.state.theme_mode = next_theme;
                let palette = apply_theme(&self.provider, next_theme);
                self.state.theme_source = palette.source_label;

                let notice_body = match (locale_changed, tray_changed) {
                    (true, true) => t!("settings-saved-restart-both"),
                    (true, false) => t!("settings-saved-restart-app"),
                    (false, true) => t!("settings-saved-restart-tray"),
                    (false, false) => t!("settings-saved-body"),
                };
                self.state
                    .push_notice(MessageLevel::Info, t!("settings-saved-title"), notice_body);
                self.notices_rev += 1;
                self.logs_rev += 1;

                if rebuild_gems {
                    if self.is_mock {
                        self.spawn_refresh(&sender);
                    } else {
                        let tx = sender.input_sender().clone();
                        tokio::spawn(async move {
                            let res = gekko_gems::backend()
                                .await
                                .map(RebuiltBackend)
                                .map_err(|err| err.to_string());
                            let _ = tx.send(AppInput::BackendRebuilt(res));
                        });
                    }
                }
            }
            AppInput::BackendRebuilt(result) => match result {
                Ok(RebuiltBackend(new_backend)) => {
                    self.backend = new_backend;
                    spawn_backend_listener(&self.backend, &sender);
                    let active_gems = self.backend.gem_ids();
                    if self
                        .state
                        .selected_gem
                        .is_some_and(|gem| !active_gems.contains(&gem))
                    {
                        self.state.selected_gem = None;
                    }
                    self.filters_rev += 1;
                    self.list_rev += 1;
                    self.spawn_refresh(&sender);
                }
                Err(err) => {
                    self.state.push_notice(
                        MessageLevel::Warning,
                        t!("settings-backend-reload-warning"),
                        err,
                    );
                    self.notices_rev += 1;
                    self.logs_rev += 1;
                }
            },
            AppInput::SetTheme(mode) => {
                if self.state.theme_mode == mode {
                    return;
                }
                self.state.theme_mode = mode;
                self.config.ui.theme = Some(mode.as_config_str().to_owned());
                let palette = apply_theme(&self.provider, mode);
                self.state.theme_source = palette.source_label;
            }
            AppInput::ReloadTheme => {
                let palette = apply_theme(&self.provider, self.state.theme_mode);
                self.state.theme_source = palette.source_label;
            }
            AppInput::DismissNotice(id) => {
                self.state.dismiss_notice(id);
                self.notices_rev += 1;
            }
            AppInput::ToggleLog(visible) => {
                self.log_visible = visible;
            }
            AppInput::ClearLog => {
                self.state.clear_logs();
                self.logs_rev += 1;
            }
            AppInput::SearchLoaded { seq, result } => {
                if seq != self.search_seq {
                    return;
                }
                self.state.set_search_result(result);
                self.visible_limit = PAGE_SIZE;
                self.list_rev += 1;
                if let Some(id) = self.state.selected_pkg.clone() {
                    self.spawn_load_details(id, &sender);
                } else if let Some(first) = self.state.filtered_packages().first() {
                    let id = first.id.clone();
                    self.state.selected_pkg = Some(id.clone());
                    self.spawn_load_details(id, &sender);
                }
                self.inspector_rev += 1;
            }
            AppInput::UpdatesLoaded(updates) => {
                let changed = self.state.set_updates(updates);
                self.filters_rev += 1;
                if changed {
                    self.list_rev += 1;
                }
            }
            AppInput::DetailsLoaded { id, info, history } => {
                if self.state.selected_pkg.as_ref() == Some(&id) {
                    let saving_this = self.update_url_saving.as_ref() == Some(&id);
                    let has_error_this = self
                        .update_url_error
                        .as_ref()
                        .is_some_and(|(err_id, _)| err_id == &id);
                    if !saving_this
                        && !has_error_this
                        && self
                            .update_url_draft
                            .as_ref()
                            .is_some_and(|(d_id, _)| d_id == &id)
                    {
                        self.update_url_draft = None;
                    }
                    self.state.selected_info = info;
                    self.state.selected_history = history;
                    self.inspector_rev += 1;
                }
            }
            AppInput::MutationDone(unsupported) => {
                self.mutation_running = false;
                invalidate_icon_cache();
                if let Some(reason) = unsupported {
                    self.state
                        .record_unsupported_warning(t!("notice-warning-title"), &reason);
                    self.notices_rev += 1;
                    self.logs_rev += 1;
                }
                self.list_rev += 1;
                self.inspector_rev += 1;
                self.spawn_refresh(&sender);
            }
            AppInput::BackendEvent(event) => {
                self.state.apply_event(&event);
                match event {
                    Event::TaskStarted { .. } | Event::Log { .. } | Event::TaskFinished { .. } => {
                        self.logs_rev += 1;
                    }
                    Event::Message { .. } => {
                        self.logs_rev += 1;
                        self.notices_rev += 1;
                    }
                    Event::Confirm(req) => {
                        self.logs_rev += 1;
                        show_confirm_dialog(root, req, self.backend.clone());
                    }
                    Event::Status { .. } | Event::Substatus { .. } | Event::Progress { .. } => {}
                }
            }
        }
    }

    fn update_view(&self, widgets: &mut Self::Widgets, sender: ComponentSender<Self>) {
        let mode = self.mode_badge();
        widgets.subtitle.set_text(&t!(
            "ui-header-subtitle",
            theme = self.state.theme_source.as_str(),
            mode = mode.as_str()
        ));
        let theme_idx = self.state.theme_mode.to_index();
        if widgets.theme_dropdown.selected() != theme_idx {
            widgets.theme_dropdown.set_selected(theme_idx);
        }

        let update_count = self.state.updates.len();
        widgets
            .upgrade_all_btn
            .set_label(&t!("ui-upgrade-all", count = update_count));
        widgets
            .upgrade_all_btn
            .set_sensitive(update_count > 0 && !self.mutation_running);
        widgets.refresh_btn.set_sensitive(!self.mutation_running);
        widgets
            .import_appimage_btn
            .set_visible(self.is_mock || self.backend.gem_ids().contains(&GemId::AppImage));
        widgets
            .import_appimage_btn
            .set_sensitive(!self.mutation_running);

        // Filtros
        if widgets.rendered_filters_rev != self.filters_rev {
            widgets.rendered_filters_rev = self.filters_rev;
            set_toggle_silent(
                &widgets.status_all_btn,
                self.state.status_filter == StatusFilter::All,
            );
            set_toggle_silent(
                &widgets.status_installed_btn,
                self.state.status_filter == StatusFilter::Installed,
            );
            set_toggle_silent(
                &widgets.status_available_btn,
                self.state.status_filter == StatusFilter::Available,
            );
            widgets
                .status_updates_btn
                .set_label(&t!("filter-updates-count", count = update_count));
            set_toggle_silent(
                &widgets.status_updates_btn,
                self.state.status_filter == StatusFilter::Updates,
            );

            let active_gems = self.backend.gem_ids();
            let current_chip_gems: Vec<GemId> = widgets
                .gem_buttons
                .iter()
                .filter_map(|(gem, _)| *gem)
                .collect();
            if current_chip_gems != active_gems {
                clear_box(&widgets.gem_chips_box);
                widgets.gem_buttons.clear();
                let all_gems_label = t!("filter-gem-all");
                let all_btn = make_gem_chip(
                    None,
                    &all_gems_label,
                    self.state.selected_gem.is_none(),
                    &sender,
                );
                widgets.gem_chips_box.append(&all_btn);
                widgets.gem_buttons.push((None, all_btn));
                for gem in &active_gems {
                    let btn = make_gem_chip(
                        Some(*gem),
                        gem_display_name(*gem),
                        self.state.selected_gem == Some(*gem),
                        &sender,
                    );
                    widgets.gem_chips_box.append(&btn);
                    widgets.gem_buttons.push((Some(*gem), btn));
                }
            }

            for (gem, btn) in &widgets.gem_buttons {
                set_toggle_silent(btn, *gem == self.state.selected_gem);
            }
            let placeholder = search_placeholder_text(self.is_mock, self.state.selected_gem);
            widgets
                .search_entry
                .set_placeholder_text(Some(&placeholder));
        }

        // Avisos (`Event::Message`)
        if widgets.rendered_notices_rev != self.notices_rev {
            widgets.rendered_notices_rev = self.notices_rev;
            clear_box(&widgets.notices_box);
            widgets
                .notices_box
                .set_visible(!self.state.notices.is_empty());

            for notice in &self.state.notices {
                let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
                let css_class = match notice.level {
                    MessageLevel::Info => "gekko-banner-info",
                    MessageLevel::Warning => "gekko-banner-warning",
                    MessageLevel::Error => "gekko-banner-error",
                };
                row.add_css_class(css_class);
                row.set_valign(gtk4::Align::Center);

                let text_box = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
                text_box.set_hexpand(true);

                let t = gtk4::Label::new(Some(&notice.title));
                t.add_css_class("gekko-pkg-name");
                t.set_halign(gtk4::Align::Start);

                let b = gtk4::Label::new(Some(&notice.body));
                b.set_halign(gtk4::Align::Start);
                b.set_wrap(true);
                b.set_xalign(0.0);

                text_box.append(&t);
                text_box.append(&b);
                row.append(&text_box);

                let dismiss = gtk4::Button::with_label("×");
                dismiss.add_css_class("gekko-btn");
                let notice_id = notice.id;
                let tx = sender.input_sender().clone();
                dismiss.connect_clicked(move |_| {
                    let _ = tx.send(AppInput::DismissNotice(notice_id));
                });
                row.append(&dismiss);
                widgets.notices_box.append(&row);
            }
        }

        // Tabla de paquetes (paginada por lotes de PAGE_SIZE para ~1000+ paquetes sin congelar GTK4)
        let filtered = self.state.filtered_packages();
        let total = filtered.len();
        let target = total.min(self.visible_limit);

        if widgets.rendered_list_rev != self.list_rev {
            widgets.rendered_list_rev = self.list_rev;
            clear_list_box(&widgets.list_box);
            widgets.rendered_rows = 0;
            widgets.load_more_row = None;
            let empty_msg = if self.state.selected_gem == Some(GemId::Github) {
                t!("ui-empty-github")
            } else {
                t!("ui-empty-default")
            };
            widgets.empty_list_label.set_text(&empty_msg);
            widgets.empty_list_label.set_visible(filtered.is_empty());
        }

        if widgets.rendered_rows < target {
            if let Some(footer) = widgets.load_more_row.take() {
                widgets.list_box.remove(&footer);
            }
            let duplicate_names = self.state.duplicate_package_names();
            for pkg in &filtered[widgets.rendered_rows..target] {
                let duplicate = duplicate_names.contains(&pkg.id.name);
                let row = build_package_row(pkg, duplicate, self.mutation_running, Some(&sender));
                let is_selected = self.state.selected_pkg.as_ref() == Some(&pkg.id);
                widgets.list_box.append(&row);
                if is_selected {
                    widgets.list_box.select_row(Some(&row));
                }
            }
            widgets.rendered_rows = target;

            if widgets.rendered_rows < total {
                let footer = build_load_more_row(widgets.rendered_rows, total, &sender);
                widgets.list_box.append(&footer);
                widgets.load_more_row = Some(footer);
            }
        }

        if total == 0 {
            widgets
                .col_pkg_label
                .set_text(&t!("ui-col-package-count", count = 0));
        } else if widgets.rendered_rows < total {
            widgets.col_pkg_label.set_text(&t!(
                "ui-col-package-paged",
                shown = widgets.rendered_rows,
                total = total
            ));
        } else {
            widgets
                .col_pkg_label
                .set_text(&t!("ui-col-package-count", count = total));
        }

        // Ficha de información e historial
        if widgets.rendered_inspector_rev != self.inspector_rev {
            widgets.rendered_inspector_rev = self.inspector_rev;
            let selected_pkg = self.state.selected_package();
            let selected_id = selected_pkg.map(|p| &p.id);
            let view = InspectorView {
                pkg: selected_pkg,
                info: self.state.selected_info.as_ref(),
                history: &self.state.selected_history,
                busy: self.mutation_running,
                url_saving: selected_id
                    .is_some_and(|id| self.update_url_saving.as_ref() == Some(id)),
                url_draft: selected_id.and_then(|id| {
                    self.update_url_draft
                        .as_ref()
                        .filter(|(pkg_id, _)| pkg_id == id)
                        .map(|(_, text)| text.as_str())
                }),
                url_error: selected_id.and_then(|id| {
                    self.update_url_error
                        .as_ref()
                        .filter(|(pkg_id, _)| pkg_id == id)
                        .map(|(_, msg)| msg.as_str())
                }),
            };
            render_inspector(widgets, &view, &sender);
        }

        // Barra de estado y progreso
        let task_active = self.state.current_task_id().is_some();
        widgets.spinner.set_visible(task_active);
        widgets.cancel_btn.set_visible(task_active);
        widgets.cancel_btn.set_sensitive(task_active);
        if task_active {
            widgets.spinner.start();
        } else {
            widgets.spinner.stop();
        }
        widgets.status_label.set_text(&self.state.status_text);
        widgets
            .substatus_label
            .set_visible(!self.state.substatus_text.is_empty());
        widgets.substatus_label.set_text(&self.state.substatus_text);

        if let Some(percent) = self.state.progress {
            widgets.progress_bar.set_visible(true);
            widgets
                .progress_bar
                .set_fraction(f64::from(percent) / 100.0);
            widgets.progress_bar.set_text(Some(&format!("{percent}%")));
        } else if task_active {
            widgets.progress_bar.set_visible(true);
            widgets.progress_bar.pulse();
            let lower = self.state.status_text.to_ascii_lowercase();
            let text = if lower.contains("compilando") || lower.contains("building") {
                t!("status-building")
            } else {
                t!("status-working")
            };
            widgets.progress_bar.set_text(Some(&text));
        } else {
            widgets.progress_bar.set_visible(false);
        }

        // Log en vivo (inserción incremental O(1) para soportar ráfagas largas de makepkg)
        widgets
            .log_toggle
            .set_label(&t!("ui-log-toggle", count = self.state.logs.len()));
        set_toggle_silent(&widgets.log_toggle, self.log_visible);
        widgets.log_revealer.set_reveal_child(self.log_visible);

        if widgets.rendered_logs_rev != self.logs_rev {
            widgets.rendered_logs_rev = self.logs_rev;
            if widgets.rendered_log_gen != self.state.log_generation
                || widgets.rendered_log_count > self.state.logs.len()
            {
                widgets.rendered_log_gen = self.state.log_generation;
                let text = self.state.logs.join("\n");
                widgets.log_buffer.set_text(&text);
                widgets.rendered_log_count = self.state.logs.len();
            } else if widgets.rendered_log_count < self.state.logs.len() {
                let mut end_iter = widgets.log_buffer.end_iter();
                let mut chunk = String::new();
                for (offset, line) in self.state.logs[widgets.rendered_log_count..]
                    .iter()
                    .enumerate()
                {
                    if widgets.rendered_log_count > 0 || offset > 0 {
                        chunk.push('\n');
                    }
                    chunk.push_str(line);
                }
                widgets.log_buffer.insert(&mut end_iter, &chunk);
                widgets.rendered_log_count = self.state.logs.len();
            }
            let mut end_iter = widgets.log_buffer.end_iter();
            widgets
                .log_view
                .scroll_to_iter(&mut end_iter, 0.0, false, 0.0, 1.0);
        }
    }
}

/// Construye una fila de paquete para `gtk4::ListBox` (también reutilizable en `--self-test`).
pub fn build_package_row(
    pkg: &Package,
    is_duplicate_name: bool,
    busy: bool,
    sender: Option<&ComponentSender<GekkoApp>>,
) -> gtk4::ListBoxRow {
    let row = gtk4::ListBoxRow::new();
    let hbox = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    hbox.set_valign(gtk4::Align::Center);
    let from_aur = is_aur_package(pkg);

    // Icono del paquete (archivo en segundo plano, nombre del tema o genérico de la fuente)
    let icon_img = build_package_icon(pkg, 32);
    hbox.append(&icon_img);

    // Columna 1: Nombre, resumen e id técnico
    let info_col = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
    info_col.set_hexpand(true);

    let name_line = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    let name_lbl = gtk4::Label::new(Some(&pkg.display_name));
    name_lbl.add_css_class("gekko-pkg-name");
    name_lbl.set_halign(gtk4::Align::Start);
    name_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    name_line.append(&name_lbl);

    if let Some(short_id) = short_technical_id(pkg) {
        let tech_lbl = gtk4::Label::new(Some(&short_id));
        tech_lbl.add_css_class("gekko-pkg-id");
        tech_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        name_line.append(&tech_lbl);
    }

    if from_aur {
        let aur_hint = gtk4::Label::new(Some(&t!("ui-row-aur-hint")));
        aur_hint.add_css_class("gekko-badge");
        aur_hint.add_css_class("gekko-badge-aur");
        name_line.append(&aur_hint);
    } else if is_duplicate_name && pkg.id.gem == GemId::Arch {
        let repo_hint = gtk4::Label::new(Some(&t!(
            "ui-row-repo-hint",
            origin = pkg.id.origin.as_str()
        )));
        repo_hint.add_css_class("gekko-badge");
        repo_hint.add_css_class("gekko-badge-arch");
        name_line.append(&repo_hint);
    }
    info_col.append(&name_line);

    if let Some(summary) = &pkg.summary {
        let sum_lbl = gtk4::Label::new(Some(summary));
        sum_lbl.add_css_class("gekko-pkg-summary");
        sum_lbl.set_halign(gtk4::Align::Start);
        sum_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        info_col.append(&sum_lbl);
    }
    hbox.append(&info_col);

    // Columna 2: Gem + Origen (diferenciando claramente repositorios vs AUR y AppImage importada)
    let gem_col = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);
    gem_col.set_width_request(175);
    let gem_label = gem_display_name(pkg.id.gem);
    let gem_badge = gtk4::Label::new(Some(gem_label));
    gem_badge.add_css_class("gekko-badge");
    match pkg.id.gem {
        GemId::Arch => gem_badge.add_css_class("gekko-badge-arch"),
        GemId::Flatpak => gem_badge.add_css_class("gekko-badge-flatpak"),
        _ => {}
    }
    gem_col.append(&gem_badge);

    let origin_text = origin_badge_text(&pkg.id);
    if !origin_text.eq_ignore_ascii_case(gem_label) {
        let origin_badge = gtk4::Label::new(Some(&origin_text));
        origin_badge.add_css_class("gekko-badge");
        if from_aur {
            origin_badge.add_css_class("gekko-badge-aur");
            let tip = t!("ui-tooltip-aur");
            origin_badge.set_tooltip_text(Some(&tip));
        } else if is_imported_appimage(&pkg.id) {
            origin_badge.add_css_class("gekko-badge-imported");
            let tip = t!("ui-tooltip-imported");
            origin_badge.set_tooltip_text(Some(&tip));
        } else if is_appimagehub_package(&pkg.id) {
            origin_badge.add_css_class("gekko-badge-arch");
        } else if pkg.id.gem == GemId::Flatpak {
            origin_badge.add_css_class("gekko-badge-flatpak");
            origin_badge.set_tooltip_text(Some(&pkg.id.origin));
        } else if pkg.id.gem == GemId::Arch && pkg.id.origin != "local" {
            origin_badge.add_css_class("gekko-badge-arch");
            let tip = t!("ui-tooltip-arch-repo");
            origin_badge.set_tooltip_text(Some(&tip));
        }
        gem_col.append(&origin_badge);
    }
    hbox.append(&gem_col);

    // Columna 3: Tipo
    let kind_text = kind_label(pkg.kind);
    let kind_lbl = gtk4::Label::new(Some(&kind_text));
    kind_lbl.add_css_class("gekko-pkg-id");
    kind_lbl.set_width_chars(10);
    kind_lbl.set_halign(gtk4::Align::Start);
    hbox.append(&kind_lbl);

    // Columna 4: Versión / Estado
    let ver_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);
    ver_box.set_width_request(165);
    if pkg.has_update() {
        let text = format!(
            "{} → {}",
            pkg.installed_version.as_deref().unwrap_or("-"),
            pkg.latest_version.as_deref().unwrap_or("-")
        );
        let badge = gtk4::Label::new(Some(&text));
        badge.add_css_class("gekko-badge");
        badge.add_css_class("gekko-badge-update");
        badge.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        badge.set_tooltip_text(Some(&text));
        ver_box.append(&badge);
    } else if let Some(installed) = &pkg.installed_version {
        let badge = gtk4::Label::new(Some(installed));
        badge.add_css_class("gekko-badge");
        badge.add_css_class("gekko-badge-installed");
        badge.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        badge.set_tooltip_text(Some(installed));
        ver_box.append(&badge);
        if pkg.ignored_updates {
            let ign = gtk4::Label::new(Some(&t!("ui-badge-ignored")));
            ign.add_css_class("gekko-badge");
            ign.add_css_class("gekko-badge-ignored");
            ver_box.append(&ign);
        }
    } else {
        let avail = gtk4::Label::new(Some(pkg.latest_version.as_deref().unwrap_or("-")));
        avail.add_css_class("gekko-pkg-summary");
        avail.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        ver_box.append(&avail);
    }
    hbox.append(&ver_box);

    // Columna 5: Botones de acción
    let actions = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    actions.set_halign(gtk4::Align::End);
    actions.set_width_request(160);

    let info_btn = gtk4::Button::with_label(&t!("ui-btn-info"));
    info_btn.add_css_class("gekko-btn");
    if let Some(s) = sender {
        let id = pkg.id.clone();
        let tx = s.input_sender().clone();
        info_btn.connect_clicked(move |_| {
            let _ = tx.send(AppInput::SelectPackage(id.clone()));
        });
    }
    actions.append(&info_btn);

    if pkg.has_update() {
        let upd_btn = gtk4::Button::with_label(&t!("ui-btn-upgrade"));
        upd_btn.add_css_class("gekko-btn-primary");
        upd_btn.set_sensitive(!busy);
        if let Some(s) = sender {
            let id = pkg.id.clone();
            let tx = s.input_sender().clone();
            upd_btn.connect_clicked(move |_| {
                let _ = tx.send(AppInput::Upgrade(vec![id.clone()]));
            });
        }
        actions.append(&upd_btn);
    } else if pkg.is_installed() {
        let rm_btn = gtk4::Button::with_label(&t!("ui-btn-uninstall"));
        rm_btn.add_css_class("gekko-btn-danger");
        rm_btn.set_sensitive(!busy);
        if let Some(s) = sender {
            let id = pkg.id.clone();
            let tx = s.input_sender().clone();
            rm_btn.connect_clicked(move |_| {
                let _ = tx.send(AppInput::Uninstall(id.clone()));
            });
        }
        actions.append(&rm_btn);
    } else {
        let inst_label = if from_aur {
            t!("ui-btn-install-aur")
        } else {
            t!("ui-btn-install")
        };
        let inst_btn = gtk4::Button::with_label(&inst_label);
        inst_btn.add_css_class("gekko-btn-primary");
        inst_btn.set_sensitive(!busy);
        if let Some(s) = sender {
            let id = pkg.id.clone();
            let tx = s.input_sender().clone();
            inst_btn.connect_clicked(move |_| {
                let _ = tx.send(AppInput::Install(id.clone()));
            });
        }
        actions.append(&inst_btn);
    }

    hbox.append(&actions);
    row.set_child(Some(&hbox));

    // Clic sobre la fila abre la ficha de información e historial.
    if let Some(s) = sender {
        let click = gtk4::GestureClick::new();
        let id = pkg.id.clone();
        let tx = s.input_sender().clone();
        click.connect_pressed(move |_, _, _, _| {
            let _ = tx.send(AppInput::SelectPackage(id.clone()));
        });
        row.add_controller(click);
    }

    row
}

fn build_load_more_row(
    shown: usize,
    total: usize,
    sender: &ComponentSender<GekkoApp>,
) -> gtk4::ListBoxRow {
    let row = gtk4::ListBoxRow::new();
    row.set_selectable(false);
    row.set_activatable(false);

    let btn = gtk4::Button::with_label(&t!("ui-load-more", shown = shown, total = total));
    btn.add_css_class("gekko-btn");
    btn.set_halign(gtk4::Align::Center);
    btn.set_margin_top(6);
    btn.set_margin_bottom(6);
    let tx = sender.input_sender().clone();
    btn.connect_clicked(move |_| {
        let _ = tx.send(AppInput::LoadMoreRows);
    });
    row.set_child(Some(&btn));
    row
}

struct InspectorView<'a> {
    pkg: Option<&'a Package>,
    info: Option<&'a PackageInfo>,
    history: &'a [HistoryEntry],
    busy: bool,
    url_saving: bool,
    url_draft: Option<&'a str>,
    url_error: Option<&'a str>,
}

fn render_inspector(
    widgets: &AppWidgets,
    view: &InspectorView<'_>,
    sender: &ComponentSender<GekkoApp>,
) {
    let InspectorView {
        pkg,
        info,
        history,
        busy,
        url_saving,
        url_draft,
        url_error,
    } = *view;
    clear_box(&widgets.inspector_header);
    clear_box(&widgets.inspector_info_box);
    clear_box(&widgets.inspector_history_box);

    let Some(pkg) = pkg else {
        widgets.inspector_history_scroller.set_visible(true);
        widgets.inspector_switcher.set_visible(true);
        let placeholder = gtk4::Label::new(Some(&t!("ui-inspector-placeholder")));
        placeholder.add_css_class("gekko-pkg-summary");
        placeholder.set_wrap(true);
        placeholder.set_margin_top(20);
        widgets.inspector_info_box.append(&placeholder);
        return;
    };

    let show_history = supports_package_history(pkg.id.gem);
    widgets.inspector_history_scroller.set_visible(show_history);
    widgets.inspector_switcher.set_visible(show_history);
    if !show_history {
        widgets.inspector_stack.set_visible_child_name("info");
    }

    // Cabecera de la ficha (icono 48 px + nombre + id/origen)
    let header_top = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    header_top.set_valign(gtk4::Align::Center);

    let inspector_icon = build_package_icon(pkg, 48);
    header_top.append(&inspector_icon);

    let title_col = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
    title_col.set_hexpand(true);

    let title = gtk4::Label::new(Some(&pkg.display_name));
    title.add_css_class("gekko-title");
    title.set_halign(gtk4::Align::Start);
    title.set_wrap(true);
    title_col.append(&title);

    let id_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    let id_text = if pkg.id.gem == GemId::Flatpak {
        short_technical_id(pkg).unwrap_or_else(|| pkg.id.name.clone())
    } else {
        pkg.id.to_string()
    };
    let id_lbl = gtk4::Label::new(Some(&id_text));
    id_lbl.add_css_class("gekko-pkg-id");
    id_lbl.set_halign(gtk4::Align::Start);
    id_lbl.set_selectable(true);
    id_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    id_row.append(&id_lbl);

    let origin_chip = gtk4::Label::new(Some(&origin_badge_text(&pkg.id)));
    origin_chip.add_css_class("gekko-badge");
    if is_aur_package(pkg) {
        origin_chip.add_css_class("gekko-badge-aur");
    } else if is_imported_appimage(&pkg.id) {
        origin_chip.add_css_class("gekko-badge-imported");
    } else if is_appimagehub_package(&pkg.id) {
        origin_chip.add_css_class("gekko-badge-arch");
    } else if pkg.id.gem == GemId::Flatpak {
        origin_chip.add_css_class("gekko-badge-flatpak");
    } else if pkg.id.gem == GemId::Arch && pkg.id.origin != "local" {
        origin_chip.add_css_class("gekko-badge-arch");
    }
    id_row.append(&origin_chip);
    title_col.append(&id_row);
    header_top.append(&title_col);
    widgets.inspector_header.append(&header_top);

    let action_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    if pkg.is_installed() {
        if pkg.has_update() {
            let upd = gtk4::Button::with_label(&t!("ui-btn-upgrade"));
            upd.add_css_class("gekko-btn-primary");
            upd.set_sensitive(!busy);
            let id = pkg.id.clone();
            let tx = sender.input_sender().clone();
            upd.connect_clicked(move |_| {
                let _ = tx.send(AppInput::Upgrade(vec![id.clone()]));
            });
            action_row.append(&upd);
        }
        if supports_upgrade_from_file(pkg) {
            let upd_file = gtk4::Button::with_label(&t!("ui-btn-upgrade-from-file"));
            upd_file.add_css_class("gekko-btn");
            upd_file.set_sensitive(!busy);
            let id = pkg.id.clone();
            let tx = sender.input_sender().clone();
            upd_file.connect_clicked(move |_| {
                let _ = tx.send(AppInput::OpenUpgradeAppImageFile(id.clone()));
            });
            action_row.append(&upd_file);
        }
        let rm = gtk4::Button::with_label(&t!("ui-btn-uninstall"));
        rm.add_css_class("gekko-btn-danger");
        rm.set_sensitive(!busy);
        let id = pkg.id.clone();
        let tx = sender.input_sender().clone();
        rm.connect_clicked(move |_| {
            let _ = tx.send(AppInput::Uninstall(id.clone()));
        });
        action_row.append(&rm);
    } else {
        let inst_label = if is_aur_package(pkg) {
            t!("ui-btn-install-aur")
        } else {
            t!("ui-btn-install")
        };
        let inst = gtk4::Button::with_label(&inst_label);
        inst.add_css_class("gekko-btn-primary");
        inst.set_sensitive(!busy);
        let id = pkg.id.clone();
        let tx = sender.input_sender().clone();
        inst.connect_clicked(move |_| {
            let _ = tx.send(AppInput::Install(id.clone()));
        });
        action_row.append(&inst);
    }
    widgets.inspector_header.append(&action_row);

    if pkg.is_installed() {
        let ignore_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
        ignore_row.add_css_class("gekko-card");
        ignore_row.set_valign(gtk4::Align::Center);

        let ignore_lbl = gtk4::Label::new(Some(&t!("ui-ignore-updates")));
        ignore_lbl.add_css_class("gekko-pkg-name");
        ignore_lbl.set_halign(gtk4::Align::Start);
        ignore_lbl.set_hexpand(true);

        let ignore_switch = gtk4::Switch::new();
        ignore_switch.set_active(pkg.ignored_updates);
        ignore_switch.set_sensitive(!busy);
        ignore_switch.set_valign(gtk4::Align::Center);
        {
            let id = pkg.id.clone();
            let tx = sender.input_sender().clone();
            ignore_switch.connect_state_set(move |_, active| {
                let _ = tx.send(AppInput::SetIgnoreUpdates {
                    id: id.clone(),
                    ignore: active,
                });
                gtk4::glib::Propagation::Proceed
            });
        }

        ignore_row.append(&ignore_lbl);
        ignore_row.append(&ignore_switch);
        widgets.inspector_header.append(&ignore_row);
    }

    // Pestaña Información
    if let Some(info) = info {
        if let Some(desc) = &info.description {
            let card = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
            card.add_css_class("gekko-card");
            let hdr = gtk4::Label::new(Some(&t!("ui-description")));
            hdr.add_css_class("gekko-subtitle");
            hdr.set_halign(gtk4::Align::Start);
            let body = gtk4::Label::new(Some(desc));
            body.set_halign(gtk4::Align::Start);
            body.set_wrap(true);
            body.set_xalign(0.0);
            card.append(&hdr);
            card.append(&body);
            widgets.inspector_info_box.append(&card);
        }

        let meta_card = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
        meta_card.add_css_class("gekko-card");

        append_kv(&meta_card, &t!("ui-field-type"), &kind_label(pkg.kind));
        let has_field_size = info.fields.iter().any(|f| f.key == "info.installed_size");
        if pkg.installed_size.is_some() || !has_field_size {
            append_kv(
                &meta_card,
                &t!("info-installed-size"),
                &format_size(pkg.installed_size),
            );
        }
        if let Some(license) = &info.license {
            append_kv(&meta_card, &t!("ui-license"), license);
        }
        for field in &info.fields {
            if pkg.id.gem == GemId::AppImage && field.key == "info.update_url" {
                continue;
            }
            let value = if pkg.id.gem == GemId::Flatpak && field.key == "info.origin" {
                format_flatpak_origin(&field.value)
            } else if pkg.id.gem == GemId::AppImage && field.key == "info.origin" {
                format_appimage_origin(&field.value)
            } else if pkg.id.gem == GemId::Github && field.key == "info.origin" {
                format_github_origin(&field.value)
            } else {
                field.value.clone()
            };
            append_kv(
                &meta_card,
                &translate_info_key_for_gem(pkg.id.gem, &field.key),
                &value,
            );
        }
        if let Some(url) = &info.homepage {
            let link = gtk4::LinkButton::with_label(url, url);
            link.set_halign(gtk4::Align::Start);
            meta_card.append(&link);
        }

        widgets.inspector_info_box.append(&meta_card);

        if supports_update_url(pkg) {
            let url_card = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
            url_card.add_css_class("gekko-card");

            let hdr_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
            hdr_row.set_valign(gtk4::Align::Center);
            let hdr_lbl = gtk4::Label::new(Some(&translate_info_key("info.update_url")));
            hdr_lbl.add_css_class("gekko-pkg-name");
            hdr_lbl.set_halign(gtk4::Align::Start);
            hdr_lbl.set_hexpand(true);
            hdr_row.append(&hdr_lbl);

            if url_saving {
                let url_spinner = gtk4::Spinner::new();
                url_spinner.set_valign(gtk4::Align::Center);
                url_spinner.start();
                hdr_row.append(&url_spinner);
            }
            url_card.append(&hdr_row);

            let hint_lbl = gtk4::Label::new(Some(&t!("ui-update-url-hint")));
            hint_lbl.add_css_class("gekko-subtitle");
            hint_lbl.set_halign(gtk4::Align::Start);
            hint_lbl.set_wrap(true);
            hint_lbl.set_xalign(0.0);
            url_card.append(&hint_lbl);

            let saved_url = info_update_url(info);
            let initial_url = url_draft.unwrap_or_else(|| saved_url.unwrap_or(""));
            let editable = !url_saving && !busy;

            let url_entry = gtk4::Entry::new();
            url_entry.add_css_class("gekko-search");
            url_entry.set_hexpand(true);
            let placeholder = t!("ui-update-url-placeholder");
            url_entry.set_placeholder_text(Some(&placeholder));
            url_entry.set_text(initial_url);
            url_entry.set_sensitive(editable);
            url_card.append(&url_entry);

            let btn_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
            let save_btn = gtk4::Button::with_label(&t!("ui-update-url-save"));
            save_btn.add_css_class("gekko-btn-primary");
            save_btn.set_sensitive(editable && !initial_url.trim().is_empty());

            let clear_btn = gtk4::Button::with_label(&t!("ui-update-url-clear"));
            clear_btn.add_css_class("gekko-btn");
            clear_btn.set_sensitive(editable && saved_url.is_some());

            {
                let save_ref = save_btn.clone();
                url_entry.connect_changed(move |entry| {
                    save_ref.set_sensitive(editable && !entry.text().trim().is_empty());
                });
            }
            {
                let id = pkg.id.clone();
                let entry_ref = url_entry.clone();
                let tx = sender.input_sender().clone();
                save_btn.connect_clicked(move |_| {
                    let trimmed = entry_ref.text().trim().to_owned();
                    if !trimmed.is_empty() {
                        let _ = tx.send(AppInput::SetUpdateUrl {
                            id: id.clone(),
                            url: Some(trimmed),
                        });
                    }
                });
            }
            {
                let id = pkg.id.clone();
                let tx = sender.input_sender().clone();
                url_entry.connect_activate(move |entry| {
                    let trimmed = entry.text().trim().to_owned();
                    if !trimmed.is_empty() {
                        let _ = tx.send(AppInput::SetUpdateUrl {
                            id: id.clone(),
                            url: Some(trimmed),
                        });
                    }
                });
            }
            {
                let id = pkg.id.clone();
                let tx = sender.input_sender().clone();
                clear_btn.connect_clicked(move |_| {
                    let _ = tx.send(AppInput::SetUpdateUrl {
                        id: id.clone(),
                        url: None,
                    });
                });
            }

            btn_row.append(&save_btn);
            btn_row.append(&clear_btn);
            url_card.append(&btn_row);

            if let Some(err_msg) = url_error {
                let err_lbl = gtk4::Label::new(Some(err_msg));
                err_lbl.add_css_class("gekko-banner-error");
                err_lbl.set_halign(gtk4::Align::Fill);
                err_lbl.set_wrap(true);
                err_lbl.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
                err_lbl.set_xalign(0.0);
                err_lbl.set_selectable(true);
                url_card.append(&err_lbl);
            }

            widgets.inspector_info_box.append(&url_card);
        }

        if !info.screenshots.is_empty() {
            let shots_card = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
            shots_card.add_css_class("gekko-card");
            let shots_hdr = gtk4::Label::new(Some(&t!("ui-screenshots")));
            shots_hdr.add_css_class("gekko-subtitle");
            shots_hdr.set_halign(gtk4::Align::Start);
            shots_card.append(&shots_hdr);
            for shot in info.screenshots.iter().take(4) {
                let widget = build_screenshot_widget(shot);
                shots_card.append(&widget);
            }
            widgets.inspector_info_box.append(&shots_card);
        }
    } else {
        let loading = gtk4::Label::new(Some(&t!("ui-loading-info")));
        loading.add_css_class("gekko-pkg-summary");
        loading.set_halign(gtk4::Align::Start);
        widgets.inspector_info_box.append(&loading);
    }

    // Pestaña Historial
    if history.is_empty() {
        let empty = gtk4::Label::new(Some(&t!("ui-history-empty")));
        empty.add_css_class("gekko-pkg-summary");
        empty.set_halign(gtk4::Align::Start);
        empty.set_wrap(true);
        widgets.inspector_history_box.append(&empty);
    } else {
        for entry in history {
            let card = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
            card.add_css_class("gekko-card");
            card.set_valign(gtk4::Align::Center);

            let left = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
            left.set_hexpand(true);

            let ver_text = if entry.version.is_empty() {
                t!("ui-history-not-installed")
            } else {
                entry.version.clone()
            };
            let ver = gtk4::Label::new(Some(&ver_text));
            ver.add_css_class("gekko-pkg-name");
            ver.set_halign(gtk4::Align::Start);
            left.append(&ver);

            if let Some(date) = &entry.date {
                let d = gtk4::Label::new(Some(date));
                d.add_css_class("gekko-subtitle");
                d.set_halign(gtk4::Align::Start);
                left.append(&d);
            }
            card.append(&left);

            if entry.is_current {
                let badge = gtk4::Label::new(Some(&t!("ui-history-current")));
                badge.add_css_class("gekko-badge");
                badge.add_css_class("gekko-badge-installed");
                card.append(&badge);
            } else if pkg.is_installed() && !entry.version.is_empty() {
                let downgrade_btn = gtk4::Button::with_label(&t!("ui-history-downgrade"));
                downgrade_btn.add_css_class("gekko-btn");
                downgrade_btn.set_sensitive(!busy);
                let id = pkg.id.clone();
                let version = entry.version.clone();
                let tx = sender.input_sender().clone();
                downgrade_btn.connect_clicked(move |_| {
                    let _ = tx.send(AppInput::Downgrade {
                        id: id.clone(),
                        version: version.clone(),
                    });
                });
                card.append(&downgrade_btn);
            }

            widgets.inspector_history_box.append(&card);
        }
    }
}

fn append_kv(parent: &gtk4::Box, key: &str, value: &str) {
    let long_value = value.chars().count() > 36;
    if long_value {
        let col = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
        let k = gtk4::Label::new(Some(key));
        k.add_css_class("gekko-subtitle");
        k.set_halign(gtk4::Align::Start);

        let v = gtk4::Label::new(Some(value));
        v.add_css_class("gekko-pkg-summary");
        v.set_halign(gtk4::Align::Start);
        v.set_wrap(true);
        v.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
        v.set_xalign(0.0);
        v.set_selectable(true);

        col.append(&k);
        col.append(&v);
        parent.append(&col);
    } else {
        let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
        let k = gtk4::Label::new(Some(key));
        k.add_css_class("gekko-subtitle");
        k.set_halign(gtk4::Align::Start);
        k.set_hexpand(true);

        let v = gtk4::Label::new(Some(value));
        v.add_css_class("gekko-pkg-name");
        v.set_halign(gtk4::Align::End);
        v.set_wrap(true);
        v.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
        v.set_xalign(1.0);
        v.set_selectable(true);

        row.append(&k);
        row.append(&v);
        parent.append(&row);
    }
}

fn make_status_chip(
    filter: StatusFilter,
    active: bool,
    sender: &ComponentSender<GekkoApp>,
) -> gtk4::ToggleButton {
    let label = filter.label();
    let btn = gtk4::ToggleButton::with_label(&label);
    btn.add_css_class("gekko-chip");
    btn.set_active(active);
    let tx = sender.input_sender().clone();
    btn.connect_clicked(move |_| {
        let _ = tx.send(AppInput::SetStatusFilter(filter));
    });
    btn
}

fn make_gem_chip(
    gem: Option<GemId>,
    label: &str,
    active: bool,
    sender: &ComponentSender<GekkoApp>,
) -> gtk4::ToggleButton {
    let btn = gtk4::ToggleButton::with_label(label);
    btn.add_css_class("gekko-chip");
    btn.set_active(active);
    let tx = sender.input_sender().clone();
    btn.connect_clicked(move |_| {
        let _ = tx.send(AppInput::SetGemFilter(gem));
    });
    btn
}

fn make_quick_btn(
    label: &str,
    input: AppInput,
    sender: &ComponentSender<GekkoApp>,
) -> gtk4::Button {
    let btn = gtk4::Button::with_label(label);
    btn.add_css_class("gekko-btn");
    let tx = sender.input_sender().clone();
    match input {
        AppInput::Install(id) => {
            btn.connect_clicked(move |_| {
                let _ = tx.send(AppInput::Install(id.clone()));
            });
        }
        AppInput::Uninstall(id) => {
            btn.connect_clicked(move |_| {
                let _ = tx.send(AppInput::Uninstall(id.clone()));
            });
        }
        _ => {}
    }
    btn
}

fn gem_display_name(gem: GemId) -> &'static str {
    match gem {
        GemId::Arch => "Arch",
        GemId::Flatpak => "Flatpak",
        GemId::Eopkg => "eopkg",
        GemId::AppImage => "AppImage",
        GemId::Github => "GitHub",
    }
}

fn set_toggle_silent(btn: &gtk4::ToggleButton, active: bool) {
    if btn.is_active() != active {
        btn.set_active(active);
    }
}

fn clear_box(container: &gtk4::Box) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
}

fn clear_list_box(list: &gtk4::ListBox) {
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }
}

/// Construye el `gtk4::FileDialog` filtrado a `*.AppImage` (también verificable en `--self-test`).
pub fn build_appimage_file_dialog() -> gtk4::FileDialog {
    let filter = gtk4::FileFilter::new();
    let filter_name = t!("ui-import-appimage-filter");
    filter.set_name(Some(&filter_name));
    filter.add_pattern("*.AppImage");
    filter.add_pattern("*.appimage");

    let filters = gtk4::gio::ListStore::new::<gtk4::FileFilter>();
    filters.append(&filter);

    let dialog = gtk4::FileDialog::new();
    dialog.set_title(&t!("ui-import-appimage"));
    dialog.set_modal(true);
    dialog.set_filters(Some(&filters));
    dialog.set_default_filter(Some(&filter));
    dialog
}

/// Suscribe una tarea asíncrona al flujo de eventos del `Backend` actual.
fn spawn_backend_listener(backend: &Backend, sender: &ComponentSender<GekkoApp>) {
    let mut rx = backend.subscribe();
    let tx = sender.input_sender().clone();
    tokio::spawn(async move {
        loop {
            match rx.recv().await {
                Ok(event) => {
                    if tx.send(AppInput::BackendEvent(event)).is_err() {
                        break;
                    }
                }
                Err(RecvError::Lagged(_)) => continue,
                Err(RecvError::Closed) => break,
            }
        }
    });
}

/// Si una transacción (`install`, `install_file`, `upgrade_from_file`, `uninstall`, `upgrade`,
/// `downgrade`) termina bien, pide a la bandeja que vuelva a revisar actualizaciones (ignora
/// `Ok(false)` o ausencia de bandeja).
async fn finish_mutation(result: Result<(), Error>) -> Option<String> {
    match result {
        Ok(()) => {
            let _ = gekko_helper::tray::request_recheck().await;
            None
        }
        Err(Error::Unsupported(reason)) => Some(reason),
        Err(_) => None,
    }
}
