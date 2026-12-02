//! Qué dice la bandeja: el texto de las actualizaciones y cuándo vale la pena avisar.

use std::collections::{BTreeMap, BTreeSet};

use gekko_core::{GemId, PackageUpdate};

/// Nombre de la fuente para el usuario. El AUR va aparte de los repos: se actualiza compilando.
fn source_label(update: &PackageUpdate) -> &'static str {
    match update.id.gem {
        GemId::Arch if update.id.origin == "aur" => "AUR",
        GemId::Arch => "Arch",
        GemId::Flatpak => "Flatpak",
        GemId::Eopkg => "Solus",
        GemId::AppImage => "AppImage",
        GemId::Github => "GitHub",
    }
}

/// «3 actualizaciones disponibles» (en el idioma del proceso) y, si vienen de más de una fuente, una línea por fuente.
pub fn text(updates: &[PackageUpdate]) -> String {
    let mut out = gekko_i18n::t!("tray-updates-available", count = updates.len());
    let mut by_source: BTreeMap<&str, usize> = BTreeMap::new();
    for update in updates {
        *by_source.entry(source_label(update)).or_default() += 1;
    }
    if by_source.len() > 1 {
        for (source, count) in by_source {
            out.push_str(&format!("\n• {source} ({count})"));
        }
    }
    out
}

/// Recuerda lo último que se anunció para no repetir el aviso en cada revisión.
#[derive(Debug, Default)]
pub struct Tracker {
    announced: BTreeSet<String>,
}

impl Tracker {
    /// Registra el resultado de una revisión. Devuelve `true` si apareció algo que no se había
    /// anunciado (un paquete nuevo o una versión nueva de uno que ya estaba): ahí toca avisar.
    pub fn observe(&mut self, updates: &[PackageUpdate]) -> bool {
        let current: BTreeSet<String> = updates.iter().map(key).collect();
        let is_new = !current.is_subset(&self.announced);
        self.announced = current;
        is_new
    }
}

fn key(update: &PackageUpdate) -> String {
    format!(
        "{}:{}:{}:{}",
        update.id.gem, update.id.origin, update.id.name, update.to_version
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use gekko_core::PackageId;

    fn up(gem: GemId, origin: &str, name: &str, to: &str) -> PackageUpdate {
        PackageUpdate {
            id: PackageId::new(gem, origin, name),
            from_version: "1".into(),
            to_version: to.into(),
        }
    }

    /// El idioma del proceso es global y lo fija el primer test que traduce algo, así que aquí se
    /// compara contra el mismo `t!`: lo que se prueba es el armado. Los plurales de cada idioma
    /// se prueban en `gekko-i18n` con un `Localizer` propio.
    #[test]
    fn text_counts_and_splits_by_source() {
        let count = |n: usize| gekko_i18n::t!("tray-updates-available", count = n);
        assert_eq!(text(&[up(GemId::Arch, "extra", "ffmpeg", "2")]), count(1));
        let updates = [
            up(GemId::Arch, "extra", "ffmpeg", "2"),
            up(GemId::Arch, "core", "glibc", "2"),
            up(GemId::Arch, "aur", "rustup-git", "2"),
            up(GemId::Flatpak, "system/flathub", "app/x/x86_64/stable", "2"),
        ];
        assert_eq!(
            text(&updates),
            format!("{}\n• AUR (1)\n• Arch (2)\n• Flatpak (1)", count(4))
        );
        // Una sola fuente: sin desglose.
        assert_eq!(text(&updates[..2]), count(2));
    }

    #[test]
    fn announces_only_what_is_new() {
        let mut tracker = Tracker::default();
        let a = up(GemId::Arch, "extra", "ffmpeg", "2");
        let b = up(GemId::Arch, "core", "glibc", "2");

        assert!(!tracker.observe(&[]), "sin actualizaciones no se avisa");
        assert!(tracker.observe(std::slice::from_ref(&a)));
        assert!(
            !tracker.observe(std::slice::from_ref(&a)),
            "lo mismo otra vez"
        );
        assert!(tracker.observe(&[a.clone(), b.clone()]), "apareció glibc");
        assert!(
            !tracker.observe(std::slice::from_ref(&b)),
            "se actualizó ffmpeg: no hay nada nuevo"
        );
        assert!(
            tracker.observe(&[up(GemId::Arch, "core", "glibc", "3")]),
            "glibc sacó otra versión antes de actualizar"
        );
        assert!(!tracker.observe(&[]));
        assert!(
            tracker.observe(&[a]),
            "volvió a salir después de quedar al día"
        );
    }
}
