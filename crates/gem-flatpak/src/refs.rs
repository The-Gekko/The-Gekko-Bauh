//! Identificadores de Flatpak y su lectura con libflatpak.
//!
//! - `PackageId.name` es el ref completo, `app/org.mozilla.firefox/x86_64/stable`: es lo único que
//!   distingue dos ramas o dos arquitecturas de la misma app, y es lo que pide `flatpak`.
//! - `PackageId.origin` es `<instalación>/<remoto>`, p. ej. `system/flathub` o `user/flathub`.
//!
//! libflatpak corre en el proceso, con el idioma del usuario. Por eso aquí no aparecen las
//! actualizaciones fantasma de `.Locale` que tenía la versión Python: venían de ejecutar `flatpak` con
//! `LANG=C`, y así flatpak creía que se querían las traducciones de todos los idiomas.
//!
//! Bloqueante (libflatpak no es `Send`): se llama dentro de `spawn_blocking`.

use libflatpak::gio::Cancellable;
use libflatpak::prelude::*;
use libflatpak::{Installation, RefKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Scope {
    System,
    User,
}

impl Scope {
    pub fn as_str(self) -> &'static str {
        match self {
            Scope::System => "system",
            Scope::User => "user",
        }
    }

    /// Opción de `flatpak` para esta instalación.
    pub fn flag(self) -> &'static str {
        match self {
            Scope::System => "--system",
            Scope::User => "--user",
        }
    }
}

/// `system/flathub` → `(System, "flathub")`.
pub fn parse_origin(origin: &str) -> Option<(Scope, &str)> {
    let (scope, remote) = origin.split_once('/')?;
    let scope = match scope {
        "system" => Scope::System,
        "user" => Scope::User,
        _ => return None,
    };
    valid_token(remote).then_some((scope, remote))
}

pub fn origin(scope: Scope, remote: &str) -> String {
    format!("{}/{remote}", scope.as_str())
}

/// Nombre de remoto o parte de un ref: lo que se le pasa a `flatpak` en la línea de órdenes.
/// Letras, números y `._-`, sin empezar por `-` (no puede colarse como opción).
pub fn valid_token(token: &str) -> bool {
    !token.is_empty()
        && !token.starts_with('-')
        && token
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

/// `app/org.mozilla.firefox/x86_64/stable`, validado parte por parte.
pub fn valid_ref(full: &str) -> bool {
    let parts: Vec<&str> = full.split('/').collect();
    parts.len() == 4
        && matches!(parts[0], "app" | "runtime")
        && parts[1..].iter().all(|p| valid_token(p))
}

/// Ref parcial `org.freedesktop.Platform.VulkanLayer.OBSVkCapture//24.08`: lo que sale de una
/// búsqueda, que no dice si es app o runtime. `flatpak install` lo resuelve solo.
pub fn valid_partial_ref(partial: &str) -> bool {
    partial
        .split_once("//")
        .is_some_and(|(id, branch)| valid_token(id) && valid_token(branch))
}

/// Ref completo o parcial: lo que acepta `flatpak install`.
pub fn valid_install_ref(r: &str) -> bool {
    valid_ref(r) || valid_partial_ref(r)
}

/// Las extensiones de traducciones y depuración no son algo que el usuario instale o quite: van
/// con su app o runtime, y `flatpak update` las actualiza junto con ellos.
pub fn is_hidden_extension(id: &str) -> bool {
    id.ends_with(".Locale") || id.ends_with(".Debug")
}

/// Lo que interesa de un ref instalado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installed {
    pub scope: Scope,
    pub full_ref: String,
    pub id: String,
    pub is_app: bool,
    pub branch: String,
    pub remote: String,
    pub name: Option<String>,
    pub summary: Option<String>,
    pub version: Option<String>,
    pub license: Option<String>,
    pub commit: Option<String>,
    pub latest_commit: Option<String>,
    pub installed_size: u64,
    pub eol: Option<String>,
}

impl Installed {
    /// Versión para mostrar: la de AppStream o, si no hay, el inicio del commit.
    pub fn display_version(&self) -> String {
        self.version
            .clone()
            .or_else(|| self.commit.as_deref().map(short_commit))
            .unwrap_or_else(|| "-".into())
    }
}

pub fn short_commit(commit: &str) -> String {
    commit.chars().take(10).collect()
}

fn installations() -> Result<Vec<(Scope, Installation)>, String> {
    let none = None::<&Cancellable>;
    let mut out = Vec::new();
    match Installation::new_system(none) {
        Ok(inst) => out.push((Scope::System, inst)),
        Err(err) => {
            return Err(gekko_i18n::t!(
                "flatpak-system-installation",
                error = err.to_string()
            ));
        }
    }
    // La de usuario no existe hasta que se usa por primera vez: no es un error.
    if let Ok(inst) = Installation::new_user(none) {
        out.push((Scope::User, inst));
    }
    Ok(out)
}

fn to_installed(scope: Scope, r: &libflatpak::InstalledRef) -> Option<Installed> {
    let id = r.name()?.to_string();
    Some(Installed {
        scope,
        full_ref: r.format_ref()?.to_string(),
        is_app: r.kind() == RefKind::App,
        branch: r.branch()?.to_string(),
        remote: r.origin()?.to_string(),
        name: r.appdata_name().map(|s| s.to_string()),
        summary: r.appdata_summary().map(|s| s.to_string()),
        version: r.appdata_version().map(|s| s.to_string()),
        license: r.appdata_license().map(|s| s.to_string()),
        commit: r.commit().map(|s| s.to_string()),
        latest_commit: r.latest_commit().map(|s| s.to_string()),
        installed_size: r.installed_size(),
        eol: r.eol().map(|s| s.to_string()),
        id,
    })
}

/// Todo lo instalado en las dos instalaciones, sin las extensiones `.Locale`/`.Debug`.
pub fn list_installed() -> Result<Vec<Installed>, String> {
    let mut out = Vec::new();
    for (scope, inst) in installations()? {
        let refs = inst
            .list_installed_refs(None::<&Cancellable>)
            .map_err(|err| format!("{}: {err}", scope.as_str()))?;
        out.extend(refs.iter().filter_map(|r| to_installed(scope, r)));
    }
    out.retain(|r| !is_hidden_extension(&r.id));
    Ok(out)
}

/// Refs con actualización (consulta los remotos: necesita red). Incluye las extensiones ocultas:
/// quien actualiza las pasa a `flatpak update` junto con lo elegido.
pub fn list_updates() -> Result<Vec<Installed>, String> {
    let mut out = Vec::new();
    for (scope, inst) in installations()? {
        let refs = inst
            .list_installed_refs_for_update(None::<&Cancellable>)
            .map_err(|err| format!("{}: {err}", scope.as_str()))?;
        out.extend(refs.iter().filter_map(|r| to_installed(scope, r)));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origins_round_trip() {
        assert_eq!(
            parse_origin("system/flathub"),
            Some((Scope::System, "flathub"))
        );
        assert_eq!(
            parse_origin("user/flathub-beta"),
            Some((Scope::User, "flathub-beta"))
        );
        assert_eq!(origin(Scope::User, "flathub"), "user/flathub");
        for bad in [
            "flathub",
            "root/flathub",
            "system/--x",
            "system/a b",
            "system/",
        ] {
            assert_eq!(parse_origin(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn refs_are_validated_part_by_part() {
        assert!(valid_ref("app/org.mozilla.firefox/x86_64/stable"));
        assert!(valid_ref("runtime/org.gnome.Platform/x86_64/47"));
        for bad in [
            "org.mozilla.firefox",
            "app/org.mozilla.firefox/x86_64",
            "app/--system/x86_64/stable",
            "app/a;rm/x86_64/stable",
            "other/a/b/c",
            "app/a/b/c/d",
        ] {
            assert!(!valid_ref(bad), "{bad:?}");
        }
    }

    #[test]
    fn partial_refs_from_search() {
        let partial = "org.freedesktop.Platform.VulkanLayer.OBSVkCapture//24.08";
        assert!(valid_partial_ref(partial));
        assert!(valid_install_ref(partial));
        assert!(valid_install_ref("app/org.mozilla.firefox/x86_64/stable"));
        assert!(!valid_install_ref("--x//stable"));
        assert!(!valid_install_ref("a//"));
    }

    #[test]
    fn hides_locale_and_debug_extensions() {
        assert!(is_hidden_extension("org.gnome.Platform.Locale"));
        assert!(is_hidden_extension("org.mozilla.firefox.Debug"));
        assert!(!is_hidden_extension("org.mozilla.firefox"));
    }

    /// Contra el sistema real: `cargo test -p gem-flatpak -- --ignored --nocapture`.
    #[test]
    #[ignore = "lee las instalaciones de Flatpak del sistema"]
    fn lists_real_installations() {
        let installed = list_installed().unwrap();
        println!("{} refs instalados", installed.len());
        for r in installed.iter().filter(|r| r.is_app).take(5) {
            println!(
                "  {} {} [{}] {}",
                r.full_ref,
                r.display_version(),
                origin(r.scope, &r.remote),
                r.name.as_deref().unwrap_or("-")
            );
        }
        assert!(installed.iter().all(|r| valid_ref(&r.full_ref)));
        assert!(!installed.iter().any(|r| is_hidden_extension(&r.id)));
    }
}
