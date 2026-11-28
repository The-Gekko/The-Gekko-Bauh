//! Eventos que el núcleo emite durante una tarea y preguntas que necesitan respuesta del usuario.
//!
//! Sustituye a `ProcessWatcher` y a las señales de `AsyncAction(QThread)` de la versión Python.
//! La lógica decide **qué** preguntar o informar; la interfaz decide **cómo** se ve.

use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU64, Ordering};

/// Identificador de una tarea en curso (instalar, actualizar, refrescar…).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TaskId(pub u64);

/// Identificador de una pregunta pendiente de respuesta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RequestId(pub u64);

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

pub(crate) fn next_id() -> u64 {
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MessageLevel {
    Info,
    Warning,
    Error,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Event {
    TaskStarted {
        task: TaskId,
        title: String,
    },
    /// Estado principal («Descargando paquetes»).
    Status {
        task: TaskId,
        text: String,
    },
    /// Detalle bajo el estado («firefox 133.0-1»).
    Substatus {
        task: TaskId,
        text: String,
    },
    /// Porcentaje 0–100; `None` vuelve a progreso indeterminado.
    Progress {
        task: TaskId,
        percent: Option<u8>,
    },
    /// Línea de salida para el panel de log en vivo.
    Log {
        task: TaskId,
        line: String,
    },
    /// Aviso que se muestra sin bloquear la tarea.
    Message {
        task: Option<TaskId>,
        level: MessageLevel,
        title: String,
        body: String,
    },
    /// La tarea está detenida esperando respuesta: responder con `Backend::respond`.
    Confirm(ConfirmRequest),
    TaskFinished {
        task: TaskId,
        success: bool,
    },
}

impl Event {
    pub fn task(&self) -> Option<TaskId> {
        match self {
            Event::TaskStarted { task, .. }
            | Event::Status { task, .. }
            | Event::Substatus { task, .. }
            | Event::Progress { task, .. }
            | Event::Log { task, .. }
            | Event::TaskFinished { task, .. } => Some(*task),
            Event::Message { task, .. } => *task,
            Event::Confirm(req) => Some(req.task),
        }
    }
}

/// Pregunta al usuario. Si `options` está vacío es una confirmación simple de sí o no.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConfirmRequest {
    pub id: RequestId,
    pub task: TaskId,
    pub title: String,
    pub body: String,
    pub options: Vec<ConfirmOption>,
    /// `true`: casillas (varias opciones); `false`: botones de opción (una sola).
    pub multiple: bool,
    pub accept_label: Option<String>,
    pub cancel_label: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConfirmOption {
    pub id: String,
    pub label: String,
    pub description: Option<String>,
    /// Texto secundario a la derecha (versión, tamaño…).
    pub detail: Option<String>,
    pub selected: bool,
    /// Se muestra pero el usuario no puede cambiarla (dependencias obligatorias).
    pub locked: bool,
}

impl ConfirmOption {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            description: None,
            detail: None,
            selected: false,
            locked: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfirmResponse {
    pub id: RequestId,
    pub accepted: bool,
    /// Ids de las opciones elegidas.
    pub selected: Vec<String>,
}
