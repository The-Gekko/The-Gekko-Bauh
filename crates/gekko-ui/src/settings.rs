//! Ventana modal de ajustes en GTK4 para editar `gekko_core::Config` (`config.toml`).

use crate::app::{AppInput, GekkoApp};
use crate::state::{gems_to_config, normalize_locale_choice};
use crate::theme::ThemeMode;
use gekko_core::config::{Ui, Updates};
use gekko_core::{Config, GemId};
use gtk4::prelude::*;
use relm4::ComponentSender;
use std::rc::Rc;

const PRESET_LOCALES: [(&str, &str); 6] = [
    ("es", "Español (es)"),
    ("en", "English (en)"),
    ("pt", "Português (pt)"),
    ("fr", "Français (fr)"),
    ("de", "Deutsch (de)"),
    ("it", "Italiano (it)"),
];

/// Muestra la ventana modal de ajustes y envía `AppInput::SaveSettings(Config)` al guardar.
pub fn show_settings_dialog(
    parent: &gtk4::Window,
    config: Config,
    sender: ComponentSender<GekkoApp>,
) {
    let dialog = build_settings_window(Some(parent), &config, Some(sender));
    dialog.present();
}

/// Construye la ventana de ajustes (también reutilizable en `--self-test` sin abrirla en pantalla).
pub fn build_settings_window(
    parent: Option<&gtk4::Window>,
    config: &Config,
    sender: Option<ComponentSender<GekkoApp>>,
) -> gtk4::Window {
    let mut builder = gtk4::Window::builder()
        .title("Ajustes")
        .modal(parent.is_some())
        .default_width(560)
        .resizable(true);
    if let Some(parent_win) = parent {
        builder = builder.transient_for(parent_win);
    }
    let dialog = builder.build();
    dialog.add_css_class("gekko-dialog");

    let root = gtk4::Box::new(gtk4::Orientation::Vertical, 14);
    root.set_margin_top(16);
    root.set_margin_bottom(16);
    root.set_margin_start(16);
    root.set_margin_end(16);

    // Cabecera
    let header = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
    let title = gtk4::Label::new(Some("Ajustes de Gekko Bauh"));
    title.add_css_class("gekko-title");
    title.set_halign(gtk4::Align::Start);
    let subtitle = gtk4::Label::new(Some(
        "Se guardan en ~/.config/gekko-bauh/config.toml sin tocar el config.yml anterior.",
    ));
    subtitle.add_css_class("gekko-subtitle");
    subtitle.set_halign(gtk4::Align::Start);
    subtitle.set_wrap(true);
    subtitle.set_xalign(0.0);
    header.append(&title);
    header.append(&subtitle);
    root.append(&header);

    // ── 1. Apariencia e idioma ───────────────────────────────────────────────
    let ui_card = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    ui_card.add_css_class("gekko-card");

    let ui_heading = gtk4::Label::new(Some("Apariencia e idioma"));
    ui_heading.add_css_class("gekko-pkg-name");
    ui_heading.set_halign(gtk4::Align::Start);
    ui_card.append(&ui_heading);

    // ui.theme
    let theme_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    theme_row.set_valign(gtk4::Align::Center);
    let theme_lbl_box = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
    theme_lbl_box.set_hexpand(true);
    let theme_lbl = gtk4::Label::new(Some("Tema de la interfaz"));
    theme_lbl.set_halign(gtk4::Align::Start);
    let theme_desc = gtk4::Label::new(Some("Matugen sigue los colores de GTK4 / sistema."));
    theme_desc.add_css_class("gekko-subtitle");
    theme_desc.set_halign(gtk4::Align::Start);
    theme_lbl_box.append(&theme_lbl);
    theme_lbl_box.append(&theme_desc);

    let theme_labels: Vec<&str> = ThemeMode::ALL.iter().map(|m| m.label()).collect();
    let theme_dropdown = gtk4::DropDown::from_strings(&theme_labels);
    theme_dropdown.set_selected(ThemeMode::from_config_str(config.ui.theme.as_deref()).to_index());
    theme_row.append(&theme_lbl_box);
    theme_row.append(&theme_dropdown);
    ui_card.append(&theme_row);

    // locale
    let locale_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    locale_row.set_valign(gtk4::Align::Center);
    let locale_lbl_box = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
    locale_lbl_box.set_hexpand(true);
    let locale_lbl = gtk4::Label::new(Some("Idioma (locale)"));
    locale_lbl.set_halign(gtk4::Align::Start);
    let locale_desc = gtk4::Label::new(Some("Sin valor usa el idioma configurado en el sistema."));
    locale_desc.add_css_class("gekko-subtitle");
    locale_desc.set_halign(gtk4::Align::Start);
    locale_lbl_box.append(&locale_lbl);
    locale_lbl_box.append(&locale_desc);

    let (locale_values, locale_labels, selected_locale_idx) =
        build_locale_choices(config.locale.as_deref());
    let locale_label_refs: Vec<&str> = locale_labels.iter().map(String::as_str).collect();
    let locale_dropdown = gtk4::DropDown::from_strings(&locale_label_refs);
    locale_dropdown.set_selected(selected_locale_idx);
    locale_row.append(&locale_lbl_box);
    locale_row.append(&locale_dropdown);
    ui_card.append(&locale_row);

    root.append(&ui_card);

    // ── 2. Fuentes de paquetes (gems) ────────────────────────────────────────
    let gems_card = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
    gems_card.add_css_class("gekko-card");

    let gems_header = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    gems_header.set_valign(gtk4::Align::Center);
    let gems_heading = gtk4::Label::new(Some("Fuentes de paquetes (gems)"));
    gems_heading.add_css_class("gekko-pkg-name");
    gems_heading.set_halign(gtk4::Align::Start);
    gems_heading.set_hexpand(true);

    let mark_all_btn = gtk4::Button::with_label("Marcar todas");
    mark_all_btn.add_css_class("gekko-btn");
    gems_header.append(&gems_heading);
    gems_header.append(&mark_all_btn);
    gems_card.append(&gems_header);

    let gems_hint = gtk4::Label::new(Some(
        "Si están todas marcadas se guarda sin filtro (todas las compatibles). Si cambian, se reconstruye el backend al guardar.",
    ));
    gems_hint.add_css_class("gekko-subtitle");
    gems_hint.set_halign(gtk4::Align::Start);
    gems_hint.set_wrap(true);
    gems_hint.set_xalign(0.0);
    gems_card.append(&gems_hint);

    let gem_checks: Rc<Vec<(GemId, gtk4::CheckButton)>> = Rc::new(
        GemId::ALL
            .iter()
            .map(|&gem| {
                let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
                row.add_css_class("gekko-confirm-option");
                row.set_valign(gtk4::Align::Center);

                let check = gtk4::CheckButton::new();
                check.set_active(config.gem_enabled(gem));
                row.append(&check);

                let label = gtk4::Label::new(Some(gem_settings_label(gem)));
                label.set_halign(gtk4::Align::Start);
                label.set_hexpand(true);
                row.append(&label);

                let key_badge = gtk4::Label::new(Some(gem.as_str()));
                key_badge.add_css_class("gekko-badge");
                match gem {
                    GemId::Arch => key_badge.add_css_class("gekko-badge-arch"),
                    GemId::Flatpak => key_badge.add_css_class("gekko-badge-flatpak"),
                    _ => {}
                }
                row.append(&key_badge);

                gems_card.append(&row);
                (gem, check)
            })
            .collect(),
    );

    let gems_warning = gtk4::Label::new(Some("Selecciona al menos una fuente de paquetes."));
    gems_warning.add_css_class("gekko-banner-warning");
    gems_warning.set_halign(gtk4::Align::Fill);
    gems_warning.set_xalign(0.0);
    gems_warning.set_visible(false);
    gems_card.append(&gems_warning);

    root.append(&gems_card);

    // ── 3. Actualizaciones y bandeja ─────────────────────────────────────────
    let updates_card = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    updates_card.add_css_class("gekko-card");

    let updates_heading = gtk4::Label::new(Some("Actualizaciones y bandeja"));
    updates_heading.add_css_class("gekko-pkg-name");
    updates_heading.set_halign(gtk4::Align::Start);
    updates_card.append(&updates_heading);

    // updates.check_interval
    let interval_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    interval_row.set_valign(gtk4::Align::Center);
    let interval_lbl_box = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
    interval_lbl_box.set_hexpand(true);
    let interval_lbl = gtk4::Label::new(Some("Intervalo de revisión (minutos)"));
    interval_lbl.set_halign(gtk4::Align::Start);
    let interval_desc = gtk4::Label::new(Some(
        "Frecuencia con la que la bandeja busca actualizaciones.",
    ));
    interval_desc.add_css_class("gekko-subtitle");
    interval_desc.set_halign(gtk4::Align::Start);
    interval_lbl_box.append(&interval_lbl);
    interval_lbl_box.append(&interval_desc);

    let interval_spin = gtk4::SpinButton::with_range(1.0, 1440.0, 1.0);
    interval_spin.set_increments(1.0, 5.0);
    interval_spin.set_numeric(true);
    interval_spin.set_value(config.updates.check_interval.clamp(1, 1440) as f64);
    interval_row.append(&interval_lbl_box);
    interval_row.append(&interval_spin);
    updates_card.append(&interval_row);

    // updates.notifications
    let notify_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    notify_row.set_valign(gtk4::Align::Center);
    let notify_lbl_box = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
    notify_lbl_box.set_hexpand(true);
    let notify_lbl = gtk4::Label::new(Some("Notificaciones del escritorio"));
    notify_lbl.set_halign(gtk4::Align::Start);
    let notify_desc =
        gtk4::Label::new(Some("Muestra un aviso cuando haya actualizaciones nuevas."));
    notify_desc.add_css_class("gekko-subtitle");
    notify_desc.set_halign(gtk4::Align::Start);
    notify_lbl_box.append(&notify_lbl);
    notify_lbl_box.append(&notify_desc);

    let notify_switch = gtk4::Switch::new();
    notify_switch.set_valign(gtk4::Align::Center);
    notify_switch.set_active(config.updates.notifications);
    notify_row.append(&notify_lbl_box);
    notify_row.append(&notify_switch);
    updates_card.append(&notify_row);

    let tray_note = gtk4::Label::new(Some(
        "Nota: la bandeja (gekko-bauh-tray) lee la configuración al arrancar. Reiníciala para que tome los cambios de intervalo, notificaciones o fuentes.",
    ));
    tray_note.add_css_class("gekko-banner-info");
    tray_note.set_wrap(true);
    tray_note.set_xalign(0.0);
    updates_card.append(&tray_note);

    root.append(&updates_card);

    // ── 4. Botones de acción ─────────────────────────────────────────────────
    let actions = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    actions.set_halign(gtk4::Align::End);
    actions.set_margin_top(4);

    let cancel_btn = gtk4::Button::with_label("Cancelar");
    cancel_btn.add_css_class("gekko-btn");

    let save_btn = gtk4::Button::with_label("Guardar");
    save_btn.add_css_class("gekko-btn-primary");

    actions.append(&cancel_btn);
    actions.append(&save_btn);
    root.append(&actions);

    // Validación reactiva: exige al menos 1 gem marcada para poder guardar.
    let update_gems_valid = {
        let gem_checks = Rc::clone(&gem_checks);
        let gems_warning = gems_warning.clone();
        let save_btn = save_btn.clone();
        move || {
            let any_checked = gem_checks.iter().any(|(_, btn)| btn.is_active());
            gems_warning.set_visible(!any_checked);
            save_btn.set_sensitive(any_checked);
        }
    };
    update_gems_valid();

    for (_, check) in gem_checks.iter() {
        let refresh_valid = update_gems_valid.clone();
        check.connect_toggled(move |_| {
            refresh_valid();
        });
    }

    {
        let gem_checks = Rc::clone(&gem_checks);
        mark_all_btn.connect_clicked(move |_| {
            for (_, btn) in gem_checks.iter() {
                btn.set_active(true);
            }
        });
    }

    {
        let dialog_ref = dialog.clone();
        cancel_btn.connect_clicked(move |_| {
            dialog_ref.close();
        });
    }

    {
        let dialog_ref = dialog.clone();
        let gem_checks = Rc::clone(&gem_checks);
        save_btn.connect_clicked(move |_| {
            let selected_gems: Vec<GemId> = gem_checks
                .iter()
                .filter(|(_, btn)| btn.is_active())
                .map(|(gem, _)| *gem)
                .collect();
            if selected_gems.is_empty() {
                return;
            }

            let locale_choice = locale_values
                .get(locale_dropdown.selected() as usize)
                .and_then(|opt| opt.as_deref());
            let theme_mode = ThemeMode::from_index(theme_dropdown.selected());
            let interval_min = (interval_spin.value().round() as u64).max(1);

            let new_config = Config {
                locale: normalize_locale_choice(locale_choice),
                gems: gems_to_config(&selected_gems),
                updates: Updates {
                    check_interval: interval_min,
                    notifications: notify_switch.is_active(),
                },
                ui: Ui {
                    theme: Some(theme_mode.as_config_str().to_owned()),
                },
            };

            if let Some(ref tx_sender) = sender {
                let _ = tx_sender
                    .input_sender()
                    .send(AppInput::SaveSettings(new_config));
            }
            dialog_ref.close();
        });
    }

    dialog.set_child(Some(&root));
    dialog
}

fn build_locale_choices(current: Option<&str>) -> (Vec<Option<String>>, Vec<String>, u32) {
    let mut values: Vec<Option<String>> = vec![None];
    let mut labels: Vec<String> = vec!["Automático (idioma del sistema)".into()];

    for (code, label) in PRESET_LOCALES {
        values.push(Some(code.to_owned()));
        labels.push(label.to_owned());
    }

    let normalized = normalize_locale_choice(current);
    let selected = match normalized {
        None => 0,
        Some(ref code) => {
            if let Some(pos) = values
                .iter()
                .position(|v| v.as_deref().is_some_and(|c| c.eq_ignore_ascii_case(code)))
            {
                pos as u32
            } else {
                let pos = values.len() as u32;
                values.push(Some(code.clone()));
                labels.push(format!("Personalizado ({code})"));
                pos
            }
        }
    };

    (values, labels, selected)
}

fn gem_settings_label(gem: GemId) -> &'static str {
    match gem {
        GemId::Arch => "Arch Linux (pacman y AUR)",
        GemId::Flatpak => "Flatpak (Flathub)",
        GemId::Eopkg => "Solus (eopkg)",
        GemId::AppImage => "AppImage",
        GemId::Github => "GitHub Releases",
    }
}
