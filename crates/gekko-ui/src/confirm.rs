//! Diálogo modal genérico en GTK4 para responder a `Event::Confirm(ConfirmRequest)`.

use crate::state::{build_confirm_response, is_removal_option};
use gekko_core::{Backend, ConfirmRequest};
use gtk4::prelude::*;
use std::cell::Cell;
use std::rc::Rc;

/// Muestra un diálogo modal GTK4 a partir de un `ConfirmRequest` y envía la respuesta
/// mediante `backend.respond(...)` al aceptar, cancelar o cerrar la ventana.
pub fn show_confirm_dialog(parent: &gtk4::Window, req: ConfirmRequest, backend: Backend) {
    let dialog = gtk4::Window::builder()
        .title(&req.title)
        .modal(true)
        .transient_for(parent)
        .default_width(540)
        .resizable(true)
        .build();
    dialog.add_css_class("gekko-dialog");

    let root = gtk4::Box::new(gtk4::Orientation::Vertical, 12);
    root.set_margin_top(16);
    root.set_margin_bottom(16);
    root.set_margin_start(16);
    root.set_margin_end(16);

    let title_label = gtk4::Label::new(Some(&req.title));
    title_label.add_css_class("gekko-title");
    title_label.set_halign(gtk4::Align::Start);
    title_label.set_wrap(true);
    root.append(&title_label);

    let body_label = gtk4::Label::new(Some(&req.body));
    body_label.set_halign(gtk4::Align::Start);
    body_label.set_wrap(true);
    body_label.set_xalign(0.0);
    root.append(&body_label);

    let mut checks: Vec<(String, bool, gtk4::CheckButton)> = Vec::with_capacity(req.options.len());

    if !req.options.is_empty() {
        let has_toggleable = req.multiple && req.options.iter().any(|o| !o.locked);
        let toggle_all_bar = if has_toggleable {
            let bar = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
            let hint =
                gtk4::Label::new(Some("Puedes desmarcar las opciones que no quieras incluir"));
            hint.add_css_class("gekko-subtitle");
            hint.set_hexpand(true);
            hint.set_halign(gtk4::Align::Start);
            bar.append(&hint);
            root.append(&bar);
            Some(bar)
        } else {
            None
        };

        let scroller = gtk4::ScrolledWindow::builder()
            .hexpand(true)
            .vexpand(true)
            .min_content_height(180)
            .max_content_height(360)
            .build();

        let list = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
        let mut first_radio: Option<gtk4::CheckButton> = None;

        for opt in &req.options {
            let removal = is_removal_option(opt);
            let card = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
            if removal {
                card.add_css_class("gekko-confirm-option-remove");
            } else {
                card.add_css_class("gekko-confirm-option");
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

            if removal {
                let rm_badge = gtk4::Label::new(Some("Quitar"));
                rm_badge.add_css_class("gekko-badge");
                rm_badge.add_css_class("gekko-badge-danger");
                top_row.append(&rm_badge);
            } else if opt.locked {
                let locked_badge = gtk4::Label::new(Some("Obligatorio"));
                locked_badge.add_css_class("gekko-badge");
                top_row.append(&locked_badge);
            }

            if let Some(detail) = &opt.detail {
                let detail_badge = gtk4::Label::new(Some(detail));
                detail_badge.add_css_class("gekko-badge");
                if removal {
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
            let select_all_btn = gtk4::Button::with_label("Marcar todos");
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

            let unselect_btn = gtk4::Button::with_label("Desmarcar opcionales");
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

        scroller.set_child(Some(&list));
        root.append(&scroller);
    }

    let actions = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    actions.set_halign(gtk4::Align::End);
    actions.set_margin_top(6);

    let cancel_text = req.cancel_label.as_deref().unwrap_or("Cancelar");
    let accept_text = req.accept_label.as_deref().unwrap_or("Aceptar");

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
