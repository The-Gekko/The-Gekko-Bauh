//! Importar una `.AppImage` que el usuario ya tiene (por ejemplo, en Descargas).
//!
//! Igual que la versión Python: queda en `installed/<nombre>/` con su `data.json` (`imported`), un
//! `.desktop` en `~/.local/share/applications` y un symlink en `~/.local/bin`. Dos diferencias:
//! - se **copia**, no se mueve: el archivo del usuario se queda donde estaba;
//! - del interior solo se sacan el `.desktop` y el icono (`--appimage-extract <patrón>`), no todo.

use std::path::{Component, Path, PathBuf};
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
pub fn is_platform(token: &str) -> bool {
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

/// Valor de `key` en el grupo `[Desktop Entry]`: no el de una acción (`[Desktop Action …]`) ni una
/// variante por idioma (`Name[es]=`).
fn desktop_entry_value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let mut in_main = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            in_main = line == "[Desktop Entry]";
        } else if in_main
            && let Some((k, v)) = line.split_once('=')
            && k.trim_end() == key
        {
            return Some(v.trim()).filter(|v| !v.is_empty());
        }
    }
    None
}

/// Un texto del `.desktop` que se puede guardar y mostrar tal cual: corto y sin controles.
fn plain(value: &str, max: usize) -> Option<String> {
    (value.chars().count() <= max && !value.chars().any(char::is_control)).then(|| value.to_owned())
}

/// El `Icon=` del grupo `[Desktop Entry]` (un nombre de tema o una ruta).
pub fn desktop_icon_name(text: &str) -> Option<String> {
    desktop_entry_value(text, "Icon").map(str::to_owned)
}

/// Nombre y versión que declara la propia AppImage en su `.desktop` (`Name=` y
/// `X-AppImage-Version=`): mejores que lo que se deduce del nombre del archivo.
pub fn desktop_metadata(text: &str) -> (Option<String>, Option<String>) {
    let name = desktop_entry_value(text, "Name").and_then(|v| plain(v, 80));
    let version = desktop_entry_value(text, "X-AppImage-Version")
        .and_then(|v| plain(v, 40))
        .filter(|v| !is_platform(v));
    (name, version)
}

/// El `.desktop` de la raíz de lo extraído (el que define la AppImage).
pub fn top_level_desktop(root: &Path) -> Option<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(root)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.extension().is_some_and(|e| e == "desktop")
                && std::fs::symlink_metadata(p).is_ok_and(|m| m.is_file() || m.is_symlink())
        })
        .collect();
    found.sort();
    found.into_iter().next()
}

/// Si `entry` es un enlace (muchas AppImage enlazan su `.desktop` a `usr/share/applications/…`), la
/// ruta relativa a la que apunta, solo si no sale de lo extraído: ni absoluta ni con `..`.
pub fn link_inside(entry: &Path) -> Option<PathBuf> {
    let target = std::fs::read_link(entry).ok()?;
    target
        .components()
        .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
        .then_some(target)
}

/// Lee `root/rel` (hasta `max` bytes) si, resueltos todos los enlaces, sigue dentro de `root`.
pub fn read_inside(root: &Path, rel: &Path, max: u64) -> Option<Vec<u8>> {
    let root = std::fs::canonicalize(root).ok()?;
    let path = std::fs::canonicalize(root.join(rel)).ok()?;
    let meta = std::fs::metadata(&path).ok()?;
    (path.starts_with(&root) && meta.is_file() && meta.len() <= max)
        .then(|| std::fs::read(path).ok())
        .flatten()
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
    fn metadata_comes_from_the_main_desktop_group() {
        let text = "[Desktop Entry]\nName[es]=Discordia\nName=Discord Phoenix\nX-AppImage-Version=0.1.0.2383\n\n[Desktop Action new]\nName=Nueva ventana\n";
        assert_eq!(
            desktop_metadata(text),
            (Some("Discord Phoenix".into()), Some("0.1.0.2383".into()))
        );
        let only_action = "[Desktop Action x]\nName=Acción\n[Desktop Entry]\nExec=app\n";
        assert_eq!(desktop_metadata(only_action), (None, None));
        let odd = "[Desktop Entry]\nName=\nX-AppImage-Version=x86_64\n";
        assert_eq!(
            desktop_metadata(odd),
            (None, None),
            "vacío o plataforma no cuentan"
        );
        let long = format!("[Desktop Entry]\nName={}\n", "a".repeat(81));
        assert_eq!(desktop_metadata(&long).0, None);
    }

    #[test]
    fn desktop_links_are_followed_only_inside_the_image() {
        let base = std::env::temp_dir().join(format!("gekko-links-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let root = base.join("squashfs-root");
        std::fs::create_dir_all(root.join("usr/share/applications")).unwrap();
        std::fs::write(
            root.join("usr/share/applications/app.desktop"),
            "[Desktop Entry]\n",
        )
        .unwrap();
        std::fs::write(base.join("fuera.desktop"), "secreto").unwrap();
        let link = |name: &str, target: &str| {
            let entry = root.join(name);
            std::os::unix::fs::symlink(target, &entry).unwrap();
            entry
        };
        let good = link("app.desktop", "usr/share/applications/app.desktop");
        let up = link("sube.desktop", "../fuera.desktop");
        let abs = link("abs.desktop", "/etc/hostname");

        assert_eq!(
            top_level_desktop(&root),
            Some(abs.clone()),
            "los enlaces cuentan"
        );
        let rel = link_inside(&good).unwrap();
        assert_eq!(
            read_inside(&root, &rel, 1024).as_deref(),
            Some(&b"[Desktop Entry]\n"[..])
        );
        assert_eq!(
            read_inside(&root, &rel, 4),
            None,
            "más grande que el límite"
        );
        assert_eq!(link_inside(&up), None);
        assert_eq!(link_inside(&abs), None);
        // Leído por su nombre, un enlace que sale de la raíz tampoco se sigue.
        assert_eq!(read_inside(&root, Path::new("sube.desktop"), 1024), None);
        assert_eq!(read_inside(&root, Path::new("abs.desktop"), 1024), None);
        let _ = std::fs::remove_dir_all(&base);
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
