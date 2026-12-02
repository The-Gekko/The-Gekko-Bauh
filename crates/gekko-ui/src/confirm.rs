//! Diálogo modal genérico en GTK4 para responder a `Event::Confirm(ConfirmRequest)`.
//!
//! Soporta confirmaciones simples, listas con casillas o radio buttons (distinguiendo
//! `repo:<nombre>`, `aur:<base>`, `build` y `remove:<nombre>`), avisos destacados para
//! compilación de repositorios y revisión de código / `PKGBUILD` con scroll monoespaciado.

use crate::state::{
    ConfirmOptionKind, build_confirm_response, classify_confirm_option, is_pkgbuild_review,
    is_repo_build_confirm, split_repo_build_body,
};
use gekko_core::{Backend, ConfirmRequest};
use gekko_i18n::t;
use gtk4::prelude::*;
use std::cell::Cell;
use std::rc::Rc;

/// Componentes construidos de un diálogo de confirmación (también inspeccionables en `--self-test`).
pub struct BuiltConfirmDialog {
    pub window: gtk4::Window,
    pub checks: Vec<(String, gtk4::CheckButton)>,
    pub accept_btn: gtk4::Button,
    pub has_warning_banner: bool,
}

/// Muestra un diálogo modal GTK4 a partir de un `ConfirmRequest` y envía la respuesta
/// mediante `backend.respond(...)` al aceptar, cancelar o cerrar la ventana.
pub fn show_confirm_dialog(parent: &gtk4::Window, req: ConfirmRequest, backend: Backend) {
    let built = build_confirm_window(Some(parent), req, backend);
    built.window.present();
}

/// Construye la ventana de confirmación sin mostrarla todavía (reutilizable en `--self-test`).
pub fn build_confirm_window(
    parent: Option<&gtk4::Window>,
    req: ConfirmRequest,
    backend: Backend,
) -> BuiltConfirmDialog {
    let pkgbuild_mode = is_pkgbuild_review(&req);
    let repo_build_mode = is_repo_build_confirm(&req);

    let mut builder = gtk4::Window::builder()
        .title(&req.title)
        .modal(parent.is_some())
        .default_width(if pkgbuild_mode {
            760
        } else if repo_build_mode {
            580
        } else {
            540
        })
        .default_height(if pkgbuild_mode { 560 } else { -1 })
        .resizable(true);
    if let Some(parent_win) = parent {
        builder = builder.transient_for(parent_win);
    }
    let dialog = builder.build();
    dialog.add_css_class("gekko-dialog");

    let root = gtk4::Box::new(gtk4::Orientation::Vertical, 12);
    root.set_margin_top(16);
    root.set_margin_bottom(16);
    root.set_margin_start(16);
    root.set_margin_end(16);

    let header_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    header_row.set_valign(gtk4::Align::Center);

    let title_label = gtk4::Label::new(Some(&req.title));
    title_label.add_css_class("gekko-title");
    title_label.set_halign(gtk4::Align::Start);
    title_label.set_hexpand(true);
    title_label.set_wrap(true);
    header_row.append(&title_label);

    if pkgbuild_mode {
        let lines = req.body.lines().count();
        let lines_text = t!("confirm-lines-badge", count = lines);
        let line_badge = gtk4::Label::new(Some(&lines_text));
        line_badge.add_css_class("gekko-badge");
        line_badge.add_css_class("gekko-badge-arch");
        header_row.append(&line_badge);
    }
    root.append(&header_row);

    let mut has_warning_banner = false;

    if pkgbuild_mode {
        let hint_text = t!("confirm-pkgbuild-hint");
        let hint = gtk4::Label::new(Some(&hint_text));
        hint.add_css_class("gekko-subtitle");
        hint.set_halign(gtk4::Align::Start);
        hint.set_wrap(true);
        hint.set_xalign(0.0);
        root.append(&hint);

        let frame = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        frame.add_css_class("gekko-pkgbuild-frame");
        frame.set_vexpand(true);
        frame.set_hexpand(true);

        let buffer = gtk4::TextBuffer::new(None);
        buffer.set_text(&req.body);
        let text_view = gtk4::TextView::with_buffer(&buffer);
        text_view.add_css_class("gekko-pkgbuild");
        text_view.set_editable(false);
        text_view.set_cursor_visible(false);
        text_view.set_monospace(true);
        text_view.set_wrap_mode(gtk4::WrapMode::None);
        text_view.set_top_margin(8);
        text_view.set_bottom_margin(8);
        text_view.set_left_margin(10);
        text_view.set_right_margin(10);

        let scroller = gtk4::ScrolledWindow::builder()
            .hexpand(true)
            .vexpand(true)
            .min_content_height(360)
            .child(&text_view)
            .build();
        frame.append(&scroller);
        root.append(&frame);
    } else if repo_build_mode {
        let parts = split_repo_build_body(&req.body);
        if let Some(intro) = parts.intro {
            let intro_label = gtk4::Label::new(Some(&intro));
            intro_label.set_halign(gtk4::Align::Start);
            intro_label.set_wrap(true);
            intro_label.set_xalign(0.0);
            root.append(&intro_label);
        }
        if let Some(command) = parts.command {
            let cmd_label = gtk4::Label::new(Some(&command));
            cmd_label.add_css_class("gekko-confirm-cmd");
            cmd_label.set_halign(gtk4::Align::Fill);
            cmd_label.set_wrap(true);
            cmd_label.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
            cmd_label.set_xalign(0.0);
            cmd_label.set_selectable(true);
            root.append(&cmd_label);
        }
        if !parts.warning.is_empty() {
            let warn_banner = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
            warn_banner.add_css_class("gekko-banner-warning");
            warn_banner.set_valign(gtk4::Align::Center);

            let warn_icon = gtk4::Image::from_icon_name("dialog-warning-symbolic");
            warn_icon.set_pixel_size(18);
            warn_icon.set_valign(gtk4::Align::Center);
            warn_banner.append(&warn_icon);

            let warn_label = gtk4::Label::new(Some(&parts.warning));
            warn_label.set_halign(gtk4::Align::Start);
            warn_label.set_hexpand(true);
            warn_label.set_wrap(true);
            warn_label.set_xalign(0.0);
            warn_banner.append(&warn_label);

            root.append(&warn_banner);
            has_warning_banner = true;
        }
    } else {
        let body_label = gtk4::Label::new(Some(&req.body));
        body_label.set_halign(gtk4::Align::Start);
        body_label.set_wrap(true);
        body_label.set_xalign(0.0);
        root.append(&body_label);
    }

    let mut checks: Vec<(String, bool, gtk4::CheckButton)> = Vec::with_capacity(req.options.len());

    if !req.options.is_empty() {
        let toggleable_count = if req.multiple {
            req.options.iter().filter(|o| !o.locked).count()
        } else {
            0
        };
        let toggle_all_bar = if toggleable_count > 1 {
            let bar = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
            let hint_text = t!("confirm-uncheck-hint");
            let hint = gtk4::Label::new(Some(&hint_text));
            hint.add_css_class("gekko-subtitle");
            hint.set_hexpand(true);
            hint.set_halign(gtk4::Align::Start);
            bar.append(&hint);
            root.append(&bar);
            Some(bar)
        } else {
            None
        };

        let list = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
        let mut first_radio: Option<gtk4::CheckButton> = None;
        let mut built_cards: Vec<(bool, gtk4::Box, gtk4::CheckButton)> =
            Vec::with_capacity(req.options.len());

        for opt in &req.options {
            let kind = classify_confirm_option(opt);
            let card = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
            card.set_valign(gtk4::Align::Center);
            match kind {
                ConfirmOptionKind::Remove => card.add_css_class("gekko-confirm-option-remove"),
                ConfirmOptionKind::AurBuild | ConfirmOptionKind::RepoBuild => {
                    card.add_css_class("gekko-confirm-option-aur")
                }
                ConfirmOptionKind::RepoDep
                | ConfirmOptionKind::IgnoreUpdates
                | ConfirmOptionKind::Standard => card.add_css_class("gekko-confirm-option"),
            }

            let check = gtk4::CheckButton::new();
            check.set_valign(gtk4::Align::Center);
            if !req.multiple {
                if let Some(group_leader) = &first_radio {
                    check.set_group(Some(group_leader));
                } else {
                    first_radio = Some(check.clone());
                }
            }
            check.set_sensitive(!opt.locked);
            card.append(&check);

            let content_col = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
            content_col.set_hexpand(true);

            let top_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
            top_row.set_valign(gtk4::Align::Center);

            let opt_label = gtk4::Label::new(Some(&opt.label));
            opt_label.add_css_class("gekko-pkg-name");
            opt_label.set_halign(gtk4::Align::Start);
            opt_label.set_hexpand(true);
            opt_label.set_wrap(true);
            opt_label.set_xalign(0.0);
            top_row.append(&opt_label);

            match kind {
                ConfirmOptionKind::Remove => {
                    let text = t!("confirm-badge-remove");
                    let rm_badge = gtk4::Label::new(Some(&text));
                    rm_badge.add_css_class("gekko-badge");
                    rm_badge.add_css_class("gekko-badge-danger");
                    top_row.append(&rm_badge);
                }
                ConfirmOptionKind::AurBuild => {
                    let text = t!("confirm-badge-aur");
                    let aur_badge = gtk4::Label::new(Some(&text));
                    aur_badge.add_css_class("gekko-badge");
                    aur_badge.add_css_class("gekko-badge-update");
                    top_row.append(&aur_badge);
                }
                ConfirmOptionKind::RepoBuild => {
                    let text = t!("confirm-build");
                    let build_badge = gtk4::Label::new(Some(&text));
                    build_badge.add_css_class("gekko-badge");
                    build_badge.add_css_class("gekko-badge-update");
                    top_row.append(&build_badge);
                }
                ConfirmOptionKind::RepoDep => {
                    let text = t!("confirm-badge-repo");
                    let repo_badge = gtk4::Label::new(Some(&text));
                    repo_badge.add_css_class("gekko-badge");
                    repo_badge.add_css_class("gekko-badge-arch");
                    top_row.append(&repo_badge);
                }
                ConfirmOptionKind::IgnoreUpdates => {
                    let text = t!("confirm-badge-pin");
                    let ign_badge = gtk4::Label::new(Some(&text));
                    ign_badge.add_css_class("gekko-badge");
                    ign_badge.add_css_class("gekko-badge-arch");
                    top_row.append(&ign_badge);
                }
                ConfirmOptionKind::Standard => {
                    if opt.locked {
                        let text = t!("confirm-badge-locked");
                        let locked_badge = gtk4::Label::new(Some(&text));
                        locked_badge.add_css_class("gekko-badge");
                        top_row.append(&locked_badge);
                    }
                }
            }

            if let Some(detail) = &opt.detail {
                let detail_badge = gtk4::Label::new(Some(detail));
                detail_badge.add_css_class("gekko-badge");
                if kind == ConfirmOptionKind::Remove {
                    detail_badge.add_css_class("gekko-badge-danger");
                } else if detail.contains('→') {
                    detail_badge.add_css_class("gekko-badge-update");
                }
                top_row.append(&detail_badge);
            }

            content_col.append(&top_row);

            if let Some(desc) = &opt.description {
                let desc_label = gtk4::Label::new(Some(desc));
                if kind == ConfirmOptionKind::RepoBuild {
                    desc_label.add_css_class("gekko-confirm-cmd");
                    desc_label.set_halign(gtk4::Align::Fill);
                    desc_label.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
                } else {
                    desc_label.add_css_class("gekko-pkg-summary");
                    desc_label.set_halign(gtk4::Align::Start);
                }
                desc_label.set_wrap(true);
                desc_label.set_xalign(0.0);
                content_col.append(&desc_label);
            }

            if !opt.locked {
                let click = gtk4::GestureClick::new();
                let check_ref = check.clone();
                let multiple = req.multiple;
                click.connect_released(move |_, _, _, _| {
                    if multiple {
                        check_ref.set_active(!check_ref.is_active());
                    } else {
                        check_ref.set_active(true);
                    }
                });
                content_col.add_controller(click);
            }

            card.append(&content_col);
            list.append(&card);
            built_cards.push((opt.selected, card, check.clone()));
            checks.push((opt.id.clone(), opt.locked, check));
        }

        // Aplicar selección inicial después de enlazar todo el grupo radio en GTK4.
        for (selected, _, check) in &built_cards {
            if req.multiple {
                check.set_active(*selected);
            } else if *selected {
                check.set_active(true);
            }
        }

        // Resaltar visualmente la tarjeta activa y mantenerla sincronizada al cambiar.
        for (_, card, check) in built_cards {
            if check.is_active() {
                card.add_css_class("gekko-confirm-option-selected");
            }
            let card_ref = card.clone();
            check.connect_toggled(move |btn| {
                if btn.is_active() {
                    card_ref.add_css_class("gekko-confirm-option-selected");
                } else {
                    card_ref.remove_css_class("gekko-confirm-option-selected");
                }
            });
        }

        if let Some(bar) = toggle_all_bar {
            let select_all_btn = gtk4::Button::with_label(&t!("confirm-select-all"));
            select_all_btn.add_css_class("gekko-btn");
            {
                let buttons: Vec<gtk4::CheckButton> = checks
                    .iter()
                    .filter(|(_, locked, _)| !*locked)
                    .map(|(_, _, btn)| btn.clone())
                    .collect();
                select_all_btn.connect_clicked(move |_| {
                    for btn in &buttons {
                        btn.set_active(true);
                    }
                });
            }

            let unselect_btn = gtk4::Button::with_label(&t!("confirm-unselect-optional"));
            unselect_btn.add_css_class("gekko-btn");
            {
                let buttons: Vec<gtk4::CheckButton> = checks
                    .iter()
                    .filter(|(_, locked, _)| !*locked)
                    .map(|(_, _, btn)| btn.clone())
                    .collect();
                unselect_btn.connect_clicked(move |_| {
                    for btn in &buttons {
                        btn.set_active(false);
                    }
                });
            }

            bar.append(&select_all_btn);
            bar.append(&unselect_btn);
        }

        if req.options.len() > 3 {
            let scroller = gtk4::ScrolledWindow::builder()
                .hexpand(true)
                .vexpand(true)
                .min_content_height(180)
                .max_content_height(360)
                .child(&list)
                .build();
            root.append(&scroller);
        } else {
            root.append(&list);
        }
    }

    let actions = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    actions.set_halign(gtk4::Align::End);
    actions.set_margin_top(6);

    let cancel_fallback = t!("confirm-cancel");
    let cancel_text = req.cancel_label.as_deref().unwrap_or(&cancel_fallback);
    let build_selected_initially = repo_build_mode
        && checks
            .iter()
            .any(|(id, _, btn)| id == "build" && btn.is_active());
    let default_accept = if (pkgbuild_mode && req.title.to_ascii_lowercase().contains("pkgbuild"))
        || build_selected_initially
    {
        t!("confirm-build")
    } else {
        t!("confirm-accept")
    };
    let accept_text = req.accept_label.as_deref().unwrap_or(&default_accept);

    let cancel_btn = gtk4::Button::with_label(cancel_text);
    cancel_btn.add_css_class("gekko-btn");

    let accept_btn = gtk4::Button::with_label(accept_text);
    accept_btn.add_css_class("gekko-btn-primary");

    if repo_build_mode
        && req.accept_label.is_none()
        && let Some((_, _, build_btn)) = checks.iter().find(|(id, _, _)| id == "build")
    {
        let accept_ref = accept_btn.clone();
        build_btn.connect_toggled(move |btn| {
            let label = if btn.is_active() {
                t!("confirm-build")
            } else {
                t!("confirm-accept")
            };
            accept_ref.set_label(&label);
        });
    }

    actions.append(&cancel_btn);
    actions.append(&accept_btn);
    root.append(&actions);

    dialog.set_child(Some(&root));

    let exposed_checks: Vec<(String, gtk4::CheckButton)> = checks
        .iter()
        .map(|(id, _, btn)| (id.clone(), btn.clone()))
        .collect();

    let responded = Rc::new(Cell::new(false));
    let req_rc = Rc::new(req);

    {
        let responded = Rc::clone(&responded);
        let req_rc = Rc::clone(&req_rc);
        let backend = backend.clone();
        let dialog_ref = dialog.clone();
        accept_btn.connect_clicked(move |_| {
            if responded.replace(true) {
                return;
            }
            let checked_ids: Vec<String> = checks
                .iter()
                .filter(|(_, _, btn)| btn.is_active())
                .map(|(id, _, _)| id.clone())
                .collect();
            let response = build_confirm_response(&req_rc, true, &checked_ids);
            backend.respond(response);
            dialog_ref.close();
        });
    }

    {
        let responded = Rc::clone(&responded);
        let req_rc = Rc::clone(&req_rc);
        let backend = backend.clone();
        let dialog_ref = dialog.clone();
        cancel_btn.connect_clicked(move |_| {
            if responded.replace(true) {
                return;
            }
            let response = build_confirm_response(&req_rc, false, &[]);
            backend.respond(response);
            dialog_ref.close();
        });
    }

    {
        let responded = Rc::clone(&responded);
        let req_rc = Rc::clone(&req_rc);
        dialog.connect_close_request(move |_| {
            if !responded.replace(true) {
                let response = build_confirm_response(&req_rc, false, &[]);
                backend.respond(response);
            }
            gtk4::glib::Propagation::Proceed
        });
    }

    BuiltConfirmDialog {
        window: dialog,
        checks: exposed_checks,
        accept_btn,
        has_warning_banner,
    }
}
