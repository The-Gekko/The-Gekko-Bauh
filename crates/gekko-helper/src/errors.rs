//! Los errores del helper viajan por D-Bus con un **nombre** fijo y un detalle técnico, no con una
//! frase: el helper corre como root con un entorno mínimo y no sabe en qué idioma está el usuario.
//! El cliente (`client::map_error`) convierte cada nombre en un mensaje traducido.
//!
//! El helper (`main.rs`) los declara con `#[derive(zbus::DBusError)]`: el nombre es este prefijo
//! más el de la variante, y un test comprueba que coincidan con estas constantes.

pub const PREFIX: &str = "org.gekko.Bauh1.Error";
/// Ya hay una transacción en curso en el helper.
pub const BUSY: &str = "org.gekko.Bauh1.Error.Busy";
/// `/var/lib/pacman/db.lck` existe: otro programa está usando pacman.
pub const PACMAN_LOCKED: &str = "org.gekko.Bauh1.Error.PacmanLocked";
/// El binario (`/usr/bin/eopkg`…) no existe. Detalle: la ruta.
pub const TOOL_MISSING: &str = "org.gekko.Bauh1.Error.ToolMissing";
/// polkit no autorizó (contraseña cancelada o sin agente de polkit).
pub const NOT_AUTHORIZED: &str = "org.gekko.Bauh1.Error.NotAuthorized";
/// polkit no respondió. Detalle: el error.
pub const POLKIT: &str = "org.gekko.Bauh1.Error.Polkit";
/// La petición no pasó la validación (no debería pasar: el cliente valida antes). Detalle técnico.
pub const INVALID_REQUEST: &str = "org.gekko.Bauh1.Error.InvalidRequest";
/// No se pudo lanzar el binario. Detalle: `binario\terror`.
pub const SPAWN: &str = "org.gekko.Bauh1.Error.Spawn";
/// El binario terminó con error. Detalle: `binario\testado` y, en las líneas siguientes, las
/// últimas líneas de su salida.
pub const COMMAND_FAILED: &str = "org.gekko.Bauh1.Error.CommandFailed";

/// `binario\testado\nsalida…`
pub fn encode_failure(binary: &str, status: &str, tail: &[String]) -> String {
    let mut out = format!("{binary}\t{status}");
    for line in tail {
        out.push('\n');
        out.push_str(line);
    }
    out
}

/// Lo contrario de `encode_failure`: `(binario, estado, salida)`. También sirve para `SPAWN`
/// (`binario\terror`, sin salida).
pub fn decode_failure(detail: &str) -> (&str, &str, &str) {
    let (head, tail) = detail.split_once('\n').unwrap_or((detail, ""));
    let (binary, status) = head.split_once('\t').unwrap_or(("", head));
    (binary, status, tail)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failures_round_trip() {
        let tail = vec!["error: target not found: x".to_owned(), "otra".to_owned()];
        let encoded = encode_failure("/usr/bin/pacman", "exit status: 1", &tail);
        assert_eq!(
            decode_failure(&encoded),
            (
                "/usr/bin/pacman",
                "exit status: 1",
                "error: target not found: x\notra"
            )
        );
        assert_eq!(
            decode_failure("/usr/bin/eopkg\tNo such file"),
            ("/usr/bin/eopkg", "No such file", "")
        );
        assert_eq!(decode_failure("sin formato"), ("", "sin formato", ""));
    }
}
