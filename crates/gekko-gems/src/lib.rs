//! Las gems reales que funcionan en este sistema, en un solo lugar.
//!
//! La UI, la CLI y la bandeja arman su `Backend` con esto: una gem nueva (AppImage, GitHub) se
//! registra aquí y aparece en las tres.

use std::sync::Arc;

use gekko_core::{Backend, Config, Error, Gem, GemId, Result};

/// Las gems activas en la configuración del usuario (`Config::gems`) que funcionan en este sistema.
pub async fn available() -> Result<Vec<Arc<dyn Gem>>> {
    available_with(&Config::load_or_default()).await
}

/// Arch se intenta si está activa (es el sistema base). Las demás solo entran si `can_work()` da
/// Ok: en Arch no hay eopkg, y sin `flatpak` instalado no hay Flatpak.
///
/// Solo falla si no quedó ninguna gem: con el error de Arch si lo hubo, que es el que explica por qué
/// no hay nada.
pub async fn available_with(config: &Config) -> Result<Vec<Arc<dyn Gem>>> {
    let mut gems: Vec<Arc<dyn Gem>> = Vec::new();
    // Sin la feature `arch` nunca se asigna.
    #[cfg_attr(not(feature = "arch"), allow(unused_mut))]
    let mut arch_error = None;

    #[cfg(feature = "arch")]
    if config.gem_enabled(GemId::Arch) {
        match gem_arch::ArchGem::new() {
            Ok(arch) => gems.push(Arc::new(arch)),
            Err(err) => arch_error = Some(err),
        }
    }

    #[cfg(feature = "flatpak")]
    if config.gem_enabled(GemId::Flatpak) {
        let flatpak = gem_flatpak::FlatpakGem::new();
        if flatpak.can_work().await.is_ok() {
            gems.push(Arc::new(flatpak));
        }
    }

    #[cfg(feature = "eopkg")]
    if config.gem_enabled(GemId::Eopkg) {
        let eopkg = gem_eopkg::EopkgGem::new();
        if eopkg.can_work().await.is_ok() {
            gems.push(Arc::new(eopkg));
        }
    }

    #[cfg(feature = "appimage")]
    if config.gem_enabled(GemId::AppImage) {
        let appimage = gem_appimage::AppImageGem::new();
        if appimage.can_work().await.is_ok() {
            gems.push(Arc::new(appimage));
        }
    }

    #[cfg(feature = "github")]
    if config.gem_enabled(GemId::Github) {
        let github = gem_github::GithubGem::new();
        if github.can_work().await.is_ok() {
            gems.push(Arc::new(github));
        }
    }

    if !gems.is_empty() {
        return Ok(gems);
    }
    Err(arch_error.unwrap_or_else(|| {
        Error::Other("no hay ninguna fuente activa que funcione en este sistema (revisa `gems` en config.toml)".into())
    }))
}

/// `Backend` con las gems disponibles.
pub async fn backend() -> Result<Backend> {
    available().await.map(Backend::new)
}
