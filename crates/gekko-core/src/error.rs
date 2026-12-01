use std::fmt;

use gekko_i18n::t;

use crate::model::{GemId, PackageId};

/// Errores del núcleo y las gems. El texto sale en el idioma del proceso (`gekko_i18n`).
#[derive(Debug)]
pub enum Error {
    GemUnavailable(GemId, String),
    GemDisabled(GemId),
    PackageNotFound(PackageId),
    Cancelled,
    Offline,
    PermissionDenied,
    Unsupported(String),
    Command { command: String, message: String },
    Other(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Error::GemUnavailable(gem, reason) => t!(
                "error-gem-unavailable",
                gem = gem.to_string(),
                reason = reason.as_str()
            ),
            Error::GemDisabled(gem) => t!("error-gem-disabled", gem = gem.to_string()),
            Error::PackageNotFound(id) => t!("error-package-not-found", package = id.to_string()),
            Error::Cancelled => t!("error-cancelled"),
            Error::Offline => t!("error-offline"),
            Error::PermissionDenied => t!("error-permission-denied"),
            Error::Command { command, message } => t!(
                "error-command-failed",
                command = command.as_str(),
                message = message.as_str()
            ),
            Error::Unsupported(text) | Error::Other(text) => text.clone(),
        };
        f.write_str(&text)
    }
}

impl std::error::Error for Error {}

pub type Result<T, E = Error> = std::result::Result<T, E>;
