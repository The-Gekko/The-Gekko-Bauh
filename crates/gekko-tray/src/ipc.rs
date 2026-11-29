//! El nombre de la bandeja en el bus de sesión: garantiza una sola bandeja por usuario y recibe el
//! `Recheck()` que manda la interfaz al terminar una transacción (`gekko_helper::tray`).

use gekko_helper::tray::{BUS_NAME, OBJECT_PATH};
use tokio::sync::mpsc::UnboundedSender;
use zbus::fdo::{RequestNameFlags, RequestNameReply};
use zbus::{Connection, interface};

use crate::Action;

struct TrayService {
    actions: UnboundedSender<Action>,
}

// El nombre tiene que ser literal para la macro: es `gekko_helper::tray::INTERFACE`.
#[interface(name = "org.gekko.bauh.Tray1")]
impl TrayService {
    /// Vuelve a buscar actualizaciones ya, sin esperar al siguiente intervalo.
    async fn recheck(&self) {
        let _ = self.actions.send(Action::Recheck);
    }
}

pub enum Claim {
    /// Somos la bandeja. La conexión tiene que seguir viva mientras corra.
    Ours(Connection),
    AlreadyRunning,
}

pub async fn claim(actions: UnboundedSender<Action>) -> zbus::Result<Claim> {
    let conn = zbus::connection::Builder::session()
        .serve_at(OBJECT_PATH, TrayService { actions })
        .build()
        .await?;
    // Se pide a mano: `Builder::name` no distingue «ya hay otra bandeja» de cualquier otro fallo.
    // Según la versión de zbus, el nombre ocupado llega como `NameTaken` o como respuesta `Exists`.
    let reply = conn
        .request_name_with_flags(BUS_NAME, RequestNameFlags::DO_NOT_QUEUE)
        .await;
    match reply {
        Ok(RequestNameReply::PrimaryOwner | RequestNameReply::AlreadyOwner) => {
            Ok(Claim::Ours(conn))
        }
        Ok(RequestNameReply::Exists | RequestNameReply::InQueue) | Err(zbus::Error::NameTaken) => {
            Ok(Claim::AlreadyRunning)
        }
        Err(err) => Err(err),
    }
}
