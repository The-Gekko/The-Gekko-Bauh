//! El trait que implementa cada gestor de paquetes y el contexto con el que informa de su avance.
//!
//! Equivale a `bauh/api/abstract/controller.py::SoftwareManager` de la versión Python.

use crate::error::{Error, Result};
use crate::event::{
    ConfirmOption, ConfirmRequest, ConfirmResponse, Event, MessageLevel, RequestId, TaskId, next_id,
};
use crate::model::{
    GemId, HistoryEntry, Package, PackageId, PackageInfo, PackageUpdate, Query, SearchResult,
};
use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::sync::{broadcast, oneshot};

pub(crate) type Pending = Arc<Mutex<HashMap<RequestId, oneshot::Sender<ConfirmResponse>>>>;

/// Canal por el que una gem informa a la interfaz durante una tarea.
#[derive(Clone)]
pub struct TaskContext {
    task: TaskId,
    events: broadcast::Sender<Event>,
    pending: Pending,
}

impl TaskContext {
    pub(crate) fn new(task: TaskId, events: broadcast::Sender<Event>, pending: Pending) -> Self {
        Self {
            task,
            events,
            pending,
        }
    }

    pub fn task(&self) -> TaskId {
        self.task
    }

    fn emit(&self, event: Event) {
        // Sin receptores (p. ej. la CLI sin modo detallado) los eventos informativos se descartan.
        let _ = self.events.send(event);
    }

    pub fn status(&self, text: impl Into<String>) {
        self.emit(Event::Status {
            task: self.task,
            text: text.into(),
        });
    }

    pub fn substatus(&self, text: impl Into<String>) {
        self.emit(Event::Substatus {
            task: self.task,
            text: text.into(),
        });
    }

    pub fn progress(&self, percent: Option<u8>) {
        self.emit(Event::Progress {
            task: self.task,
            percent: percent.map(|p| p.min(100)),
        });
    }

    pub fn log(&self, line: impl Into<String>) {
        self.emit(Event::Log {
            task: self.task,
            line: line.into(),
        });
    }

    pub fn message(&self, level: MessageLevel, title: impl Into<String>, body: impl Into<String>) {
        self.emit(Event::Message {
            task: Some(self.task),
            level,
            title: title.into(),
            body: body.into(),
        });
    }

    /// Detiene la tarea hasta que la interfaz responda con `Backend::respond`.
    ///
    /// Devuelve `Error::Cancelled` si nadie está escuchando o si se cierra la pregunta sin responder.
    pub async fn confirm(
        &self,
        title: impl Into<String>,
        body: impl Into<String>,
        options: Vec<ConfirmOption>,
        multiple: bool,
    ) -> Result<ConfirmResponse> {
        let id = RequestId(next_id());
        let (tx, rx) = oneshot::channel();
        self.pending
            .lock()
            .map_err(|_| Error::Other("estado de preguntas corrupto".into()))?
            .insert(id, tx);

        let request = ConfirmRequest {
            id,
            task: self.task,
            title: title.into(),
            body: body.into(),
            options,
            multiple,
            accept_label: None,
            cancel_label: None,
        };

        if self.events.send(Event::Confirm(request)).is_err() {
            if let Ok(mut pending) = self.pending.lock() {
                pending.remove(&id);
            }
            return Err(Error::Cancelled);
        }

        rx.await.map_err(|_| Error::Cancelled)
    }
}

/// Un gestor de paquetes (pacman/AUR, Flatpak, eopkg…).
///
/// Las operaciones que cambian el sistema reciben un `TaskContext`: por ahí informan de su avance y,
/// si necesitan decidir algo con el usuario (dependencias, paquetes a quitar), lo preguntan con
/// `TaskContext::confirm` antes de seguir.
#[async_trait]
pub trait Gem: Send + Sync {
    fn id(&self) -> GemId;

    /// Comprueba que la gem puede funcionar (binarios presentes, base de datos legible…).
    async fn can_work(&self) -> Result<()>;

    async fn search(&self, query: &Query, ctx: &TaskContext) -> Result<SearchResult>;

    async fn installed(&self, ctx: &TaskContext) -> Result<Vec<Package>>;

    async fn updates(&self, ctx: &TaskContext) -> Result<Vec<PackageUpdate>>;

    async fn install(&self, id: &PackageId, ctx: &TaskContext) -> Result<()>;

    async fn uninstall(&self, id: &PackageId, ctx: &TaskContext) -> Result<()>;

    /// Actualiza los paquetes indicados (todos de esta gem). Si hay que confirmar dependencias
    /// nuevas o paquetes a quitar, la gem lo pregunta antes de aplicar nada.
    async fn upgrade(&self, ids: &[PackageId], ctx: &TaskContext) -> Result<()>;

    async fn info(&self, id: &PackageId) -> Result<PackageInfo>;

    async fn history(&self, id: &PackageId) -> Result<Vec<HistoryEntry>>;
}
