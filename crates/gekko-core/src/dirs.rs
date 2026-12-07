//! Directorios base del usuario según XDG. Una variable vacía o con ruta relativa se ignora (así lo
//! pide la especificación): nunca se escribe en el directorio actual.

use std::ffi::OsString;
use std::path::PathBuf;

/// `$XDG_CACHE_HOME` o `~/.cache` (y `/tmp` si no hay ni `HOME`).
pub fn cache_home() -> PathBuf {
    base(
        std::env::var_os("XDG_CACHE_HOME"),
        std::env::var_os("HOME"),
        ".cache",
    )
    .unwrap_or_else(|| PathBuf::from("/tmp"))
}

/// `$XDG_CONFIG_HOME` o `~/.config`; `None` si no hay ni `HOME`.
pub fn config_home() -> Option<PathBuf> {
    base(
        std::env::var_os("XDG_CONFIG_HOME"),
        std::env::var_os("HOME"),
        ".config",
    )
}

fn base(value: Option<OsString>, home: Option<OsString>, fallback: &str) -> Option<PathBuf> {
    value
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| {
            home.map(PathBuf::from)
                .filter(|h| h.is_absolute())
                .map(|h| h.join(fallback))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_or_relative_values_are_ignored() {
        let os = |s: &str| Some(OsString::from(s));
        assert_eq!(
            base(os("/c"), os("/h"), ".cache"),
            Some(PathBuf::from("/c"))
        );
        assert_eq!(
            base(os(""), os("/h"), ".cache"),
            Some(PathBuf::from("/h/.cache"))
        );
        assert_eq!(
            base(os("rel"), os("/h"), ".cache"),
            Some(PathBuf::from("/h/.cache"))
        );
        assert_eq!(
            base(None, os("/h"), ".config"),
            Some(PathBuf::from("/h/.config"))
        );
        assert_eq!(base(None, os(""), ".cache"), None);
        assert_eq!(base(None, None, ".cache"), None);
    }
}
