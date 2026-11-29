use crate::model::{GemId, PackageId};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("la gem {0} no está disponible: {1}")]
    GemUnavailable(GemId, String),
    #[error("la gem {0} está desactivada")]
    GemDisabled(GemId),
    #[error("paquete no encontrado: {0}")]
    PackageNotFound(PackageId),
    #[error("el usuario canceló la operación")]
    Cancelled,
    #[error("sin conexión a internet")]
    Offline,
    #[error("permiso denegado")]
    PermissionDenied,
    #[error("{0}")]
    Unsupported(String),
    #[error("falló el comando {command}: {message}")]
    Command { command: String, message: String },
    #[error("{0}")]
    Other(String),
}

pub type Result<T, E = Error> = std::result::Result<T, E>;
