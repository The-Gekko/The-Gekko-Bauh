//! `gekko-bauh-tray`: icono de bandeja que avisa cuando hay actualizaciones.
//!
//! No carga GTK: el icono es StatusNotifierItem (`ksni`) y los avisos van por D-Bus, así que en
//! reposo pesa poco aunque esté abierto todo el día. Busca actualizaciones en el mismo proceso con
//! las gems reales, cada `--interval` minutos o cuando la interfaz se lo pide (`Recheck`).
//!
//! Si el escritorio no muestra iconos de bandeja (GNOME sin la extensión AppIndicator, o Hyprland
//! sin el módulo `tray` de waybar), sigue funcionando y solo manda los avisos.

mod check;
mod ipc;
mod notify;
mod summary;

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use gekko_core::PackageUpdate;
use ksni::TrayMethods;
use tokio::sync::mpsc::{self, UnboundedReceiver, UnboundedSender};
use tokio::time::MissedTickBehavior;

const ICON: &str = "gekko-bauh";
const ICON_UPDATES: &str = "gekko-bauh-update";
const USAGE: &str = "\
Uso: gekko-bauh-tray [--interval MINUTOS] [--no-notify]

  --interval MINUTOS  cada cuánto buscar actualizaciones (si no, `updates.check_interval` de
                      ~/.config/gekko-bauh/config.toml, o 5)
  --no-notify         solo el icono, sin avisos del escritorio (si no, `updates.notifications`)";

pub enum Action {
    Recheck,
    OpenManager,
    Quit,
    Checked(Result<Vec<PackageUpdate>, String>),
}

struct Options {
    interval: Duration,
    notify: bool,
}

/// Las opciones de la línea de órdenes mandan sobre la configuración.
fn parse_args(
    config: &gekko_core::config::Updates,
    mut args: impl Iterator<Item = String>,
) -> Result<Options, String> {
    let mut options = Options {
        interval: Duration::from_secs(config.check_interval.max(1) * 60),
        notify: config.notifications,
    };
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--interval" => {
                let minutes: u64 = args
                    .next()
                    .and_then(|m| m.parse().ok())
                    .filter(|&m| m > 0)
                    .ok_or("--interval pide un número de minutos mayor que 0")?;
                options.interval = Duration::from_secs(minutes * 60);
            }
            "--no-notify" => options.notify = false,
            "-h" | "--help" => return Err(String::new()),
            other => return Err(format!("opción desconocida: {other}")),
        }
    }
    Ok(options)
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum State {
    Checking,
    UpToDate,
    Updates(String),
    Failed(String),
}

struct GekkoTray {
    state: State,
    actions: UnboundedSender<Action>,
}

impl ksni::Tray for GekkoTray {
    fn id(&self) -> String {
        "gekko-bauh".into()
    }

    fn title(&self) -> String {
        "gekko-bauh".into()
    }

    fn icon_name(&self) -> String {
        match self.state {
            State::Updates(_) => ICON_UPDATES,
            _ => ICON,
        }
        .into()
    }

    fn attention_icon_name(&self) -> String {
        ICON_UPDATES.into()
    }

    fn status(&self) -> ksni::Status {
        match self.state {
            State::Updates(_) => ksni::Status::NeedsAttention,
            _ => ksni::Status::Active,
        }
    }

    fn tool_tip(&self) -> ksni::ToolTip {
        let description = match &self.state {
            State::Checking => "Buscando actualizaciones…".into(),
            State::UpToDate => "Todo al día".into(),
            State::Updates(text) => text.clone(),
            State::Failed(err) => format!("No se pudo revisar: {err}"),
        };
        ksni::ToolTip {
            title: "gekko-bauh".into(),
            description,
            ..Default::default()
        }
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        let _ = self.actions.send(Action::OpenManager);
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        use ksni::menu::StandardItem;
        let item = |label: &str, enabled: bool, action: fn() -> Action| {
            StandardItem {
                label: label.into(),
                enabled,
                activate: Box::new(move |tray: &mut Self| {
                    let _ = tray.actions.send(action());
                }),
                ..Default::default()
            }
            .into()
        };
        vec![
            item("Abrir gekko-bauh", true, || Action::OpenManager),
            item(
                "Buscar actualizaciones",
                self.state != State::Checking,
                || Action::Recheck,
            ),
            ksni::MenuItem::Separator,
            item("Salir", true, || Action::Quit),
        ]
    }
}

/// `gekko-bauh` junto a este binario (instalado o en `target/`) o, si no, el del `PATH`.
fn manager_binary() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|exe| Some(exe.parent()?.join("gekko-bauh")))
        .filter(|path| path.is_file())
        .unwrap_or_else(|| PathBuf::from("gekko-bauh"))
}

/// GTK deja una sola ventana por app id: si ya está abierta, la trae al frente.
fn open_manager() {
    match tokio::process::Command::new(manager_binary()).spawn() {
        Ok(mut child) => {
            tokio::spawn(async move {
                let _ = child.wait().await;
            });
        }
        Err(err) => eprintln!("gekko-bauh-tray: no se pudo abrir gekko-bauh: {err}"),
    }
}

fn start_check(actions: &UnboundedSender<Action>) {
    let actions = actions.clone();
    tokio::spawn(async move {
        let result = check::in_child().await;
        let _ = actions.send(Action::Checked(result));
    });
}

struct App {
    actions: UnboundedSender<Action>,
    tray: Option<ksni::Handle<GekkoTray>>,
    notifier: Option<notify::Notifier>,
    tracker: summary::Tracker,
    checking: bool,
    recheck_after: bool,
}

impl App {
    async fn set_state(&self, state: State) {
        if let Some(tray) = &self.tray {
            tray.update(|t| t.state = state).await;
        }
    }

    async fn check(&mut self) {
        if self.checking {
            // Ya hay una revisión en marcha: se repite al terminar, con lo que haya cambiado.
            self.recheck_after = true;
            return;
        }
        self.checking = true;
        self.set_state(State::Checking).await;
        start_check(&self.actions);
    }

    async fn checked(&mut self, result: Result<Vec<PackageUpdate>, String>) {
        self.checking = false;
        match result {
            Ok(updates) if updates.is_empty() => {
                self.tracker.observe(&updates);
                self.set_state(State::UpToDate).await;
            }
            Ok(updates) => {
                let text = summary::text(&updates);
                let is_new = self.tracker.observe(&updates);
                self.set_state(State::Updates(text.clone())).await;
                if is_new && let Some(notifier) = &self.notifier {
                    let (title, body) = text.split_once('\n').unwrap_or((&text, ""));
                    if let Err(err) = notifier.show(title, body).await {
                        eprintln!("gekko-bauh-tray: no se pudo mostrar el aviso: {err}");
                    }
                }
            }
            // Sin red, por ejemplo. No se avisa: se vuelve a intentar en el siguiente intervalo.
            Err(err) => self.set_state(State::Failed(err)).await,
        }
        if std::mem::take(&mut self.recheck_after) {
            self.check().await;
        }
    }
}

async fn run(options: Options) -> Result<(), String> {
    let (actions, mut inbox): (UnboundedSender<Action>, UnboundedReceiver<Action>) =
        mpsc::unbounded_channel();

    let conn = match ipc::claim(actions.clone()).await {
        Ok(ipc::Claim::Ours(conn)) => conn,
        Ok(ipc::Claim::AlreadyRunning) => {
            eprintln!("gekko-bauh-tray: ya hay una bandeja corriendo.");
            return Ok(());
        }
        Err(err) => return Err(format!("no hay bus de sesión de D-Bus: {err}")),
    };

    let notifier = if options.notify {
        notify::Notifier::new(&conn, actions.clone())
            .await
            .inspect_err(|err| eprintln!("gekko-bauh-tray: sin avisos del escritorio: {err}"))
            .ok()
    } else {
        None
    };

    let icon = GekkoTray {
        state: State::Checking,
        actions: actions.clone(),
    };
    let tray = icon
        .spawn()
        .await
        .inspect_err(|err| {
            eprintln!(
                "gekko-bauh-tray: el escritorio no muestra iconos de bandeja ({err}); sigo solo con los avisos."
            )
        })
        .ok();
    if tray.is_none() && notifier.is_none() {
        return Err("no hay ni bandeja ni avisos del escritorio: no hay cómo avisar".into());
    }

    let mut app = App {
        actions,
        tray,
        notifier,
        tracker: summary::Tracker::default(),
        checking: false,
        recheck_after: false,
    };

    let mut ticker = tokio::time::interval(options.interval);
    ticker.set_missed_tick_behavior(MissedTickBehavior::Delay);
    let mut terminate = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        .map_err(|err| err.to_string())?;

    loop {
        tokio::select! {
            _ = ticker.tick() => app.check().await,
            Some(action) = inbox.recv() => match action {
                Action::Recheck => {
                    app.check().await;
                    ticker.reset();
                }
                Action::OpenManager => open_manager(),
                Action::Checked(result) => app.checked(result).await,
                Action::Quit => break,
            },
            _ = tokio::signal::ctrl_c() => break,
            _ = terminate.recv() => break,
        }
    }

    if let Some(tray) = app.tray.take() {
        tray.shutdown().await;
    }
    Ok(())
}

fn main() -> ExitCode {
    if std::env::args().nth(1).as_deref() == Some(check::FLAG) {
        return check::run_child();
    }
    let config = gekko_core::Config::load_or_default();
    let options = match parse_args(&config.updates, std::env::args().skip(1)) {
        Ok(options) => options,
        Err(err) if err.is_empty() => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Err(err) => {
            eprintln!("gekko-bauh-tray: {err}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };

    // Dos hilos alcanzan: casi todo el tiempo está dormida.
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(err) => {
            eprintln!("gekko-bauh-tray: {err}");
            return ExitCode::FAILURE;
        }
    };

    match runtime.block_on(run(options)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("gekko-bauh-tray: {err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> impl Iterator<Item = String> {
        list.iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>()
            .into_iter()
    }

    #[test]
    fn parses_options() {
        let defaults = gekko_core::config::Updates::default();
        let options = parse_args(&defaults, args(&[])).unwrap();
        assert_eq!(options.interval, Duration::from_secs(5 * 60));
        assert!(options.notify);

        let options = parse_args(&defaults, args(&["--interval", "30", "--no-notify"])).unwrap();
        assert_eq!(options.interval, Duration::from_secs(30 * 60));
        assert!(!options.notify);

        for bad in [
            &["--interval"][..],
            &["--interval", "0"],
            &["--interval", "x"],
            &["--foo"],
        ] {
            assert!(
                parse_args(&defaults, args(bad)).is_err_and(|e| !e.is_empty()),
                "{bad:?}"
            );
        }
        assert!(parse_args(&defaults, args(&["--help"])).is_err_and(|e| e.is_empty()));

        // La configuración da los valores por omisión.
        let from_config = gekko_core::config::Updates {
            check_interval: 60,
            notifications: false,
        };
        let options = parse_args(&from_config, args(&[])).unwrap();
        assert_eq!(options.interval, Duration::from_secs(60 * 60));
        assert!(!options.notify);
    }
}
