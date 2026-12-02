//! Datos que la interfaz muestra: paquetes, actualizaciones, información e historial.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Gestor de paquetes («gem») al que pertenece un paquete.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GemId {
    Arch,
    Flatpak,
    Eopkg,
    AppImage,
    Github,
}

impl GemId {
    pub const ALL: [GemId; 5] = [
        GemId::Arch,
        GemId::Flatpak,
        GemId::Eopkg,
        GemId::AppImage,
        GemId::Github,
    ];

    /// Identificador estable para configuración, iconos y claves de traducción.
    pub fn as_str(self) -> &'static str {
        match self {
            GemId::Arch => "arch",
            GemId::Flatpak => "flatpak",
            GemId::Eopkg => "eopkg",
            GemId::AppImage => "appimage",
            GemId::Github => "github",
        }
    }
}

impl fmt::Display for GemId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Identifica un paquete de forma única entre todas las gems.
///
/// `origin` distingue paquetes con el mismo nombre: repositorio de pacman (`core`, `extra`,
/// `chaotic-aur`), `aur`, remoto de Flatpak (`flathub`), etc.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PackageId {
    pub gem: GemId,
    pub origin: String,
    pub name: String,
}

impl PackageId {
    pub fn new(gem: GemId, origin: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            gem,
            origin: origin.into(),
            name: name.into(),
        }
    }
}

impl fmt::Display for PackageId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}/{}", self.gem, self.origin, self.name)
    }
}

/// Si el paquete es una aplicación con interfaz, una biblioteca, un runtime u otra cosa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PackageKind {
    App,
    Library,
    Runtime,
    Other,
}

/// Paquete tal como aparece en la tabla de la interfaz.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Package {
    pub id: PackageId,
    /// Nombre para mostrar (puede diferir de `id.name`, p. ej. «Firefox» frente a `org.mozilla.firefox`).
    pub display_name: String,
    pub summary: Option<String>,
    pub kind: PackageKind,
    /// Versión instalada; `None` si no está instalado.
    pub installed_version: Option<String>,
    /// Última versión disponible, si se conoce.
    pub latest_version: Option<String>,
    /// Icono: una ruta absoluta a un archivo (`/var/lib/flatpak/…/org.x.App.png`) o, si no empieza
    /// por `/`, un nombre del tema de iconos (`firefox`, sacado del `.desktop` en Arch).
    pub icon: Option<String>,
    /// Tamaño instalado en bytes, si se conoce.
    pub installed_size: Option<u64>,
    /// Paquete que el usuario marcó para que no se actualice.
    pub ignored_updates: bool,
}

impl Package {
    pub fn is_installed(&self) -> bool {
        self.installed_version.is_some()
    }

    /// Hay actualización cuando está instalado, la última versión difiere y no está ignorado.
    pub fn has_update(&self) -> bool {
        !self.ignored_updates
            && matches!(
                (&self.installed_version, &self.latest_version),
                (Some(installed), Some(latest)) if installed != latest
            )
    }
}

/// Resultado de una búsqueda: instalados primero, luego el resto.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchResult {
    pub installed: Vec<Package>,
    pub available: Vec<Package>,
}

impl SearchResult {
    pub fn len(&self) -> usize {
        self.installed.len() + self.available.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn extend(&mut self, other: SearchResult) {
        self.installed.extend(other.installed);
        self.available.extend(other.available);
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Query {
    pub text: String,
    /// Máximo de resultados por gem; `None` es sin límite.
    pub limit: Option<usize>,
    /// Restringe la búsqueda a estas gems; vacío significa todas las activas.
    pub gems: Vec<GemId>,
}

impl Query {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            limit: None,
            gems: Vec::new(),
        }
    }
}

/// Actualización disponible para un paquete instalado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PackageUpdate {
    pub id: PackageId,
    pub from_version: String,
    pub to_version: String,
}

/// Campo de la ficha de información: `key` es una clave de traducción y `value` se muestra tal cual.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InfoField {
    pub key: String,
    pub value: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PackageInfo {
    pub description: Option<String>,
    pub homepage: Option<String>,
    pub license: Option<String>,
    pub screenshots: Vec<String>,
    /// Campos específicos de cada gem, en el orden en que deben mostrarse.
    pub fields: Vec<InfoField>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub version: String,
    /// Fecha en formato ISO 8601.
    pub date: Option<String>,
    pub is_current: bool,
}
