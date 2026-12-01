//! Avisos del escritorio (`org.freedesktop.Notifications`): una sola llamada D-Bus, sin crate aparte.
//!
//! El aviso nuevo reemplaza al anterior en vez de apilarse, y al hacerle clic se abre gekko-bauh.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use futures_util::StreamExt;
use tokio::sync::mpsc::UnboundedSender;
use zbus::{Connection, Variant, proxy};

use crate::Action;

#[proxy(
    interface = "org.freedesktop.Notifications",
    default_service = "org.freedesktop.Notifications",
    default_path = "/org/freedesktop/Notifications"
)]
trait Notifications {
    #[allow(clippy::too_many_arguments)]
    fn notify(
        &self,
        app_name: &str,
        replaces_id: u32,
        app_icon: &str,
        summary: &str,
        body: &str,
        actions: &[&str],
        hints: HashMap<&str, Variant<'_>>,
        expire_timeout: i32,
    ) -> zbus::Result<u32>;

    #[zbus(signal)]
    fn action_invoked(&self, id: u32, action_key: String) -> zbus::Result<()>;
}

/// Lo que el servidor de avisos entiende como «clic en el aviso».
const DEFAULT_ACTION: &str = "default";
/// `-1`: que decida el servidor de avisos cuánto se queda.
const SERVER_DEFAULT_TIMEOUT: i32 = -1;

pub struct Notifier {
    proxy: NotificationsProxy<'static>,
    last_id: Arc<AtomicU32>,
}

impl Notifier {
    /// Se conecta y empieza a escuchar los clics: un clic en nuestro último aviso pide abrir la app.
    pub async fn new(conn: &Connection, actions: UnboundedSender<Action>) -> zbus::Result<Self> {
        let proxy = NotificationsProxy::new(conn).await?;
        let last_id = Arc::new(AtomicU32::new(0));

        let mut clicks = proxy.receive_action_invoked().await?;
        let ours = Arc::clone(&last_id);
        tokio::spawn(async move {
            while let Some(signal) = clicks.next().await {
                let Ok(args) = signal.args() else { continue };
                if args.id != 0 && args.id == ours.load(Ordering::Relaxed) {
                    let _ = actions.send(Action::OpenManager);
                }
            }
        });

        Ok(Self { proxy, last_id })
    }

    pub async fn show(&self, summary: &str, body: &str) -> zbus::Result<()> {
        let hints = HashMap::from([("desktop-entry", Variant::from("org.gekko.bauh"))]);
        let id = self
            .proxy
            .notify(
                "gekko-bauh",
                self.last_id.load(Ordering::Relaxed),
                "gekko-bauh",
                summary,
                body,
                &[DEFAULT_ACTION, &gekko_i18n::t!("tray-notification-open")],
                hints,
                SERVER_DEFAULT_TIMEOUT,
            )
            .await?;
        self.last_id.store(id, Ordering::Relaxed);
        Ok(())
    }
}
