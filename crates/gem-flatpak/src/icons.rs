//! Iconos de Flatpak, sin descargar nada: todo está ya en disco.
//!
//! 1. El que exporta la app instalada (`exports/share/icons/hicolor/…/apps/<id>.*`).
//! 2. El del catálogo del remoto (`appstream/<remoto>/<arch>/active/icons/<tamaño>/<id>.png`), que
//!    sirve también para lo que no está instalado (resultados de búsqueda).
//!
//! Se mira en la instalación del sistema (`/var/lib/flatpak`) y en la del usuario
//! (`~/.local/share/flatpak`).

use std::path::{Path, PathBuf};

use crate::refs::{Scope, valid_token};

const SYSTEM_ROOT: &str = "/var/lib/flatpak";
/// De mejor a peor: vectorial, luego el más grande que se ve bien en la lista.
const EXPORTED: [(&str, &str); 3] = [("scalable", "svg"), ("128x128", "png"), ("64x64", "png")];
const APPSTREAM_SIZES: [&str; 2] = ["128x128", "64x64"];

fn user_root() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share/flatpak"))
}

fn root(scope: Scope) -> Option<PathBuf> {
    match scope {
        Scope::System => Some(PathBuf::from(SYSTEM_ROOT)),
        Scope::User => user_root(),
    }
}

/// Primer icono que exista bajo `root` para la app `id` del remoto `remote`.
pub fn find_in(root: &Path, id: &str, remote: Option<&str>) -> Option<PathBuf> {
    if !valid_token(id) {
        return None;
    }
    let exported = root.join("exports/share/icons/hicolor");
    let candidates = EXPORTED
        .iter()
        .map(|(size, ext)| exported.join(size).join("apps").join(format!("{id}.{ext}")));
    let appstream = remote.filter(|r| valid_token(r)).map(|remote| {
        let base = root
            .join("appstream")
            .join(remote)
            .join(std::env::consts::ARCH)
            .join("active/icons");
        APPSTREAM_SIZES
            .iter()
            .map(move |size| base.join(size).join(format!("{id}.png")))
    });
    candidates
        .chain(appstream.into_iter().flatten())
        .find(|path| path.is_file())
}

/// Icono de una app instalada en `scope`.
pub fn for_installed(scope: Scope, id: &str, remote: &str) -> Option<String> {
    find_in(&root(scope)?, id, Some(remote)).map(|p| p.to_string_lossy().into_owned())
}

/// Icono de un resultado de búsqueda: no se sabe en qué instalación está el remoto, así que se
/// prueba en las dos.
pub fn for_search_hit(id: &str, remote: &str) -> Option<String> {
    [Scope::System, Scope::User]
        .into_iter()
        .filter_map(root)
        .find_map(|root| find_in(&root, id, Some(remote)))
        .map(|p| p.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_exported_then_appstream() {
        let root = std::env::temp_dir().join(format!("gekko-flatpak-icons-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let appstream = root
            .join("appstream/flathub")
            .join(std::env::consts::ARCH)
            .join("active/icons/128x128");
        std::fs::create_dir_all(&appstream).unwrap();
        std::fs::write(appstream.join("org.x.App.png"), b"png").unwrap();

        assert_eq!(
            find_in(&root, "org.x.App", Some("flathub")),
            Some(appstream.join("org.x.App.png"))
        );

        let exported = root.join("exports/share/icons/hicolor/scalable/apps");
        std::fs::create_dir_all(&exported).unwrap();
        std::fs::write(exported.join("org.x.App.svg"), b"svg").unwrap();
        assert_eq!(
            find_in(&root, "org.x.App", Some("flathub")),
            Some(exported.join("org.x.App.svg")),
            "el exportado por la app instalada gana"
        );

        assert_eq!(find_in(&root, "org.y.Otra", Some("flathub")), None);
        assert_eq!(find_in(&root, "../x", Some("flathub")), None);
        assert_eq!(
            find_in(&root, "org.x.App", Some("../..")),
            Some(exported.join("org.x.App.svg"))
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Contra lo instalado en este equipo: `cargo test -p gem-flatpak -- --ignored --nocapture`.
    #[test]
    #[ignore = "lee /var/lib/flatpak"]
    fn real_icons() {
        for r in crate::refs::list_installed()
            .unwrap()
            .iter()
            .filter(|r| r.is_app)
        {
            println!("{} → {:?}", r.id, for_installed(r.scope, &r.id, &r.remote));
        }
    }
}
