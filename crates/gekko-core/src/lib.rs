//! Núcleo de gekko-bauh: el contrato entre la interfaz y los gestores de paquetes.
//!
//! La interfaz solo necesita esto:
//!
//! ```no_run
//! # async fn demo() -> gekko_core::Result<()> {
//! use gekko_core::{Backend, Event, Query};
//!
//! let backend = Backend::mock(); // o el backend real cuando exista
//! let mut events = backend.subscribe();
//! tokio::spawn(async move {
//!     while let Ok(event) = events.recv().await {
//!         // Pintar progreso, log, avisos; ante Event::Confirm, preguntar y llamar backend.respond(..)
//!         let _ = event;
//!     }
//! });
//! let result = backend.search(Query::new("firefox")).await?;
//! # let _ = result; Ok(()) }
//! ```

pub mod backend;
pub mod config;
pub mod dirs;
pub mod error;
pub mod event;
pub mod gem;
pub mod mock;
pub mod model;
pub mod net;

pub use backend::Backend;
pub use config::Config;
pub use error::{Error, Result};
pub use event::{
    ConfirmOption, ConfirmRequest, ConfirmResponse, Event, MessageLevel, RequestId, TaskId,
};
pub use gem::{Gem, TaskContext};
pub use model::{
    GemId, HistoryEntry, InfoField, Package, PackageId, PackageInfo, PackageKind, PackageUpdate,
    Query, SearchResult,
};
