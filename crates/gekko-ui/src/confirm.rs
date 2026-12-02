//! Diálogo modal genérico en GTK4 para responder a `Event::Confirm(ConfirmRequest)`.
//!
//! Soporta confirmaciones simples, listas con casillas o radio buttons (distinguiendo
//! `repo:<nombre>`, `aur:<base>` y `remove:<nombre>`), y revisión de código / `PKGBUILD`
//! con scroll y tipografía monoespaciada.

use crate::state::{
    ConfirmOptionKind, build_confirm_response, classify_confirm_option, is_pkgbuild_review,
};
use gekko_core::{Backend, ConfirmRequest};
use gekko_i18n::t;
use gtk4::prelude::*;
use std::cell::Cell;
use std::rc::Rc;

/// Muestra un diálogo modal GTK4 a partir de un `ConfirmRequest` y envía la respuesta
/// mediante `backend.respond(...)` al aceptar, cancelar o cerrar la ventana.
pub fn show_confirm_dialog(parent: &gtk4::Window, req: ConfirmRequest, backend: Backend) {
    let pkgbuild_mode = is_pkgbuild_review(&req);

    let dialog = gtk4::Window::builder()
        .title(&req.title)
        .modal(true)
        .transient_for(parent)
        .default_width(if pkgbuild_mode { 760 } else { 540 })
        .default_height(if pkgbuild_mode { 560 } else { -1 })
        .resizable(true)
        .build();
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

    let mut checks: Vec<(String, bool, gtk4::CheckButton)> = Vec::with_capacity(req.options.len());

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
    } else {
        let body_label = gtk4::Label::new(Some(&req.body));
        body_label.set_halign(gtk4::Align::Start);
        body_label.set_wrap(true);
        body_label.set_xalign(0.0);
        root.append(&body_label);
    }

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

        for opt in &req.options {
            let kind = classify_confirm_option(opt);
            let card = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
            match kind {
                ConfirmOptionKind::Remove => card.add_css_class("gekko-confirm-option-remove"),
                ConfirmOptionKind::AurBuild => card.add_css_class("gekko-confirm-option-aur"),
                ConfirmOptionKind::RepoDep
                | ConfirmOptionKind::IgnoreUpdates
                | ConfirmOptionKind::Standard => card.add_css_class("gekko-confirm-option"),
            }

            let top_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
            top_row.set_valign(gtk4::Align::Center);

            let check = gtk4::CheckButton::new();
            if !req.multiple {
                if let Some(group_leader) = &first_radio {
                    check.set_group(Some(group_leader));
                } else {
                    first_radio = Some(check.clone());
                }
            }
            check.set_active(opt.selected);
            check.set_sensitive(!opt.locked);
            top_row.append(&check);

            let opt_label = gtk4::Label::new(Some(&opt.label));
            opt_label.add_css_class("gekko-pkg-name");
            opt_label.set_halign(gtk4::Align::Start);
            opt_label.set_hexpand(true);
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

            card.append(&top_row);

            if let Some(desc) = &opt.description {
                let desc_label = gtk4::Label::new(Some(desc));
                desc_label.add_css_class("gekko-pkg-summary");
                desc_label.set_halign(gtk4::Align::Start);
                desc_label.set_wrap(true);
                desc_label.set_xalign(0.0);
                desc_label.set_margin_start(28);
                card.append(&desc_label);
            }

            list.append(&card);
            checks.push((opt.id.clone(), opt.locked, check));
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
    let default_accept = if pkgbuild_mode && req.title.to_ascii_lowercase().contains("pkgbuild") {
        t!("confirm-build")
    } else {
        t!("confirm-accept")
    };
    let accept_text = req.accept_label.as_deref().unwrap_or(&default_accept);

    let cancel_btn = gtk4::Button::with_label(cancel_text);
    cancel_btn.add_css_class("gekko-btn");

    let accept_btn = gtk4::Button::with_label(accept_text);
    accept_btn.add_css_class("gekko-btn-primary");

    actions.append(&cancel_btn);
    actions.append(&accept_btn);
    root.append(&actions);

    dialog.set_child(Some(&root));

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

    dialog.present();
}
