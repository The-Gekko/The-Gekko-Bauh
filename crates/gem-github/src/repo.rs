//! Dónde viven los clones y cómo se leen sin lanzar `git`.
//!
//! El formato es el de la versión Python: `<repos_dir>/<dueño>/<repo>` (y el formato plano viejo
//! `<repos_dir>/<repo>`). `repos_dir` sale de `~/.config/gekko-bauh/github.yml` si está, y si no es
//! `~/.local/share/gekko-bauh/github/repos`. La desinstalación borra el clon entero, así que toda
//! ruta que salga de datos remotos se valida componente por componente.

use std::path::{Path, PathBuf};

const FORBIDDEN: [&str; 3] = [".", "..", ".git"];

/// Dueño o nombre de repositorio usable como parte de una ruta: lo que GitHub permite
/// (letras, dígitos, `-`, `_`, `.`), sin empezar por punto ni guion.
pub fn valid_component(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 100
        && !FORBIDDEN.contains(&value)
        && value
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric())
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

/// `dueño/repo` desde una URL de GitHub (https o ssh) o el texto `dueño/repo` tal cual.
pub fn parse_github(text: &str) -> Option<(String, String)> {
    let text = text.trim().trim_end_matches('/');
    let rest = text
        .strip_prefix("https://github.com/")
        .or_else(|| text.strip_prefix("http://github.com/"))
        .or_else(|| text.strip_prefix("https://www.github.com/"))
        .or_else(|| text.strip_prefix("git@github.com:"))
        .or_else(|| text.strip_prefix("ssh://git@github.com/"))
        .unwrap_or(text);
    let mut parts = rest.split('/');
    let owner = parts.next()?;
    let repo = parts.next()?;
    let repo = repo.strip_suffix(".git").unwrap_or(repo);
    // Una URL puede seguir (`/tree/main`…); el texto suelto no.
    if rest.len() == text.len() && parts.next().is_some() {
        return None;
    }
    (valid_component(owner) && valid_component(repo)).then(|| (owner.to_owned(), repo.to_owned()))
}

pub fn clone_url(owner: &str, repo: &str) -> String {
    format!("https://github.com/{owner}/{repo}.git")
}

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

/// `repos_dir: /ruta` de `github.yml` (clave de primer nivel; el resto del YAML no hace falta).
pub fn repos_dir_from_yaml(text: &str) -> Option<PathBuf> {
    let value = text
        .lines()
        .find_map(|line| line.strip_prefix("repos_dir:"))?
        .trim()
        .trim_matches(|c| c == '"' || c == '\'');
    if value.is_empty() || value == "null" || value == "~" {
        return None;
    }
    let path = match value.strip_prefix("~/") {
        Some(rest) => home()?.join(rest),
        None => PathBuf::from(value),
    };
    path.is_absolute().then_some(path)
}

pub fn repos_dir() -> Option<PathBuf> {
    let configured = gekko_core::config::config_dir()
        .and_then(|dir| std::fs::read_to_string(dir.join("github.yml")).ok())
        .and_then(|text| repos_dir_from_yaml(&text));
    configured.or_else(|| Some(home()?.join(".local/share/gekko-bauh/github/repos")))
}

/// Un clon encontrado: `key` es su ruta relativa a `repos_dir` (`dueño/repo` o `repo`), que es el
/// nombre del paquete.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clone {
    pub key: String,
    pub path: PathBuf,
}

fn is_clone(path: &Path) -> bool {
    path.join(".git").exists()
}

fn sorted_dirs(dir: &Path) -> Vec<(String, PathBuf)> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out: Vec<(String, PathBuf)> = entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|e| Some((e.file_name().into_string().ok()?, e.path())))
        .filter(|(name, _)| !name.starts_with('.'))
        .collect();
    out.sort();
    out
}

pub fn list(root: &Path) -> Vec<Clone> {
    let mut out = Vec::new();
    for (first, path) in sorted_dirs(root) {
        if is_clone(&path) {
            out.push(Clone { key: first, path });
            continue;
        }
        for (second, sub) in sorted_dirs(&path) {
            if is_clone(&sub) {
                out.push(Clone {
                    key: format!("{first}/{second}"),
                    path: sub,
                });
            }
        }
    }
    out
}

/// El clon de `key`, solo si `key` es `repo` o `dueño/repo` con componentes válidos.
pub fn find(root: &Path, key: &str) -> Option<Clone> {
    let parts: Vec<&str> = key.split('/').collect();
    if parts.is_empty() || parts.len() > 2 || !parts.iter().all(|p| valid_component(p)) {
        return None;
    }
    let path = parts.iter().fold(root.to_path_buf(), |acc, p| acc.join(p));
    is_clone(&path).then(|| Clone {
        key: key.to_owned(),
        path,
    })
}

/// Ruta donde se clona `dueño/repo`.
pub fn target(root: &Path, owner: &str, repo: &str) -> Option<PathBuf> {
    (valid_component(owner) && valid_component(repo)).then(|| root.join(owner).join(repo))
}

/// URL del remoto `origin` de `.git/config`.
pub fn origin_url(path: &Path) -> Option<String> {
    let config = std::fs::read_to_string(path.join(".git/config")).ok()?;
    let mut in_origin = false;
    for line in config.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_origin = line == "[remote \"origin\"]";
        } else if in_origin && let Some(value) = line.strip_prefix("url") {
            return Some(value.trim_start().strip_prefix('=')?.trim().to_owned());
        }
    }
    None
}

/// Rama actual según `.git/HEAD` (`None` si está en un commit suelto).
pub fn branch(path: &Path) -> Option<String> {
    let head = std::fs::read_to_string(path.join(".git/HEAD")).ok()?;
    head.trim()
        .strip_prefix("ref: refs/heads/")
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn components_and_urls() {
        assert!(valid_component("The-Gekko"));
        assert!(valid_component("bauh.rs"));
        for bad in ["", ".", "..", ".git", "-x", ".hidden", "a/b", "a b"] {
            assert!(!valid_component(bad), "{bad:?}");
        }
        let expected = Some(("The-Gekko".to_owned(), "The-Gekko-Bauh".to_owned()));
        for text in [
            "The-Gekko/The-Gekko-Bauh",
            "https://github.com/The-Gekko/The-Gekko-Bauh",
            "https://github.com/The-Gekko/The-Gekko-Bauh.git",
            "https://github.com/The-Gekko/The-Gekko-Bauh/tree/master",
            "git@github.com:The-Gekko/The-Gekko-Bauh.git",
        ] {
            assert_eq!(parse_github(text), expected, "{text}");
        }
        for text in [
            "rust gui",
            "a/b/c",
            "https://gitlab.com/a/b",
            "../x",
            "a/..",
        ] {
            assert_eq!(parse_github(text), None, "{text}");
        }
        assert_eq!(clone_url("a", "b"), "https://github.com/a/b.git");
    }

    #[test]
    fn repos_dir_from_python_config() {
        assert_eq!(
            repos_dir_from_yaml("check_updates: true\nrepos_dir: /srv/repos\n"),
            Some(PathBuf::from("/srv/repos"))
        );
        assert_eq!(repos_dir_from_yaml("repos_dir: null\n"), None);
        assert_eq!(repos_dir_from_yaml("repos_dir: relativo\n"), None);
        assert_eq!(repos_dir_from_yaml("clone_only: true\n"), None);
    }

    #[test]
    fn lists_nested_and_flat_clones_and_reads_git_metadata() {
        let root = std::env::temp_dir().join(format!("gekko-github-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let nested = root.join("owner/repo");
        let flat = root.join("viejo");
        for (dir, url) in [
            (&nested, "https://github.com/owner/repo.git"),
            (&flat, "git@github.com:otro/viejo.git"),
        ] {
            std::fs::create_dir_all(dir.join(".git")).unwrap();
            std::fs::write(
                dir.join(".git/config"),
                format!("[core]\n\tbare = false\n[remote \"origin\"]\n\turl = {url}\n\tfetch = +refs/heads/*:refs/remotes/origin/*\n"),
            )
            .unwrap();
            std::fs::write(dir.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
        }
        std::fs::create_dir_all(root.join("owner/no-es-clon")).unwrap();

        let clones = list(&root);
        let keys: Vec<&str> = clones.iter().map(|c| c.key.as_str()).collect();
        assert_eq!(keys, ["owner/repo", "viejo"]);
        assert_eq!(
            origin_url(&nested).as_deref(),
            Some("https://github.com/owner/repo.git")
        );
        assert_eq!(branch(&flat).as_deref(), Some("main"));
        assert_eq!(find(&root, "owner/repo").map(|c| c.path), Some(nested));
        assert_eq!(find(&root, "../owner/repo"), None);
        assert_eq!(find(&root, "owner/no-es-clon"), None);
        let _ = std::fs::remove_dir_all(&root);
    }
}
