//! AppImage que el usuario pidió no actualizar. Mismo archivo y formato que la versión Python:
//! `~/.config/gekko-bauh/appimage/updates_ignored.txt`, un nombre por línea.

use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};

pub fn default_path() -> PathBuf {
    gekko_core::config::config_dir()
        .unwrap_or_else(|| PathBuf::from("/tmp/gekko-bauh"))
        .join("appimage")
        .join("updates_ignored.txt")
}

pub fn read(path: &Path) -> io::Result<BTreeSet<String>> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(text
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_owned)
            .collect()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(BTreeSet::new()),
        Err(err) => Err(err),
    }
}

/// Escritura atómica (temporal + `rename`).
pub fn set(path: &Path, name: &str, ignore: bool) -> io::Result<()> {
    let mut names = read(path)?;
    let changed = if ignore {
        names.insert(name.to_owned())
    } else {
        names.remove(name)
    };
    if !changed {
        return Ok(());
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut body = names.into_iter().collect::<Vec<_>>().join("\n");
    body.push('\n');
    let tmp = path.with_extension("txt.tmp");
    std::fs::write(&tmp, body)?;
    std::fs::rename(tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_and_read() {
        let path = std::env::temp_dir()
            .join(format!("gekko-appimage-ignored-{}", std::process::id()))
            .join("updates_ignored.txt");
        let _ = std::fs::remove_file(&path);
        assert!(read(&path).unwrap().is_empty());
        set(&path, "Obsidian", true).unwrap();
        set(&path, "Krita", true).unwrap();
        set(&path, "Obsidian", false).unwrap();
        assert_eq!(
            read(&path).unwrap().into_iter().collect::<Vec<_>>(),
            ["Krita"]
        );
    }
}
