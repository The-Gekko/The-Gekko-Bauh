//! Helper root de gekko-bauh.
//!
//! Servicio D-Bus de sistema (`org.gekko.Bauh1`) que se activa bajo demanda, comprueba con polkit
//! que quien llama esté autorizado y ejecuta `/usr/bin/pacman` con argumentos cerrados (ver `ops`).
//! La app nunca ve la contraseña: la pide el agente de polkit del escritorio.
//!
//! Esta biblioteca solo tiene lo que comparten el helper y sus clientes (nombres D-Bus, validación,
//! lectura del progreso). El servicio en sí está en `main.rs`.

pub mod ops;

pub const BUS_NAME: &str = "org.gekko.Bauh1";
pub const OBJECT_PATH: &str = "/org/gekko/Bauh1";
pub const INTERFACE: &str = "org.gekko.Bauh1.Transactions";
/// Acción de polkit (`data/polkit/org.gekko.bauh.policy`).
pub const POLKIT_ACTION: &str = "org.gekko.bauh.transaction";

/// Porcentaje a partir de las líneas `( 3/12) instalando foo` que pacman escribe sin terminal.
pub fn progress_from_line(line: &str) -> Option<u8> {
    let rest = line.trim_start().strip_prefix('(')?;
    let (counts, _) = rest.split_once(')')?;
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
