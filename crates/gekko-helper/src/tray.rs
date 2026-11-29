//! Nombres D-Bus de la bandeja (`gekko-bauh-tray`) y el aviso para que vuelva a buscar
//! actualizaciones.
//!
//! La bandeja vive en el bus de **sesión** con un nombre fijo, que además garantiza una sola bandeja
//! por usuario. Después de instalar, quitar o actualizar, la interfaz llama a `request_recheck()`
//! para que el icono deje de anunciar lo que ya se actualizó. En la versión Python esto era un
//! fichero vigilado cada 5 segundos.

use zbus::{Connection, proxy};

pub const BUS_NAME: &str = "org.gekko.bauh.Tray";
pub const OBJECT_PATH: &str = "/org/gekko/bauh/Tray";
pub const INTERFACE: &str = "org.gekko.bauh.Tray1";

#[proxy(
    interface = "org.gekko.bauh.Tray1",
    default_service = "org.gekko.bauh.Tray",
    default_path = "/org/gekko/bauh/Tray"
)]
trait Tray {
    fn recheck(&self) -> zbus::Result<()>;
}

/// Le pide a la bandeja que vuelva a buscar actualizaciones. Devuelve `false` si no hay bandeja
/// corriendo, que no es un error: la bandeja es opcional.
pub async fn request_recheck() -> zbus::Result<bool> {
    let conn = Connection::session().await?;
    let proxy = TrayProxy::new(&conn).await?;
    match proxy.recheck().await {
        Ok(()) => Ok(true),
        Err(zbus::Error::MethodError(name, _, _))
            if name.as_str() == "org.freedesktop.DBus.Error.ServiceUnknown" =>
        {
            Ok(false)
        }
        Err(err) => Err(err),
    }
}
