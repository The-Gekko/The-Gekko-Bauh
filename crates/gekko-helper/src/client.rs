//! Cliente del helper root (`gekko-bauh-helper`, servicio D-Bus `org.gekko.Bauh1`), para las gems
//! que necesitan root: Arch (pacman) y Solus (eopkg).
//!
//! Reenvía la salida y el progreso de pacman al `TaskContext`, para que la interfaz los muestre en
//! vivo. Una transacción en marcha no se puede cancelar: interrumpir pacman a mitad de escribir
//! en disco puede dejar el sistema roto. Por eso `check_cancelled` se mira justo antes de llamar.

use crate::BUS_NAME;
use futures_util::StreamExt;
use gekko_core::{Error, Result, TaskContext};
use zbus::{Connection, proxy};

#[proxy(
    interface = "org.gekko.Bauh1.Transactions",
    default_service = "org.gekko.Bauh1",
    default_path = "/org/gekko/Bauh1"
)]
trait Transactions {
    fn install(&self, names: &[String], as_deps: bool, allow_removals: bool) -> zbus::Result<()>;
    fn remove(&self, names: &[String]) -> zbus::Result<()>;
    fn sys_upgrade(&self, ignore: &[String], allow_removals: bool) -> zbus::Result<()>;
    fn install_files(
        &self,
        paths: &[String],
        as_deps: bool,
        allow_removals: bool,
    ) -> zbus::Result<()>;

    fn eopkg_sync(&self) -> zbus::Result<()>;
    fn eopkg_install(&self, names: &[String]) -> zbus::Result<()>;
    fn eopkg_remove(&self, names: &[String]) -> zbus::Result<()>;
    fn eopkg_upgrade(&self, names: &[String]) -> zbus::Result<()>;

    #[zbus(signal)]
    fn log(&self, line: String) -> zbus::Result<()>;

    #[zbus(signal)]
    fn progress(&self, percent: u8) -> zbus::Result<()>;
}

pub enum Call<'a> {
    Install {
        names: &'a [String],
        as_deps: bool,
        allow_removals: bool,
    },
    InstallFiles {
        paths: &'a [String],
        as_deps: bool,
    },
    EopkgSync,
    EopkgInstall {
        names: &'a [String],
    },
    EopkgRemove {
        names: &'a [String],
    },
    EopkgUpgrade {
        names: &'a [String],
    },
    Remove {
        names: &'a [String],
    },
    SysUpgrade {
        ignore: &'a [String],
        allow_removals: bool,
    },
}

fn map_error(err: zbus::Error) -> Error {
    match err {
        zbus::Error::MethodError(name, message, _) => {
            let message = message.unwrap_or_default();
            match name.as_str() {
                "org.freedesktop.DBus.Error.AccessDenied" => Error::PermissionDenied,
                "org.freedesktop.DBus.Error.ServiceUnknown" => helper_missing(),
                _ => Error::Command {
                    command: "helper".into(),
                    message,
                },
            }
        }
        zbus::Error::FDO(fdo) => match *fdo {
            zbus::fdo::Error::AccessDenied(_) => Error::PermissionDenied,
            zbus::fdo::Error::ServiceUnknown(_) => helper_missing(),
            other => Error::Command {
                command: "helper".into(),
                message: other.to_string(),
            },
        },
        other => Error::Other(format!("helper: {other}")),
    }
}

fn helper_missing() -> Error {
    Error::Unsupported(format!(
        "el helper {BUS_NAME} no está instalado: hacen falta los archivos de data/dbus y data/polkit"
    ))
}

/// Ejecuta `call` en el helper y espera a que pacman termine.
pub async fn run(call: Call<'_>, ctx: &TaskContext) -> Result<()> {
    run_observed(call, ctx, |_, _| {}).await
}

/// Como `run`, y además pasa cada línea de salida a `observe` (con el contexto, para poner
/// subestados como «Instalando X»). Las líneas siguen llegando al log igual.
pub async fn run_observed<F>(call: Call<'_>, ctx: &TaskContext, mut observe: F) -> Result<()>
where
    F: FnMut(&TaskContext, &str) + Send + 'static,
{
    ctx.check_cancelled()?;
    let conn = Connection::system()
        .await
        .map_err(|err| Error::Other(format!("bus de sistema: {err}")))?;
    let proxy = TransactionsProxy::new(&conn).await.map_err(map_error)?;

    // Suscribirse antes de llamar: si no, se perderían las primeras líneas.
    let mut logs = proxy.receive_log().await.map_err(map_error)?;
    let mut progress = proxy.receive_progress().await.map_err(map_error)?;
    let log_ctx = ctx.clone();
    let forward_logs = tokio::spawn(async move {
        while let Some(signal) = logs.next().await {
            if let Ok(args) = signal.args() {
                observe(&log_ctx, &args.line);
                log_ctx.log(args.line);
            }
        }
    });
    let progress_ctx = ctx.clone();
    let forward_progress = tokio::spawn(async move {
        while let Some(signal) = progress.next().await {
            if let Ok(args) = signal.args() {
                progress_ctx.progress(Some(args.percent));
            }
        }
    });

    ctx.status("Esperando autorización");
    let result = match call {
        Call::Install {
            names,
            as_deps,
            allow_removals,
        } => proxy.install(names, as_deps, allow_removals).await,
        Call::InstallFiles { paths, as_deps } => proxy.install_files(paths, as_deps, false).await,
        Call::EopkgSync => proxy.eopkg_sync().await,
        Call::EopkgInstall { names } => proxy.eopkg_install(names).await,
        Call::EopkgRemove { names } => proxy.eopkg_remove(names).await,
        Call::EopkgUpgrade { names } => proxy.eopkg_upgrade(names).await,
        Call::Remove { names } => proxy.remove(names).await,
        Call::SysUpgrade {
            ignore,
            allow_removals,
        } => proxy.sys_upgrade(ignore, allow_removals).await,
    };

    // Dar un respiro para que lleguen las últimas señales antes de cortar el reenvío.
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    forward_logs.abort();
    forward_progress.abort();
    ctx.progress(None);
    result.map_err(map_error)
}
