//! Las gems reales que funcionan en este sistema, en un solo lugar.
//!
//! La UI, la CLI y la bandeja arman su `Backend` con esto: una gem nueva (AppImage, GitHub) se
//! registra aquí y aparece en las tres.

use std::sync::Arc;

use gekko_core::{Backend, Gem, Result};

/// Arch siempre se intenta (es el sistema base). Las demás solo entran si `can_work()` da Ok: en
/// Arch no hay eopkg, y sin `flatpak` instalado no hay Flatpak.
///
/// Solo falla si no quedó ninguna gem; entonces devuelve el error de Arch, que es el que explica
/// por qué no hay nada.
pub async fn available() -> Result<Vec<Arc<dyn Gem>>> {
    let mut gems: Vec<Arc<dyn Gem>> = Vec::new();
    let mut arch_error = None;

    match gem_arch::ArchGem::new() {
        Ok(arch) => gems.push(Arc::new(arch)),
        Err(err) => arch_error = Some(err),
    }

    let flatpak = gem_flatpak::FlatpakGem::new();
    if flatpak.can_work().await.is_ok() {
        gems.push(Arc::new(flatpak));
    }

    let eopkg = gem_eopkg::EopkgGem::new();
    if eopkg.can_work().await.is_ok() {
        gems.push(Arc::new(eopkg));
    }

    match (gems.is_empty(), arch_error) {
        (true, Some(err)) => Err(err),
        _ => Ok(gems),
    }
}

/// `Backend` con las gems disponibles.
pub async fn backend() -> Result<Backend> {
    available().await.map(Backend::new)
}
