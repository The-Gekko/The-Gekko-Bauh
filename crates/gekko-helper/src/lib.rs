//! Helper root de gekko-bauh.
//!
//! Servicio D-Bus de sistema (`org.gekko.Bauh1`) que se activa bajo demanda, comprueba con polkit
//! que quien llama esté autorizado y ejecuta `/usr/bin/pacman` con argumentos cerrados (ver `ops`).
//! La app nunca ve la contraseña: la pide el agente de polkit del escritorio.
//!
//! Esta biblioteca tiene lo que comparten el helper y sus clientes: nombres D-Bus, validación,
//! lectura del progreso y el cliente (`client`). El servicio en sí está en `main.rs`.

pub mod client;
pub mod errors;
pub mod ops;
pub mod tray;

pub const BUS_NAME: &str = "org.gekko.Bauh1";
pub const OBJECT_PATH: &str = "/org/gekko/Bauh1";
pub const INTERFACE: &str = "org.gekko.Bauh1.Transactions";
/// Acción de polkit (`data/polkit/org.gekko.bauh.policy`).
pub const POLKIT_ACTION: &str = "org.gekko.bauh.transaction";

/// Porcentaje a partir de las líneas de avance: `( 3/12) installing foo` de pacman sin terminal, o
/// `Installed 3 / 12` de eopkg.
pub fn progress_from_line(line: &str) -> Option<u8> {
    let line = line.trim_start();
    let counts = match line.strip_prefix('(') {
        Some(rest) => rest.split_once(')')?.0,
        None => line.strip_prefix("Installed ")?,
    };
    let (done, total) = counts.split_once('/')?;
    let done: u32 = done.trim().parse().ok()?;
    let total: u32 = total.trim().parse().ok()?;
    if total == 0 || done > total {
        return None;
    }
    u8::try_from(done * 100 / total).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_pacman_step_counters() {
        assert_eq!(progress_from_line("( 3/12) installing foo"), Some(25));
        assert_eq!(progress_from_line("(12/12) upgrading bar"), Some(100));
        assert_eq!(progress_from_line("Installed 1 / 4"), Some(25));
        assert_eq!(progress_from_line("Installed discord"), None);
        assert_eq!(
            progress_from_line("(1/1) checking keys in keyring"),
            Some(100)
        );
        assert_eq!(
            progress_from_line("  (1/4) Arming ConditionNeedsUpdate..."),
            Some(25)
        );
    }

    #[test]
    fn ignores_other_lines() {
        for line in [
            "resolving dependencies...",
            "(a/b) x",
            "(0/0) x",
            "(5/2) x",
            ":: Proceed?",
            "",
        ] {
            assert_eq!(progress_from_line(line), None, "{line:?}");
        }
    }
}
