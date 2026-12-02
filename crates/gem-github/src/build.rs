//! Compilar un repo clonado e instalar lo que produce, y poder deshacerlo después.
//!
//! Solo con gestores que saben desinstalar (como en la versión Python): PKGBUILD (`makepkg`, y el
//! paquete entra por el helper con `pacman -U`), pipx y `cargo install`. Compilar ejecuta código del
//! repo: siempre como el usuario, nunca como root, y solo tras una confirmación que muestra el comando.
//!
//! Lo instalado se anota en `~/.cache/gekko-bauh/github/installed.json`, con el mismo formato que la
//! versión Python, para poder desinstalarlo.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Pkgbuild,
    Pipx,
    Cargo,
}

impl Method {
    /// Valor guardado en el registro (el mismo que la versión Python).
    pub fn as_str(self) -> &'static str {
        match self {
            Method::Pkgbuild => "PKGBUILD",
            Method::Pipx => "Python (pipx)",
            Method::Cargo => "Cargo (Rust)",
        }
    }

    pub fn from_value(value: &str) -> Option<Self> {
        [Method::Pkgbuild, Method::Pipx, Method::Cargo]
            .into_iter()
            .find(|m| m.as_str() == value)
    }

    /// Herramienta que tiene que existir.
    pub fn tool(self) -> &'static str {
        match self {
            Method::Pkgbuild => "makepkg",
            Method::Pipx => "pipx",
            Method::Cargo => "cargo",
        }
    }

    /// Lo que se le muestra al usuario antes de compilar.
    pub fn command_line(self) -> &'static str {
        match self {
            Method::Pkgbuild => "makepkg -f -c --noconfirm --nocheck && pacman -U <*.pkg.tar.zst>",
            Method::Pipx => "pipx install --force .",
            Method::Cargo => "cargo install --path . --locked --force",
        }
    }
}

/// Método según los archivos de la raíz del repo. Los que sí saben desinstalar van primero: un
/// proyecto de Rust con un Makefile de conveniencia se compila con cargo.
pub fn detect(dir: &Path) -> Option<Method> {
    let has = |name: &str| dir.join(name).is_file();
    if has("PKGBUILD") {
        Some(Method::Pkgbuild)
    } else if has("pyproject.toml") || has("setup.py") {
        Some(Method::Pipx)
    } else if has("Cargo.toml") {
        Some(Method::Cargo)
    } else {
        None
    }
}

/// ¿Está `tool` en el `PATH` (o en `~/.cargo/bin`, donde rustup deja `cargo`)?
pub fn find_tool(tool: &str) -> Option<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|path| std::env::split_paths(&path).collect())
        .unwrap_or_default();
    if let Some(home) = std::env::var_os("HOME") {
        dirs.push(PathBuf::from(home).join(".cargo/bin"));
    }
    dirs.into_iter()
        .map(|dir| dir.join(tool))
        .find(|path| path.is_file())
}

/// Dependencias y nombres de paquete de `makepkg --printsrcinfo`. Las de `check` no hacen falta
/// (se compila con `--nocheck`); las de otra arquitectura, tampoco.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct SrcInfo {
    pub deps: Vec<String>,
    pub pkgnames: Vec<String>,
}

pub fn parse_srcinfo(text: &str, arch: &str) -> SrcInfo {
    let mut info = SrcInfo::default();
    let arch_depends = format!("depends_{arch}");
    let arch_makedepends = format!("makedepends_{arch}");
    for line in text.lines() {
        let Some((key, value)) = line.trim().split_once(" = ") else {
            continue;
        };
        let value = value.trim().to_owned();
        let is_dep = key == "depends"
            || key == "makedepends"
            || key == arch_depends
            || key == arch_makedepends;
        if key == "pkgname" {
            info.pkgnames.push(value);
        } else if is_dep && !info.deps.contains(&value) {
            info.deps.push(value);
        }
    }
    info
}

/// Lo que instaló pipx: `installed package black 23.1.0, installed using Python 3.11`.
pub fn pipx_installed(output: &str) -> Vec<String> {
    let mut names = Vec::new();
    for line in output.lines() {
        if let Some(rest) = line.split("installed package").nth(1)
            && let Some(name) = rest.split_whitespace().next()
            && !names.iter().any(|n| n == name)
        {
            names.push(name.to_owned());
        }
    }
    names
}

/// Lo que instaló cargo: ``Installed package `ripgrep v13.0.0` `` o `Installing ripgrep v13.0.0`.
pub fn cargo_installed(output: &str) -> Vec<String> {
    let mut names = Vec::new();
    for line in output.lines() {
        let line = line.trim();
        let rest = line
            .strip_prefix("Installed package")
            .or_else(|| line.strip_prefix("Replaced package"))
            .or_else(|| line.strip_prefix("Installing"))
            .or_else(|| line.strip_prefix("Replacing"));
        let Some(rest) = rest else { continue };
        let mut words = rest
            .trim()
            .trim_start_matches(['`', '\'', '"'])
            .split_whitespace();
        if let (Some(name), Some(version)) = (words.next(), words.next())
            && version.starts_with('v')
            && !name.contains('/')
            && !names.iter().any(|n| n == name)
        {
            names.push(name.to_owned());
        }
    }
    names
}

/// `name = "…"` de la sección `[package]` de un `Cargo.toml`.
pub fn cargo_package_name(toml: &str) -> Option<String> {
    let mut in_package = false;
    for line in toml.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_package = line == "[package]";
        } else if in_package
            && let Some(value) = line.strip_prefix("name")
            && let Some(value) = value.trim_start().strip_prefix('=')
        {
            return Some(value.trim().trim_matches(['"', '\'']).to_owned());
        }
    }
    None
}

/// Nombre de paquete válido para pasarle a `pipx uninstall`/`cargo uninstall`/`pacman -R`.
pub fn valid_artifact(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('-')
        && name.len() <= 128
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '+' | '@'))
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub build_method: Option<String>,
    #[serde(default)]
    pub artifacts: Vec<String>,
    #[serde(default)]
    pub clone_path: Option<String>,
    #[serde(default)]
    pub repo_url: Option<String>,
}

impl Entry {
    pub fn method(&self) -> Option<Method> {
        self.build_method.as_deref().and_then(Method::from_value)
    }
}

fn cache_root() -> PathBuf {
    std::env::var_os("XDG_CACHE_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join("gekko-bauh/github")
}

/// Donde `makepkg` deja paquetes, fuentes y `src/` de `dueño/repo` (la clave ya está validada).
pub fn work_dir(key: &str) -> PathBuf {
    cache_root().join("build").join(key)
}

pub fn registry_path() -> PathBuf {
    cache_root().join("installed.json")
}

pub fn read_registry(path: &Path) -> BTreeMap<String, Entry> {
    std::fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

/// Escritura atómica; `None` quita la entrada.
pub fn set_entry(path: &Path, key: &str, entry: Option<Entry>) -> std::io::Result<()> {
    let mut registry = read_registry(path);
    match entry {
        Some(entry) => {
            registry.insert(key.to_owned(), entry);
        }
        None => {
            if registry.remove(key).is_none() {
                return Ok(());
            }
        }
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(&registry)?)?;
    std::fs::rename(tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("gekko-gh-build-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn detects_supported_methods_in_order() {
        let dir = temp("detect");
        assert_eq!(detect(&dir), None);
        std::fs::write(dir.join("Makefile"), "").unwrap();
        assert_eq!(
            detect(&dir),
            None,
            "un Makefile solo no se sabe desinstalar"
        );
        std::fs::write(dir.join("Cargo.toml"), "").unwrap();
        assert_eq!(detect(&dir), Some(Method::Cargo));
        std::fs::write(dir.join("pyproject.toml"), "").unwrap();
        assert_eq!(detect(&dir), Some(Method::Pipx));
        std::fs::write(dir.join("PKGBUILD"), "").unwrap();
        assert_eq!(detect(&dir), Some(Method::Pkgbuild));
        for method in [Method::Pkgbuild, Method::Pipx, Method::Cargo] {
            assert_eq!(Method::from_value(method.as_str()), Some(method));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn srcinfo_deps_for_this_arch_only() {
        let text = "pkgbase = pfetch\n\tpkgver = 1\n\tmakedepends = git\n\tdepends = bash\n\tcheckdepends = bats\n\tdepends_x86_64 = lib32-x\n\tdepends_aarch64 = arm-only\n\tdepends = bash\n\npkgname = pfetch\n\npkgname = pfetch-docs\n";
        assert_eq!(
            parse_srcinfo(text, "x86_64"),
            SrcInfo {
                deps: vec!["git".into(), "bash".into(), "lib32-x".into()],
                pkgnames: vec!["pfetch".into(), "pfetch-docs".into()],
            }
        );
    }

    #[test]
    fn artifacts_from_tool_output() {
        assert_eq!(
            pipx_installed(
                "  installed package black 23.1.0, installed using Python 3.11\n  These apps are now globally available\n    - black\n"
            ),
            ["black"]
        );
        assert_eq!(
            cargo_installed(
                "  Installing ripgrep v13.0.0 (/home/u/repos/ripgrep)\n   Compiling x v1\n  Installed package `ripgrep v13.0.0` (executable `rg`)\n"
            ),
            ["ripgrep"]
        );
        assert_eq!(
            cargo_package_name(
                "[workspace]\nname = \"no\"\n[package]\nname = \"fd-find\"\nversion = \"9\"\n"
            )
            .as_deref(),
            Some("fd-find")
        );
        assert!(valid_artifact("python-black"));
        assert!(!valid_artifact("--all"));
        assert!(!valid_artifact("a b"));
    }

    #[test]
    fn registry_round_trip_in_python_format() {
        let path = temp("registry").join("installed.json");
        let python = r#"{"owner/repo": {"artifacts": ["rg"], "build_method": "Cargo (Rust)", "clone_path": "/x", "repo_url": "https://github.com/owner/repo"}}"#;
        std::fs::write(&path, python).unwrap();
        let registry = read_registry(&path);
        assert_eq!(registry["owner/repo"].method(), Some(Method::Cargo));
        assert_eq!(registry["owner/repo"].artifacts, ["rg"]);

        set_entry(
            &path,
            "a/b",
            Some(Entry {
                build_method: Some(Method::Pipx.as_str().into()),
                artifacts: vec!["b".into()],
                ..Entry::default()
            }),
        )
        .unwrap();
        set_entry(&path, "owner/repo", None).unwrap();
        let registry = read_registry(&path);
        assert_eq!(registry.keys().collect::<Vec<_>>(), ["a/b"]);
    }
}
