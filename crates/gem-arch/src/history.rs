//! Historial de versiones de un paquete a partir de `/var/log/pacman.log`.
//!
//! Líneas que interesan (formato de pacman 6/7):
//! `[2026-11-20T10:31:02-0600] [ALPM] installed firefox (133.0-1)`
//! `[2026-11-25T09:12:44-0600] [ALPM] upgraded firefox (133.0-1 -> 133.0.3-1)`
//! `[2026-11-26T08:00:00-0600] [ALPM] downgraded firefox (133.0.3-1 -> 133.0-1)`
//! `[2026-11-27T08:00:00-0600] [ALPM] removed firefox (133.0-1)`

use gekko_core::HistoryEntry;

/// Devuelve las versiones por las que pasó `name`, de la más reciente a la más vieja.
/// `current` marca la entrada instalada hoy (la última, si coincide).
pub fn parse(log: &str, name: &str, current: Option<&str>) -> Vec<HistoryEntry> {
    let mut entries: Vec<HistoryEntry> = Vec::new();
    for line in log.lines() {
        let Some((date, action, pkg, versions)) = parse_line(line) else {
            continue;
        };
        if pkg != name {
            continue;
        }
        let version = match action {
            "installed" | "reinstalled" => versions,
            "upgraded" | "downgraded" => match versions.split_once(" -> ") {
                Some((_, new)) => new,
                None => continue,
            },
            _ => continue,
        };
        if entries.last().is_some_and(|e| e.version == version) {
            continue;
        }
        entries.push(HistoryEntry {
            version: version.to_string(),
            date: Some(date.to_string()),
            is_current: false,
        });
    }
    entries.reverse();
    if let (Some(first), Some(current)) = (entries.first_mut(), current)
        && first.version == current
    {
        first.is_current = true;
    }
    entries
}

/// `(fecha, acción, paquete, versiones)` de una línea `[ALPM]`.
fn parse_line(line: &str) -> Option<(&str, &str, &str, &str)> {
    let rest = line.strip_prefix('[')?;
    let (date, rest) = rest.split_once("] [ALPM] ")?;
    let (action, rest) = rest.split_once(' ')?;
    let (pkg, rest) = rest.split_once(" (")?;
    let versions = rest.strip_suffix(')')?;
    Some((date, action, pkg, versions))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "\
[2026-10-02T10:00:00-0600] [PACMAN] Running 'pacman -S firefox'
[2026-10-02T10:00:05-0600] [ALPM] installed firefox (132.0-1)
[2026-10-02T10:00:05-0600] [ALPM] installed firefox-i18n-es-mx (132.0-1)
[2026-11-20T10:31:02-0600] [ALPM] upgraded firefox (132.0-1 -> 133.0-1)
[2026-11-20T10:31:02-0600] [ALPM-SCRIPTLET] ==> algo
[2026-11-25T09:12:44-0600] [ALPM] upgraded firefox (133.0-1 -> 133.0.3-1)
[2026-11-26T08:00:00-0600] [ALPM] reinstalled firefox (133.0.3-1)
línea basura sin formato
";

    #[test]
    fn lists_versions_newest_first_and_marks_current() {
        let entries = parse(LOG, "firefox", Some("133.0.3-1"));
        let versions: Vec<_> = entries.iter().map(|e| e.version.as_str()).collect();
        assert_eq!(versions, ["133.0.3-1", "133.0-1", "132.0-1"]);
        assert!(entries[0].is_current);
        assert!(!entries[1].is_current);
        assert_eq!(entries[2].date.as_deref(), Some("2026-10-02T10:00:05-0600"));
    }

    #[test]
    fn does_not_match_packages_with_a_common_prefix() {
        let entries = parse(LOG, "firefox-i18n-es-mx", None);
        assert_eq!(entries.len(), 1);
        assert!(!entries[0].is_current);
    }

    #[test]
    fn downgrade_and_removal() {
        let log = "\
[2026-11-01T00:00:00-0600] [ALPM] installed mesa (24.3.1-1)
[2026-11-02T00:00:00-0600] [ALPM] downgraded mesa (24.3.1-1 -> 24.2.7-1)
[2026-11-03T00:00:00-0600] [ALPM] removed mesa (24.2.7-1)
";
        let versions: Vec<_> = parse(log, "mesa", None)
            .into_iter()
            .map(|e| e.version)
            .collect();
        assert_eq!(versions, ["24.2.7-1", "24.3.1-1"]);
    }
}
