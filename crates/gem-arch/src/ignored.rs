//! Paquetes que el usuario pidió no actualizar desde gekko-bauh.
//!
//! Se guarda en el mismo archivo y formato que la versión Python
//! (`~/.config/gekko-bauh/arch/updates_ignored.txt`, un nombre por línea), así que la lista
//! se conserva al cambiar de versión. Es independiente de `IgnorePkg` de `pacman.conf`.

use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};

pub fn default_path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    base.join("gekko-bauh")
        .join("arch")
        .join("updates_ignored.txt")
}

/// Lee la lista; si el archivo no existe, está vacía.
pub fn read(path: &Path) -> io::Result<BTreeSet<String>> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(text
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(BTreeSet::new()),
        Err(err) => Err(err),
    }
}

/// Añade o quita `name` y guarda. La escritura es atómica (archivo temporal + `rename`), para no
/// dejar la lista a medias si se corta la luz.
pub fn set(path: &Path, name: &str, ignore: bool) -> io::Result<()> {
    let mut names = read(path)?;
    let changed = if ignore {
        names.insert(name.to_string())
    } else {
        names.remove(name)
    };
    if !changed {
        return Ok(());
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut text = String::new();
    for name in &names {
        text.push_str(name);
        text.push('\n');
    }
    let tmp = path.with_extension("txt.tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_file(test: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("gem-arch-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir.join("arch").join("updates_ignored.txt")
    }

    #[test]
    fn missing_file_is_an_empty_list() {
        assert!(read(&temp_file("missing")).unwrap().is_empty());
    }

    #[test]
    fn add_and_remove_keep_the_python_format() {
        let path = temp_file("roundtrip");
        set(&path, "linux", true).unwrap();
        set(&path, "firefox", true).unwrap();
        set(&path, "firefox", true).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "firefox\nlinux\n");
        set(&path, "linux", false).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "firefox\n");
        let _ = std::fs::remove_dir_all(path.parent().unwrap().parent().unwrap());
    }

    #[test]
    fn reads_files_written_by_python_with_blank_lines() {
        let path = temp_file("python");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "mesa\n\n  yay-bin \n").unwrap();
        let names: Vec<_> = read(&path).unwrap().into_iter().collect();
        assert_eq!(names, ["mesa", "yay-bin"]);
        let _ = std::fs::remove_dir_all(path.parent().unwrap().parent().unwrap());
    }
}
