//! `gekko-bauh-helper`: lo arranca D-Bus como root cuando un cliente llama a `org.gekko.Bauh1`
//! (ver `data/dbus/`), y termina solo tras un rato sin trabajo.

use gekko_helper::errors;
use gekko_helper::ops::{self, EopkgOp, Op};
use gekko_helper::{BUS_NAME, OBJECT_PATH, POLKIT_ACTION, progress_from_line};
use std::collections::HashMap;
use std::os::unix::fs::MetadataExt;
use std::process::{ExitCode, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::process::Command;
use tokio::sync::{Mutex, mpsc};
use zbus::Variant;
use zbus::object_server::SignalEmitter;
use zbus::{Connection, interface, message::Header, proxy};

const PACMAN: &str = "/usr/bin/pacman";
const EOPKG: &str = "/usr/bin/eopkg";
const PACMAN_LOCK: &str = "/var/lib/pacman/db.lck";
/// Sin transacciones durante este tiempo, el helper se cierra (D-Bus lo vuelve a lanzar si hace falta).
const IDLE_EXIT: Duration = Duration::from_secs(120);
/// Líneas de salida que se guardan para el mensaje de error si pacman falla.
const ERROR_TAIL: usize = 8;
/// `CheckAuthorization`: permite que polkit pregunte al usuario (pida la contraseña).
const POLKIT_ALLOW_USER_INTERACTION: u32 = 1;

/// Errores con nombre propio en D-Bus (`org.gekko.Bauh1.Error.*`, ver `gekko_helper::errors`). El
/// cliente los traduce; aquí solo va el detalle técnico, sin frases.
#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "org.gekko.Bauh1.Error")]
enum HelperError {
    #[zbus(error)]
    ZBus(zbus::Error),
    Busy(String),
    PacmanLocked(String),
    ToolMissing(String),
    NotAuthorized(String),
    Polkit(String),
    InvalidRequest(String),
    Spawn(String),
    CommandFailed(String),
}

#[proxy(
    interface = "org.freedesktop.PolicyKit1.Authority",
    default_service = "org.freedesktop.PolicyKit1",
    default_path = "/org/freedesktop/PolicyKit1/Authority"
)]
trait Authority {
    fn check_authorization(
        &self,
        subject: &(&str, HashMap<&str, Variant<'_>>),
        action_id: &str,
        details: HashMap<&str, &str>,
        flags: u32,
        cancellation_id: &str,
    ) -> zbus::Result<(bool, bool, HashMap<String, String>)>;
}

struct Helper {
    /// Una transacción a la vez: pacman no admite más y así no se pisan.
    busy: Arc<Mutex<()>>,
    last_activity: Arc<std::sync::Mutex<Instant>>,
}

impl Helper {
    fn touch(&self) {
        if let Ok(mut last) = self.last_activity.lock() {
            *last = Instant::now();
        }
    }

    async fn authorize(&self, conn: &Connection, header: &Header<'_>) -> Result<(), HelperError> {
        let sender = header
            .sender()
            .ok_or_else(|| HelperError::NotAuthorized("no sender".into()))?;
        let authority = AuthorityProxy::new(conn)
            .await
            .map_err(|err| HelperError::Polkit(err.to_string()))?;
        let subject = (
            "system-bus-name",
            HashMap::from([("name", Variant::from(sender.as_str()))]),
        );
        let (authorized, _, _) = authority
            .check_authorization(
                &subject,
                POLKIT_ACTION,
                HashMap::new(),
                POLKIT_ALLOW_USER_INTERACTION,
                "",
            )
            .await
            .map_err(|err| HelperError::Polkit(err.to_string()))?;
        if authorized {
            Ok(())
        } else {
            Err(HelperError::NotAuthorized(POLKIT_ACTION.into()))
        }
    }

    /// Una operación de pacman.
    async fn run(
        &self,
        conn: &Connection,
        header: &Header<'_>,
        emitter: &SignalEmitter<'_>,
        op: Op,
        allow_removals: bool,
    ) -> Result<(), HelperError> {
        // Validar antes de pedir la contraseña: una petición inválida no debe molestar al usuario.
        let args = ops::pacman_args(&op, allow_removals)
            .map_err(|err| HelperError::InvalidRequest(err.to_string()))?;
        let files = match &op {
            Op::InstallFiles { paths, .. } => paths.clone(),
            _ => Vec::new(),
        };
        self.execute(conn, header, emitter, PACMAN, args, files)
            .await
    }

    /// Una operación de eopkg.
    async fn run_eopkg(
        &self,
        conn: &Connection,
        header: &Header<'_>,
        emitter: &SignalEmitter<'_>,
        op: EopkgOp,
    ) -> Result<(), HelperError> {
        let args =
            ops::eopkg_args(&op).map_err(|err| HelperError::InvalidRequest(err.to_string()))?;
        self.execute(conn, header, emitter, EOPKG, args, Vec::new())
            .await
    }

    /// Autoriza con polkit y ejecuta `binary` con `args` ya validados, una transacción a la vez.
    async fn execute(
        &self,
        conn: &Connection,
        header: &Header<'_>,
        emitter: &SignalEmitter<'_>,
        binary: &str,
        args: Vec<String>,
        files: Vec<String>,
    ) -> Result<(), HelperError> {
        self.touch();
        if !std::path::Path::new(binary).exists() {
            return Err(HelperError::ToolMissing(binary.into()));
        }
        self.authorize(conn, header).await?;

        let _guard = self
            .busy
            .try_lock()
            .map_err(|_| HelperError::Busy(String::new()))?;
        if binary == PACMAN && std::path::Path::new(PACMAN_LOCK).exists() {
            return Err(HelperError::PacmanLocked(PACMAN_LOCK.into()));
        }
        ops::check_files_exist(&files)
            .map_err(|err| HelperError::InvalidRequest(err.to_string()))?;

        let result = run_command(binary, &args, emitter).await;
        self.touch();
        result
    }
}

async fn forward_lines<R: AsyncRead + Unpin>(reader: R, tx: mpsc::UnboundedSender<String>) {
    let mut lines = BufReader::new(reader).lines();
    while let Ok(Some(line)) = lines.next_line().await {
        if tx.send(line).is_err() {
            break;
        }
    }
}

async fn run_command(
    binary: &str,
    args: &[String],
    emitter: &SignalEmitter<'_>,
) -> Result<(), HelperError> {
    let mut child = Command::new(binary)
        .args(args)
        .env_clear()
        .env("PATH", "/usr/bin")
        .env("LANG", "C.UTF-8")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(false)
        .spawn()
        .map_err(|err| HelperError::Spawn(format!("{binary}\t{err}")))?;

    let (tx, mut rx) = mpsc::unbounded_channel();
    if let Some(stdout) = child.stdout.take() {
        tokio::spawn(forward_lines(stdout, tx.clone()));
    }
    if let Some(stderr) = child.stderr.take() {
        tokio::spawn(forward_lines(stderr, tx.clone()));
    }
    drop(tx);

    let mut tail: Vec<String> = Vec::with_capacity(ERROR_TAIL);
    while let Some(line) = rx.recv().await {
        if let Some(percent) = progress_from_line(&line) {
            let _ = Helper::progress(emitter, percent).await;
        }
        let _ = Helper::log(emitter, &line).await;
        if tail.len() == ERROR_TAIL {
            tail.remove(0);
        }
        tail.push(line);
    }

    let status = child
        .wait()
        .await
        .map_err(|err| HelperError::Spawn(format!("{binary}\t{err}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(HelperError::CommandFailed(errors::encode_failure(
            binary,
            &status.to_string(),
            &tail,
        )))
    }
}

#[interface(name = "org.gekko.Bauh1.Transactions")]
impl Helper {
    /// `pacman -S --needed [--asdeps] -- <names>`.
    async fn install(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] conn: &Connection,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
        names: Vec<String>,
        as_deps: bool,
        allow_removals: bool,
    ) -> Result<(), HelperError> {
        self.run(
            conn,
            &header,
            &emitter,
            Op::Install { names, as_deps },
            allow_removals,
        )
        .await
    }

    /// `pacman -R -- <names>`.
    async fn remove(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] conn: &Connection,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
        names: Vec<String>,
    ) -> Result<(), HelperError> {
        self.run(conn, &header, &emitter, Op::Remove { names }, false)
            .await
    }

    /// `pacman -Syu [--ignore <ignore>]`.
    async fn sys_upgrade(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] conn: &Connection,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
        ignore: Vec<String>,
        allow_removals: bool,
    ) -> Result<(), HelperError> {
        self.run(
            conn,
            &header,
            &emitter,
            Op::SysUpgrade { ignore },
            allow_removals,
        )
        .await
    }

    /// `pacman -U [--asdeps] -- <paths>` (paquetes construidos del AUR).
    async fn install_files(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] conn: &Connection,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
        paths: Vec<String>,
        as_deps: bool,
        allow_removals: bool,
    ) -> Result<(), HelperError> {
        self.run(
            conn,
            &header,
            &emitter,
            Op::InstallFiles { paths, as_deps },
            allow_removals,
        )
        .await
    }

    /// `eopkg ur --no-color`.
    async fn eopkg_sync(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] conn: &Connection,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) -> Result<(), HelperError> {
        self.run_eopkg(conn, &header, &emitter, EopkgOp::Sync).await
    }

    /// `eopkg it --no-color -y -- <names>`.
    async fn eopkg_install(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] conn: &Connection,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
        names: Vec<String>,
    ) -> Result<(), HelperError> {
        self.run_eopkg(conn, &header, &emitter, EopkgOp::Install { names })
            .await
    }

    /// `eopkg rmf --no-color -y -- <names>` (paquete y huérfanas).
    async fn eopkg_remove(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] conn: &Connection,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
        names: Vec<String>,
    ) -> Result<(), HelperError> {
        self.run_eopkg(conn, &header, &emitter, EopkgOp::Remove { names })
            .await
    }

    /// `eopkg up --no-color -y -- <names>`.
    async fn eopkg_upgrade(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] conn: &Connection,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
        names: Vec<String>,
    ) -> Result<(), HelperError> {
        self.run_eopkg(conn, &header, &emitter, EopkgOp::Upgrade { names })
            .await
    }

    /// Una línea de la salida de pacman o eopkg.
    #[zbus(signal)]
    async fn log(emitter: &SignalEmitter<'_>, line: &str) -> zbus::Result<()>;

    /// Avance de la transacción, 0–100.
    #[zbus(signal)]
    async fn progress(emitter: &SignalEmitter<'_>, percent: u8) -> zbus::Result<()>;
}

fn running_as_root() -> bool {
    std::fs::metadata("/proc/self").is_ok_and(|meta| meta.uid() == 0)
}

#[tokio::main]
async fn main() -> ExitCode {
    if !running_as_root() {
        eprintln!("gekko-bauh-helper debe ejecutarse como root (lo lanza D-Bus)");
        return ExitCode::FAILURE;
    }
    let last_activity = Arc::new(std::sync::Mutex::new(Instant::now()));
    let busy = Arc::new(Mutex::new(()));
    let helper = Helper {
        busy: Arc::clone(&busy),
        last_activity: Arc::clone(&last_activity),
    };
    // La conexión tiene que seguir viva mientras el helper atiende llamadas.
    let _conn = match zbus::connection::Builder::system()
        .name(BUS_NAME)
        .serve_at(OBJECT_PATH, helper)
        .build()
        .await
    {
        Ok(conn) => conn,
        Err(err) => {
            eprintln!("no se pudo registrar {BUS_NAME} en el bus de sistema: {err}");
            return ExitCode::FAILURE;
        }
    };

    loop {
        tokio::time::sleep(Duration::from_secs(15)).await;
        let idle = last_activity
            .lock()
            .map(|last| last.elapsed())
            .unwrap_or(IDLE_EXIT);
        if idle >= IDLE_EXIT && busy.try_lock().is_ok() {
            return ExitCode::SUCCESS;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zbus::DBusError;

    /// El cliente reconoce los errores por nombre: los del helper tienen que ser los de `errors`.
    #[test]
    fn error_names_match_the_shared_constants() {
        let cases = [
            (HelperError::Busy(String::new()), errors::BUSY),
            (
                HelperError::PacmanLocked(String::new()),
                errors::PACMAN_LOCKED,
            ),
            (
                HelperError::ToolMissing(String::new()),
                errors::TOOL_MISSING,
            ),
            (
                HelperError::NotAuthorized(String::new()),
                errors::NOT_AUTHORIZED,
            ),
            (HelperError::Polkit(String::new()), errors::POLKIT),
            (
                HelperError::InvalidRequest(String::new()),
                errors::INVALID_REQUEST,
            ),
            (HelperError::Spawn(String::new()), errors::SPAWN),
            (
                HelperError::CommandFailed(String::new()),
                errors::COMMAND_FAILED,
            ),
        ];
        for (error, name) in cases {
            assert_eq!(error.name().as_str(), name);
            assert!(name.starts_with(errors::PREFIX));
        }
    }
}
