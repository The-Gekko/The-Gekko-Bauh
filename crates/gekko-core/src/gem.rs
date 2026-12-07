//! El trait que implementa cada gestor de paquetes y el contexto con el que informa de su avance.
//!
//! Equivale a `bauh/api/abstract/controller.py::SoftwareManager` de la versión Python.

use gekko_i18n::t;

use crate::error::{Error, Result};
use crate::event::{
    ConfirmOption, ConfirmRequest, ConfirmResponse, Event, MessageLevel, RequestId, TaskId, next_id,
};
use crate::model::{
    GemId, HistoryEntry, Package, PackageId, PackageInfo, PackageUpdate, Query, SearchResult,
};
use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tokio::sync::{Notify, broadcast, oneshot};

/// Preguntas esperando respuesta, con la tarea que las hizo (para descartarlas al cancelarla).
pub(crate) type Pending =
    Arc<Mutex<HashMap<RequestId, (TaskId, oneshot::Sender<ConfirmResponse>)>>>;

/// Marca de cancelación de una tarea, compartida entre el `Backend` y el `TaskContext`.
#[derive(Clone, Default)]
pub(crate) struct CancelFlag(Arc<(AtomicBool, Notify)>);

impl CancelFlag {
    pub(crate) fn cancel(&self) {
        self.0.0.store(true, Ordering::SeqCst);
        self.0.1.notify_waiters();
    }

    fn is_set(&self) -> bool {
        self.0.0.load(Ordering::SeqCst)
    }

    async fn wait(&self) {
        let notified = self.0.1.notified();
        tokio::pin!(notified);
        // Registrarse antes de mirar la marca: así no se pierde un `cancel` que llegue en medio.
        notified.as_mut().enable();
        if self.is_set() {
            return;
        }
        notified.await;
    }
}

/// Canal por el que una gem informa a la interfaz durante una tarea.
#[derive(Clone)]
pub struct TaskContext {
    task: TaskId,
    events: broadcast::Sender<Event>,
    pending: Pending,
    cancel: CancelFlag,
}

impl TaskContext {
    pub(crate) fn new(
        task: TaskId,
        events: broadcast::Sender<Event>,
        pending: Pending,
        cancel: CancelFlag,
    ) -> Self {
        Self {
            task,
            events,
            pending,
            cancel,
        }
    }

    /// Contexto suelto, sin `Backend`: los eventos se descartan y `confirm` devuelve
    /// `Error::Cancelled`. Sirve para pruebas y herramientas que llaman a una gem directamente.
    pub fn detached() -> Self {
        let (events, _) = broadcast::channel(1);
        Self::new(
            TaskId(next_id()),
            events,
            Pending::default(),
            CancelFlag::default(),
        )
    }

    pub fn task(&self) -> TaskId {
        self.task
    }

    /// `true` si la interfaz pidió cancelar con `Backend::cancel`.
    pub fn is_cancelled(&self) -> bool {
        self.cancel.is_set()
    }

    /// `Err(Error::Cancelled)` si se pidió cancelar. Las gems lo llaman entre pasos
    /// (antes de cada descarga, antes de aplicar la transacción…), nunca a mitad de escribir en disco.
    pub fn check_cancelled(&self) -> Result<()> {
        if self.is_cancelled() {
            Err(Error::Cancelled)
        } else {
            Ok(())
        }
    }

    /// Termina cuando se pide cancelar. Sirve para `tokio::select!` contra una espera larga.
    pub async fn cancelled(&self) {
        self.cancel.wait().await;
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
    /// Devuelve `Error::Cancelled` si nadie está escuchando, si se cierra la pregunta sin responder
    /// o si se cancela la tarea mientras espera.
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
            .map_err(|_| Error::Other(t!("error-questions-corrupted")))?
            .insert(id, (self.task, tx));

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

        tokio::select! {
            answer = rx => answer.map_err(|_| Error::Cancelled),
            () = self.cancelled() => {
                if let Ok(mut pending) = self.pending.lock() {
                    pending.remove(&id);
                }
                Err(Error::Cancelled)
            }
        }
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

    /// Marca o desmarca un paquete para que no aparezca en las actualizaciones. Lo guarda la propia
    /// gem (en Arch, en el mismo archivo que la versión Python) y se refleja en `Package::ignored_updates`.
    async fn set_ignore_updates(&self, id: &PackageId, ignore: bool) -> Result<()> {
        let _ = (id, ignore);
        Err(Error::Unsupported(t!(
            "error-no-ignore-updates",
            gem = self.id().to_string()
        )))
    }

    /// Pone (`Some`) o quita (`None`) una URL fija de la que se actualiza `id`: una que siempre lleva a
    /// la última versión. No es una tarea; la gem la valida y la consulta.
    async fn set_update_url(&self, id: &PackageId, url: Option<String>) -> Result<()> {
        let _ = (id, url);
        Err(Error::Unsupported(t!(
            "error-no-update-url",
            gem = self.id().to_string()
        )))
    }

    /// Instala desde un archivo que eligió el usuario (una `.AppImage`). La ruta viene de la UI: la
    /// gem la valida.
    async fn install_file(&self, path: &std::path::Path, ctx: &TaskContext) -> Result<()> {
        let _ = (path, ctx);
        Err(Error::Unsupported(t!(
            "error-no-install-file",
            gem = self.id().to_string()
        )))
    }

    /// Reemplaza la instalada `id` con un archivo que eligió el usuario (la versión nueva de una
    /// `.AppImage` bajada a mano). La gem valida la ruta y conserva lanzador, icono y comando.
    async fn upgrade_from_file(
        &self,
        id: &PackageId,
        path: &std::path::Path,
        ctx: &TaskContext,
    ) -> Result<()> {
        let _ = (id, path, ctx);
        Err(Error::Unsupported(t!(
            "error-no-upgrade-from-file",
            gem = self.id().to_string()
        )))
    }

    /// Instala una versión anterior, de las que devuelve `history`.
    async fn downgrade(&self, id: &PackageId, version: &str, ctx: &TaskContext) -> Result<()> {
        let _ = (id, version, ctx);
        Err(Error::Unsupported(t!(
            "error-no-downgrade",
            gem = self.id().to_string()
        )))
    }
}
