//! Punto de entrada del binario `gekko-bauh` (Fase 1 contra `Backend::mock()`).

mod theme;

use gekko_core::Backend;
use gtk4::prelude::*;
use relm4::{ComponentParts, ComponentSender, RelmApp, SimpleComponent};
use theme::{ThemeMode, apply_theme, attach_provider};

struct BootstrapApp {
    provider: gtk4::CssProvider,
    theme_mode: ThemeMode,
    source_label: String,
    gems_summary: String,
}

#[derive(Debug)]
enum BootstrapMsg {
    SetTheme(ThemeMode),
}

struct BootstrapWidgets {
    subtitle: gtk4::Label,
}

impl SimpleComponent for BootstrapApp {
    type Init = Backend;
    type Input = BootstrapMsg;
    type Output = ();
    type Root = gtk4::Window;
    type Widgets = BootstrapWidgets;

    fn init_root() -> Self::Root {
        let window = gtk4::Window::builder()
            .title("Gekko Bauh (Mock)")
            .default_width(960)
            .default_height(640)
            .build();
        window.add_css_class("gekko-window");
        window
    }

    fn init(
        backend: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let theme_mode = ThemeMode::Matugen;
        let (provider, palette) = attach_provider(theme_mode);
        let gems_summary = backend
            .gem_ids()
            .iter()
            .map(|g| g.as_str())
            .collect::<Vec<_>>()
            .join(", ");

        let container = gtk4::Box::new(gtk4::Orientation::Vertical, 12);
        container.add_css_class("gekko-header");

        let title = gtk4::Label::new(Some("Gekko Bauh"));
        title.add_css_class("gekko-title");
        title.set_halign(gtk4::Align::Start);

        let subtitle = gtk4::Label::new(Some(&format!(
            "Tema: {} · Gems mock: {}",
            palette.source_label, gems_summary
        )));
        subtitle.add_css_class("gekko-subtitle");
        subtitle.set_halign(gtk4::Align::Start);

        let labels: Vec<&str> = ThemeMode::ALL.iter().map(|m| m.label()).collect();
        let dropdown = gtk4::DropDown::from_strings(&labels);
        dropdown.set_selected(theme_mode.to_index());
        let tx = sender.input_sender().clone();
        dropdown.connect_selected_notify(move |dd| {
            let _ = tx.send(BootstrapMsg::SetTheme(ThemeMode::from_index(dd.selected())));
        });

        container.append(&title);
        container.append(&subtitle);
        container.append(&dropdown);
        root.set_child(Some(&container));

        let model = Self {
            provider,
            theme_mode,
            source_label: palette.source_label,
            gems_summary,
        };
        ComponentParts {
            model,
            widgets: BootstrapWidgets { subtitle },
        }
    }

    fn update(&mut self, msg: Self::Input, _sender: ComponentSender<Self>) {
        match msg {
            BootstrapMsg::SetTheme(mode) => {
                self.theme_mode = mode;
                let palette = apply_theme(&self.provider, self.theme_mode);
                self.source_label = palette.source_label;
            }
        }
    }

    fn update_view(&self, widgets: &mut Self::Widgets, _sender: ComponentSender<Self>) {
        widgets.subtitle.set_text(&format!(
            "Tema: {} · Gems mock: {}",
            self.source_label, self.gems_summary
        ));
    }
}

fn main() {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("no se pudo iniciar el runtime tokio");
    let _guard = rt.enter();

    let backend = Backend::mock();
    let app = RelmApp::new("org.gekko.bauh");
    app.run::<BootstrapApp>(backend);
}
