//! La revisión de actualizaciones corre en un proceso hijo (`gekko-bauh-tray --check`).
//!
//! Hacerla en el mismo proceso dejaba la bandeja en ~110 MB para siempre: libalpm carga las bases
//! de datos de los repos y libflatpak su caché, y glibc no le devuelve esa memoria al sistema. El
//! hijo hace el trabajo, imprime una línea por actualización y termina; la bandeja se queda en
//! unos pocos MB.
//!
//! Formato de cada línea: `gem \t origen \t nombre \t versión_actual \t versión_nueva`. Ningún campo
//! puede traer tabuladores ni saltos de línea (son nombres de paquete y versiones).

use std::process::{ExitCode, Stdio};
use std::time::Duration;

use gekko_core::{GemId, PackageId, PackageUpdate};

/// Opción con la que la bandeja se relanza a sí misma para revisar.
pub const FLAG: &str = "--check";
/// Un `-Sy` lento o un remoto de Flatpak caído no deben dejar la revisión colgada para siempre.
const CHILD_TIMEOUT: Duration = Duration::from_secs(10 * 60);

pub fn format_line(update: &PackageUpdate) -> String {
    format!(
        "{}\t{}\t{}\t{}\t{}",
        update.id.gem, update.id.origin, update.id.name, update.from_version, update.to_version
    )
}

pub fn parse_line(line: &str) -> Option<PackageUpdate> {
    let mut fields = line.split('\t');
    let gem = fields.next()?;
    let gem = GemId::ALL.into_iter().find(|g| g.as_str() == gem)?;
    let (origin, name, from, to) = (
        fields.next()?,
        fields.next()?,
        fields.next()?,
        fields.next()?,
    );
    if fields.next().is_some() || name.is_empty() {
        return None;
    }
    Some(PackageUpdate {
        id: PackageId::new(gem, origin, name),
        from_version: from.into(),
        to_version: to.into(),
    })
}

/// Lo que hace el hijo: revisar con las gems reales e imprimir el resultado.
pub fn run_child() -> ExitCode {
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(err) => {
            eprintln!("{err}");
            return ExitCode::FAILURE;
        }
    };
    let result = runtime.block_on(async {
        let backend = gekko_gems::backend().await?;
        backend.updates().await
    });
    match result {
        Ok(updates) => {
            for update in &updates {
                println!("{}", format_line(update));
            }
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("{err}");
            ExitCode::FAILURE
        }
    }
}

/// Lo que hace la bandeja: lanzar al hijo y leer lo que imprimió.
pub async fn in_child() -> Result<Vec<PackageUpdate>, String> {
    let exe = std::env::current_exe().map_err(|err| err.to_string())?;
    let child = tokio::process::Command::new(exe)
        .arg(FLAG)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|err| err.to_string())?;
    let output = tokio::time::timeout(CHILD_TIMEOUT, child.wait_with_output())
        .await
        .map_err(|_| gekko_i18n::t!("tray-check-timeout"))?
        .map_err(|err| err.to_string())?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(match stderr.lines().last() {
            Some(reason) => reason.trim().to_owned(),
            None => gekko_i18n::t!("tray-check-failed-silently"),
        });
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(parse_line)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_round_trip() {
        let update = PackageUpdate {
            id: PackageId::new(
                GemId::Flatpak,
                "system/flathub",
                "app/org.x.App/x86_64/stable",
            ),
            from_version: "1.0".into(),
            to_version: "1.1".into(),
        };
        assert_eq!(parse_line(&format_line(&update)), Some(update));
    }

    #[test]
    fn rejects_malformed_lines() {
        for bad in [
            "",
            "arch\textra\tffmpeg\t1",
            "arch\textra\tffmpeg\t1\t2\textra",
            "nada\textra\tffmpeg\t1\t2",
            "arch\textra\t\t1\t2",
        ] {
            assert_eq!(parse_line(bad), None, "{bad:?}");
        }
    }
}
