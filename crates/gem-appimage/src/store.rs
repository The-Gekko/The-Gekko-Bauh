//! Las AppImage instaladas, en el mismo formato y lugar que la versión Python, para que lo que ya
//! tenías instalado aparezca tal cual:
//!
//! - `~/.local/share/gekko-bauh/appimage/installed/<nombre>/` con el `.AppImage`, `data.json` y el icono;
//! - `~/.local/share/applications/bauh_appimage_<nombre>.desktop`;
//! - un symlink en `~/.local/bin` (el que diga `data.json`).

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

const DATA_FILE: &str = "data.json";

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

/// Raíz de las instaladas. La versión Python no respeta `XDG_DATA_HOME`: aquí tampoco, para que
/// las dos vean lo mismo.
pub fn install_root() -> Option<PathBuf> {
    Some(home()?.join(".local/share/gekko-bauh/appimage/installed"))
}

pub fn applications_dir() -> Option<PathBuf> {
    Some(home()?.join(".local/share/applications"))
}

/// Donde van los symlinks (`~/.local/bin`), como en la versión Python.
pub fn bin_dir() -> Option<PathBuf> {
    Some(home()?.join(".local/bin"))
}

/// `data.json`. Los campos que no se usan aquí se conservan al reescribirlo.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Record {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url_download: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repository: Option<String>,
    #[serde(default)]
    pub imported: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub symlink: Option<String>,
    /// URL fija de la que se actualiza (la pone el usuario; ver `update::UpdateInfo::FixedUrl`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub update_url: Option<String>,
    /// A dónde llevaba esa URL cuando se instaló lo que hay: URL final (sin query), ETag y tamaño.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub update_fingerprint: Option<String>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Una instalada: su directorio (cuyo nombre es el id del paquete), su `data.json` y el archivo.
#[derive(Debug, Clone)]
pub struct Installed {
    pub key: String,
    pub dir: PathBuf,
    pub record: Record,
    pub file: Option<PathBuf>,
}

/// `Mi App` → `mi-app`: el nombre de directorio, de `.desktop` y de symlink que usa Python.
pub fn clean_name(name: &str) -> String {
    name.trim()
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("-")
}

/// La clave es el nombre de un directorio dentro de la raíz: nada de `/`, `.` ni `..`.
pub fn valid_key(key: &str) -> bool {
    !key.is_empty() && key != "." && key != ".." && !key.contains('/') && !key.contains('\0')
}

/// El `.AppImage` del directorio: el de la raíz primero; si no, el primero de las subcarpetas
/// (en orden alfabético, para que dos lecturas den lo mismo). Igual que la versión Python.
pub fn find_appimage_file(dir: &Path) -> Option<PathBuf> {
    fn walk(dir: &Path, depth: usize, found: &mut Vec<(usize, PathBuf)>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() && depth < 4 {
                walk(&path, depth + 1, found);
            } else if kind.is_file()
                && path
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("appimage"))
            {
                found.push((depth, path));
            }
        }
    }
    let mut found = Vec::new();
    walk(dir, 0, &mut found);
    found.sort();
    found.into_iter().next().map(|(_, path)| path)
}

pub fn read_record(dir: &Path) -> Option<Record> {
    let text = std::fs::read_to_string(dir.join(DATA_FILE)).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn write_record(dir: &Path, record: &Record) -> std::io::Result<()> {
    let tmp = dir.join(format!(".{DATA_FILE}.tmp"));
    std::fs::write(&tmp, serde_json::to_vec(record)?)?;
    std::fs::rename(tmp, dir.join(DATA_FILE))
}

pub fn list(root: &Path) -> Vec<Installed> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut out: Vec<Installed> = entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|entry| {
            let key = entry.file_name().into_string().ok()?;
            let dir = entry.path();
            let record = read_record(&dir)?;
            let file = find_appimage_file(&dir);
            Some(Installed {
                key,
                dir,
                record,
                file,
            })
        })
        .collect();
    out.sort_by(|a, b| a.key.cmp(&b.key));
    out
}

pub fn find(root: &Path, key: &str) -> Option<Installed> {
    if !valid_key(key) {
        return None;
    }
    let dir = root.join(key);
    let record = read_record(&dir)?;
    let file = find_appimage_file(&dir);
    Some(Installed {
        key: key.to_owned(),
        dir,
        record,
        file,
    })
}

pub fn desktop_entry_path(apps_dir: &Path, record: &Record) -> PathBuf {
    apps_dir.join(format!(
        "bauh_appimage_{}.desktop",
        clean_name(&record.name)
    ))
}

/// El symlink de `data.json`, solo si de verdad es un symlink que apunta dentro de `dir`: un
/// `data.json` alterado no puede hacer que se borre otra cosa.
pub fn own_symlink(installed: &Installed) -> Option<PathBuf> {
    let link = PathBuf::from(installed.record.symlink.as_deref()?);
    let meta = std::fs::symlink_metadata(&link).ok()?;
    if !meta.file_type().is_symlink() {
        return None;
    }
    let target = std::fs::read_link(&link).ok()?;
    target.starts_with(&installed.dir).then_some(link)
}

/// Quita la instalada: el symlink (si es nuestro), el `.desktop` y el directorio.
pub fn remove(installed: &Installed, apps_dir: &Path) -> std::io::Result<()> {
    if let Some(link) = own_symlink(installed) {
        std::fs::remove_file(link)?;
    }
    match std::fs::remove_file(desktop_entry_path(apps_dir, &installed.record)) {
        Ok(()) => {}
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(err) => return Err(err),
    }
    std::fs::remove_dir_all(&installed.dir)
}

/// Pone `icon` en las líneas `Icon=` del `.desktop` (o la añade tras `[Desktop Entry]` si no hay).
pub fn set_desktop_icon(entry: &Path, icon: &Path) -> std::io::Result<()> {
    let text = match std::fs::read_to_string(entry) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(err) => return Err(err),
    };
    let line = format!("Icon={}", icon.to_string_lossy());
    let has_icon = text.lines().any(|l| l.trim_start().starts_with("Icon="));
    let mut out = String::with_capacity(text.len() + line.len());
    for current in text.lines() {
        if current.trim_start().starts_with("Icon=") {
            out.push_str(&line);
        } else {
            out.push_str(current);
        }
        out.push('\n');
        if !has_icon && current.trim() == "[Desktop Entry]" {
            out.push_str(&line);
            out.push('\n');
        }
    }
    if out != text {
        let tmp = entry.with_extension("desktop.tmp");
        std::fs::write(&tmp, out)?;
        std::fs::rename(tmp, entry)?;
    }
    Ok(())
}

/// Cambia la ruta del archivo en el `.desktop` (al actualizar, el nombre del archivo suele cambiar).
pub fn retarget_desktop_entry(entry: &Path, old: &Path, new: &Path) -> std::io::Result<()> {
    let text = match std::fs::read_to_string(entry) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(err) => return Err(err),
    };
    let updated = text.replace(&*old.to_string_lossy(), &new.to_string_lossy());
    if updated != text {
        let tmp = entry.with_extension("desktop.tmp");
        std::fs::write(&tmp, updated)?;
        std::fs::rename(tmp, entry)?;
    }
    Ok(())
}

/// Hace que el symlink (si es nuestro) apunte al archivo nuevo.
pub fn retarget_symlink(installed: &Installed, new: &Path) -> std::io::Result<()> {
    let Some(link) = own_symlink(installed) else {
        return Ok(());
    };
    let tmp = link.with_extension("gekko-tmp");
    let _ = std::fs::remove_file(&tmp);
    std::os::unix::fs::symlink(new, &tmp)?;
    std::fs::rename(tmp, link)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("gekko-appimage-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// El `data.json` real que dejó la versión Python para Epic Games Launcher.
    const PYTHON_RECORD: &str = r#"{"name": "EpicGamesLauncher", "version": "x86_64", "icon_path": "/x/logo.png", "categories": ["Imported", "Game"], "imported": true, "install_dir": "/x", "symlink": "/home/u/.local/bin/epicgameslauncher"}"#;

    #[test]
    fn reads_python_records_and_keeps_unknown_fields() {
        let record: Record = serde_json::from_str(PYTHON_RECORD).unwrap();
        assert_eq!(record.name, "EpicGamesLauncher");
        assert!(record.imported);
        assert_eq!(record.extra["categories"][1], "Game");

        let back: serde_json::Value = serde_json::to_value(&record).unwrap();
        let original: serde_json::Value = serde_json::from_str(PYTHON_RECORD).unwrap();
        assert_eq!(back, original, "reescribirlo no pierde nada");
    }

    #[test]
    fn names_and_keys() {
        assert_eq!(clean_name("  Mi   App "), "mi-app");
        assert!(valid_key("epicgameslauncher"));
        for bad in ["", ".", "..", "a/b", "../x"] {
            assert!(!valid_key(bad), "{bad:?}");
        }
    }

    #[test]
    fn lists_finds_and_removes_safely() {
        let root = temp("root");
        let apps = temp("apps");
        let bin = temp("bin");
        let dir = root.join("mi-app");
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        std::fs::write(dir.join("sub/Otra.AppImage"), b"").unwrap();
        std::fs::write(dir.join("Mi-App-1.0.AppImage"), b"").unwrap();
        let link = bin.join("mi-app");
        std::os::unix::fs::symlink(dir.join("Mi-App-1.0.AppImage"), &link).unwrap();
        let record = Record {
            name: "Mi App".into(),
            version: Some("1.0".into()),
            symlink: Some(link.to_string_lossy().into()),
            ..Record::default()
        };
        write_record(&dir, &record).unwrap();
        std::fs::write(desktop_entry_path(&apps, &record), "Exec=x\n").unwrap();
        // Un directorio sin data.json no cuenta.
        std::fs::create_dir_all(root.join("basura")).unwrap();

        let all = list(&root);
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].key, "mi-app");
        assert_eq!(
            all[0].file.as_deref(),
            Some(dir.join("Mi-App-1.0.AppImage").as_path()),
            "el de la raíz gana al de la subcarpeta"
        );
        assert!(find(&root, "../root").is_none());

        // Un symlink que no apunta a nuestro directorio no se toca.
        let foreign = bin.join("ajeno");
        std::os::unix::fs::symlink("/usr/bin/true", &foreign).unwrap();
        let mut tampered = all[0].clone();
        tampered.record.symlink = Some(foreign.to_string_lossy().into());
        assert_eq!(own_symlink(&tampered), None);

        remove(&all[0], &apps).unwrap();
        assert!(!dir.exists());
        assert!(!link.exists());
        assert!(!desktop_entry_path(&apps, &record).exists());
        assert!(std::fs::symlink_metadata(&foreign).is_ok());
    }

    #[test]
    fn retargets_desktop_entry_and_symlink() {
        let root = temp("retarget");
        let dir = root.join("app");
        std::fs::create_dir_all(&dir).unwrap();
        let old = dir.join("App-1.AppImage");
        let new = dir.join("App-2.AppImage");
        std::fs::write(&new, b"").unwrap();
        let entry = root.join("bauh_appimage_app.desktop");
        std::fs::write(&entry, format!("Exec=\"{}\" %U\n", old.display())).unwrap();
        retarget_desktop_entry(&entry, &old, &new).unwrap();
        assert_eq!(
            std::fs::read_to_string(&entry).unwrap(),
            format!("Exec=\"{}\" %U\n", new.display())
        );

        let link = root.join("app-link");
        std::os::unix::fs::symlink(&old, &link).unwrap();
        let installed = Installed {
            key: "app".into(),
            dir: dir.clone(),
            record: Record {
                name: "App".into(),
                symlink: Some(link.to_string_lossy().into()),
                ..Record::default()
            },
            file: Some(old),
        };
        retarget_symlink(&installed, &new).unwrap();
        assert_eq!(std::fs::read_link(&link).unwrap(), new);
    }
}
