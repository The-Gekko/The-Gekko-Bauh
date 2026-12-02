//! Importar una `.AppImage` que el usuario ya tiene (por ejemplo, en Descargas).
//!
//! Igual que la versión Python: queda en `installed/<nombre>/` con su `data.json` (`imported`), un
//! `.desktop` en `~/.local/share/applications` y un symlink en `~/.local/bin`. Dos diferencias:
//! - se **copia**, no se mueve: el archivo del usuario se queda donde estaba;
//! - del interior solo se sacan el `.desktop` y el icono (`--appimage-extract <patrón>`), no todo.

use std::path::{Path, PathBuf};
use std::time::Duration;

/// Sacar dos archivos de la AppImage es rápido; si su runtime se cuelga, no se espera para siempre.
const EXTRACT_TIMEOUT: Duration = Duration::from_secs(60);
const SYSTEM_BIN_DIRS: [&str; 2] = ["/usr/bin", "/usr/local/bin"];

/// Nombre y versión deducidos del nombre del archivo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guess {
    pub name: String,
    pub version: Option<String>,
}

/// Partes que no son del nombre: arquitecturas y sistemas.
fn is_platform(token: &str) -> bool {
    matches!(
        token.to_ascii_lowercase().as_str(),
        "x86_64"
            | "x86-64"
            | "x86"
            | "64"
            | "amd64"
            | "aarch64"
            | "arm64"
            | "armhf"
            | "i386"
            | "i686"
            | "linux"
            | "linux64"
            | "appimage"
    )
}

/// `1.2.3`, `v25.04`, `2024.1`, `135`: empieza por dígito (o `v` + dígito) y es corta o lleva punto.
/// Un hash como `0005c790bd1b…` no cuenta.
fn as_version(token: &str) -> Option<&str> {
    let bare = token
        .strip_prefix(['v', 'V'])
        .filter(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
        .unwrap_or(token);
    let starts_with_digit = bare.starts_with(|c: char| c.is_ascii_digit());
    let looks_like_version = bare.contains('.') || bare.chars().all(|c| c.is_ascii_digit());
    (starts_with_digit && looks_like_version && bare.len() <= 24).then_some(bare)
}

/// `LocalSend-1.18.0-linux-x86-64.AppImage` → `LocalSend` y `1.18.0`;
/// `FreeCAD_1.1.4-Linux-x86_64-py311.AppImage` → `FreeCAD` y `1.1.4`.
pub fn guess_from_file_name(file: &str) -> Option<Guess> {
    let lower = file.to_ascii_lowercase();
    let stem = lower.strip_suffix(".appimage").map(|s| &file[..s.len()])?;
    if stem.is_empty() {
        return None;
    }
    // Cortes en `-` y `_`, conservando dónde empieza cada parte para recortar el nombre original.
    let mut name_end = stem.len();
    let mut version = None;
    let mut start = 0;
    for (i, c) in stem
        .char_indices()
        .chain(std::iter::once((stem.len(), '-')))
    {
        if c != '-' && c != '_' {
            continue;
        }
        let token = &stem[start..i];
        if start > 0 && (is_platform(token) || as_version(token).is_some()) {
            name_end = name_end.min(start - 1);
            // `x86_64` se corta en `_`: ese `64` es plataforma, no versión.
            if version.is_none() && !is_platform(token) {
                version = as_version(token).map(str::to_owned);
            }
        }
        start = i + 1;
    }
    let name = stem[..name_end].trim_matches(['-', '_']).to_owned();
    Some(Guess {
        name: if name.is_empty() {
            stem.to_owned()
        } else {
            name
        },
        version,
    })
}

/// `installed/<clave>`, con `-0`, `-1`… si ya existe (como la versión Python).
pub fn unique_dir(root: &Path, key: &str) -> PathBuf {
    let first = root.join(key);
    if !first.exists() {
        return first;
    }
    (0..)
        .map(|n| root.join(format!("{key}-{n}")))
        .find(|dir| !dir.exists())
        .unwrap_or(first)
}

/// Extensión según el contenido: PNG o SVG. Otra cosa no se usa como icono.
pub fn icon_extension(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some("png");
    }
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(512)]).to_ascii_lowercase();
    head.contains("<svg").then_some("svg")
}

fn quote_exec(path: &Path) -> String {
    let text = path.to_string_lossy();
    format!(
        "\"{}\"",
        text.replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('`', "\\`")
            .replace('$', "\\$")
    )
}

/// El `.desktop` de la AppImage, apuntando al archivo instalado: en cada `Exec=` el programa pasa a
/// ser la AppImage (se conservan los argumentos como `%U`), se quita `TryExec` (algunos escritorios
/// no muestran el icono con él) y `Icon=` apunta al icono copiado.
pub fn rewrite_desktop_entry(text: &str, file: &Path, icon: Option<&Path>) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("TryExec=") {
            continue;
        }
        if let Some(command) = trimmed.strip_prefix("Exec=") {
            let args = command
                .trim()
                .split_once(char::is_whitespace)
                .map(|(_, rest)| rest.trim())
                .unwrap_or("");
            out.push_str("Exec=");
            out.push_str(&quote_exec(file));
            if !args.is_empty() {
                out.push(' ');
                out.push_str(args);
            }
        } else if let (Some(icon), true) = (icon, trimmed.starts_with("Icon=")) {
            out.push_str("Icon=");
            out.push_str(&icon.to_string_lossy());
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }
    out
}

/// Lanzador mínimo para una AppImage que no trae `.desktop`.
pub fn minimal_desktop_entry(name: &str, file: &Path, icon: Option<&Path>) -> String {
    let mut out = format!(
        "[Desktop Entry]\nType=Application\nName={}\nExec={}\nTerminal=false\n",
        name.replace(['\n', '\r'], " "),
        quote_exec(file)
    );
    if let Some(icon) = icon {
        out.push_str(&format!("Icon={}\n", icon.to_string_lossy()));
    }
    out
}

/// Primer nombre libre para el symlink: que no exista ni en `bin_dir` ni en el sistema (no se tapa
/// un programa que ya está).
pub fn free_link_name(key: &str, bin_dir: &Path) -> Option<PathBuf> {
    [key.to_owned(), format!("{key}-appimage")]
        .into_iter()
        .find(|name| {
            std::iter::once(bin_dir.to_path_buf())
                .chain(SYSTEM_BIN_DIRS.iter().map(PathBuf::from))
                .all(|dir| std::fs::symlink_metadata(dir.join(name)).is_err())
        })
        .map(|name| bin_dir.join(name))
}

/// `appimage --appimage-extract <patrón>` en `work`: deja lo que coincida en `work/squashfs-root`.
/// Ejecuta el runtime de la propia AppImage (que es la que el usuario eligió instalar).
pub async fn extract(appimage: &Path, pattern: &str, work: &Path) -> bool {
    let child = tokio::process::Command::new(appimage)
        .arg("--appimage-extract")
        .arg(pattern)
        .current_dir(work)
        .env_clear()
        .env("PATH", "/usr/bin")
        .env("LANG", "C.UTF-8")
        .env("HOME", work)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .kill_on_drop(true)
        .status();
    matches!(
        tokio::time::timeout(EXTRACT_TIMEOUT, child).await,
        Ok(Ok(status)) if status.success()
    )
}

/// El `.desktop` de la raíz de lo extraído (el que define la AppImage).
pub fn top_level_desktop(root: &Path) -> Option<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(root)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "desktop") && p.is_file())
        .collect();
    found.sort();
    found.into_iter().next()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn guess(file: &str) -> (String, Option<String>) {
        let g = guess_from_file_name(file).unwrap();
        (g.name, g.version)
    }

    #[test]
    fn guesses_name_and_version() {
        let v = |s: &str| Some(s.to_owned());
        assert_eq!(
            guess("LocalSend-1.18.0-linux-x86-64.AppImage"),
            ("LocalSend".into(), v("1.18.0"))
        );
        assert_eq!(
            guess("FreeCAD_1.1.4-Linux-x86_64-py311.AppImage"),
            ("FreeCAD".into(), v("1.1.4"))
        );
        assert_eq!(
            guess("Obsidian-1.8.9.AppImage"),
            ("Obsidian".into(), v("1.8.9"))
        );
        assert_eq!(
            guess("Kdenlive-v25.04-x86_64.appimage"),
            ("Kdenlive".into(), v("25.04"))
        );
        assert_eq!(
            guess("appimagetool-x86_64.AppImage"),
            ("appimagetool".into(), None)
        );
        assert_eq!(
            guess("EpicGamesLauncher-x86_64-0005c790bd1b4c40a170ddcbb4519b8e.AppImage"),
            ("EpicGamesLauncher".into(), None),
            "un hash no es una versión"
        );
        assert_eq!(
            guess("Mission-Center-1.0.2.AppImage"),
            ("Mission-Center".into(), v("1.0.2"))
        );
        assert_eq!(guess("123.AppImage"), ("123".into(), None));
        assert_eq!(guess_from_file_name("app.tar.gz"), None);
        assert_eq!(guess_from_file_name(".AppImage"), None);
    }

    #[test]
    fn unique_dirs_like_python() {
        let root = std::env::temp_dir().join(format!("gekko-import-dirs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("app")).unwrap();
        assert_eq!(unique_dir(&root, "otra"), root.join("otra"));
        assert_eq!(unique_dir(&root, "app"), root.join("app-0"));
        std::fs::create_dir_all(root.join("app-0")).unwrap();
        assert_eq!(unique_dir(&root, "app"), root.join("app-1"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn icon_formats() {
        assert_eq!(icon_extension(b"\x89PNG\r\n\x1a\nresto"), Some("png"));
        assert_eq!(
            icon_extension(b"<?xml version=\"1.0\"?>\n<svg xmlns=..."),
            Some("svg")
        );
        assert_eq!(icon_extension(b"GIF89a"), None);
    }

    #[test]
    fn desktop_entry_points_to_the_installed_file() {
        let file =
            Path::new("/home/u/.local/share/gekko-bauh/appimage/installed/app/App 1.AppImage");
        let icon = Path::new("/home/u/.local/share/gekko-bauh/appimage/installed/app/logo.png");
        let original = "[Desktop Entry]\nName=App\nExec=AppRun --no-sandbox %U\nTryExec=AppRun\nIcon=app\n\n[Desktop Action new]\nExec=AppRun --new-window\n";
        let rewritten = rewrite_desktop_entry(original, file, Some(icon));
        assert_eq!(
            rewritten,
            format!(
                "[Desktop Entry]\nName=App\nExec=\"{}\" --no-sandbox %U\nIcon={}\n\n[Desktop Action new]\nExec=\"{}\" --new-window\n",
                file.display(),
                icon.display(),
                file.display()
            )
        );
        let minimal = minimal_desktop_entry("Mi\nApp", Path::new("/x/A$B.AppImage"), None);
        assert!(minimal.contains("Name=Mi App\n"));
        assert!(minimal.contains("Exec=\"/x/A\\$B.AppImage\"\n"));
    }

    #[test]
    fn link_names_never_hide_existing_programs() {
        let bin = std::env::temp_dir().join(format!("gekko-import-bin-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&bin);
        std::fs::create_dir_all(&bin).unwrap();
        assert_eq!(
            free_link_name("localsend", &bin),
            Some(bin.join("localsend"))
        );
        std::fs::write(bin.join("localsend"), b"").unwrap();
        assert_eq!(
            free_link_name("localsend", &bin),
            Some(bin.join("localsend-appimage"))
        );
        // `ls` existe en /usr/bin: nunca se tapa.
        assert_eq!(free_link_name("ls", &bin), Some(bin.join("ls-appimage")));
        let _ = std::fs::remove_dir_all(&bin);
    }
}
