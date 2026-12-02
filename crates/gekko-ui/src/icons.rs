//! Carga y caché de iconos de paquetes (`Package.icon`) para GTK4 sin bloquear la lista.
//!
//! - Si `Package.icon` empieza por `/`, se decodifica en segundo plano con `gdk::Texture`
//!   y se guarda en una caché en memoria (con semáforo para no saturar hilos al listar).
//! - Si no empieza por `/`, se busca en el tema de iconos del sistema (`gtk4::Image::from_icon_name`).
//! - Si falta o no carga, se muestra el icono genérico de la fuente (`GemId`).

use gekko_core::{GemId, Package};
use gtk4::gdk;
use gtk4::glib;
use gtk4::prelude::*;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use tokio::sync::Semaphore;

/// Límite de decodificaciones concurrentes de archivos de icono en segundo plano.
static DECODE_LIMIT: Semaphore = Semaphore::const_new(8);

/// Caché global de texturas cargadas desde disco (`None` significa que el archivo falló o no existe).
static TEXTURE_CACHE: OnceLock<Mutex<HashMap<String, Option<gdk::Texture>>>> = OnceLock::new();

fn texture_cache() -> &'static Mutex<HashMap<String, Option<gdk::Texture>>> {
    TEXTURE_CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Clasificación pura de `Package.icon`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconSource<'a> {
    FilePath(&'a str),
    ThemeName(&'a str),
    Fallback,
}

/// Clasifica el valor de `Package.icon`: ruta absoluta (`/…`), nombre del tema o sin icono.
pub fn classify_icon_source(icon: Option<&str>) -> IconSource<'_> {
    let Some(raw) = icon.map(str::trim).filter(|s| !s.is_empty()) else {
        return IconSource::Fallback;
    };
    if raw.starts_with('/') {
        IconSource::FilePath(raw)
    } else {
        IconSource::ThemeName(raw)
    }
}

/// Comprueba si el tema de iconos activo en el display actual contiene `icon_name`.
fn theme_has_icon(icon_name: &str) -> bool {
    gdk::Display::default()
        .map(|display| gtk4::IconTheme::for_display(&display).has_icon(icon_name))
        .unwrap_or(false)
}

/// Icono genérico de respaldo para cada fuente (`GemId`), verificado contra el tema activo.
pub fn fallback_icon_name(gem: GemId) -> &'static str {
    let candidates: &[&str] = match gem {
        GemId::Arch => &[
            "distributor-logo-archlinux",
            "package-x-generic",
            "application-x-executable",
        ],
        GemId::Flatpak => &[
            "flatpak",
            "system-software-install",
            "package-x-generic",
            "application-x-executable",
        ],
        GemId::Eopkg => &[
            "distributor-logo-solus",
            "package-x-generic",
            "application-x-executable",
        ],
        GemId::AppImage => &["application-x-executable", "package-x-generic"],
        GemId::Github => &[
            "folder-remote",
            "network-server",
            "package-x-generic",
            "application-x-executable",
        ],
    };

    for &name in candidates {
        if theme_has_icon(name) {
            return name;
        }
    }
    "package-x-generic"
}

/// Resuelve un nombre del tema de iconos, quitando extensiones comunes (`.png`, `.svg`, `.xpm`)
/// si un `.desktop` las incluyó, o devolviendo el icono genérico de `gem` si no existe en el tema.
fn resolve_theme_icon_name(raw_name: &str, gem: GemId) -> String {
    if theme_has_icon(raw_name) {
        return raw_name.to_owned();
    }
    if let Some((stem, ext)) = raw_name.rsplit_once('.')
        && matches!(
            ext.to_ascii_lowercase().as_str(),
            "png" | "svg" | "xpm" | "ico" | "jpg" | "jpeg"
        )
        && !stem.is_empty()
        && theme_has_icon(stem)
    {
        return stem.to_owned();
    }
    fallback_icon_name(gem).to_owned()
}

/// Decodifica una textura desde ruta de archivo (seguro en hilos secundarios en `gdk4`).
pub fn load_texture_sync(path: &str) -> Option<gdk::Texture> {
    gdk::Texture::from_filename(path).ok()
}

/// Construye un `gtk4::Image` de tamaño fijo `pixel_size` para un paquete.
///
/// Para rutas `/…`, devuelve inmediatamente el icono genérico (o la textura cacheada) y carga
/// el archivo en segundo plano sin bloquear la lista ni la ficha.
pub fn build_package_icon(pkg: &Package, pixel_size: i32) -> gtk4::Image {
    let fallback = fallback_icon_name(pkg.id.gem);
    let image = match classify_icon_source(pkg.icon.as_deref()) {
        IconSource::Fallback => gtk4::Image::from_icon_name(fallback),
        IconSource::ThemeName(name) => {
            let resolved = resolve_theme_icon_name(name, pkg.id.gem);
            gtk4::Image::from_icon_name(&resolved)
        }
        IconSource::FilePath(path) => {
            let cached = texture_cache()
                .lock()
                .ok()
                .and_then(|cache| cache.get(path).cloned());
            match cached {
                Some(Some(tex)) => gtk4::Image::from_paintable(Some(&tex)),
                Some(None) => gtk4::Image::from_icon_name(fallback),
                None => {
                    let img = gtk4::Image::from_icon_name(fallback);
                    let weak = img.downgrade();
                    let path_owned = path.to_owned();
                    glib::spawn_future_local(async move {
                        let _permit = DECODE_LIMIT.acquire().await.ok();
                        let decode_path = path_owned.clone();
                        let loaded =
                            tokio::task::spawn_blocking(move || load_texture_sync(&decode_path))
                                .await
                                .ok()
                                .flatten();
                        if let Ok(mut cache) = texture_cache().lock() {
                            cache.insert(path_owned, loaded.clone());
                        }
                        if let (Some(tex), Some(widget)) = (loaded, weak.upgrade()) {
                            widget.set_paintable(Some(&tex));
                        }
                    });
                    img
                }
            }
        }
    };

    image.add_css_class("gekko-pkg-icon");
    image.set_pixel_size(pixel_size);
    image.set_size_request(pixel_size, pixel_size);
    image.set_valign(gtk4::Align::Center);
    image
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_file_theme_and_missing_icon_sources() {
        assert_eq!(
            classify_icon_source(Some("/usr/share/icons/app.svg")),
            IconSource::FilePath("/usr/share/icons/app.svg")
        );
        assert_eq!(
            classify_icon_source(Some("  /home/user/icon.png  ")),
            IconSource::FilePath("/home/user/icon.png")
        );
        assert_eq!(
            classify_icon_source(Some("firefox")),
            IconSource::ThemeName("firefox")
        );
        assert_eq!(classify_icon_source(Some("   ")), IconSource::Fallback);
        assert_eq!(classify_icon_source(None), IconSource::Fallback);
    }

    #[test]
    fn nonexistent_icon_file_returns_none_cleanly() {
        assert!(load_texture_sync("/nonexistent/gekko-bauh-missing-icon.svg").is_none());
    }
}
