//! Punto de entrada único para la interfaz: agrega todas las gems y reparte los eventos.

use gekko_i18n::t;

use crate::error::{Error, Result};
use crate::event::{ConfirmResponse, Event, MessageLevel, TaskId, next_id};
use crate::gem::{CancelFlag, Gem, Pending, TaskContext};
use crate::model::{
    GemId, HistoryEntry, Package, PackageId, PackageInfo, PackageUpdate, Query, SearchResult,
};
use std::collections::{BTreeMap, HashMap};
use std::future::Future;
use std::sync::{Arc, Mutex};
use tokio::sync::broadcast;
use tokio::task::JoinSet;

/// Capacidad del canal de eventos. Un receptor que se atrasa más que esto pierde los eventos
/// más viejos (`RecvError::Lagged`); solo debería pasar con logs muy largos.
const EVENT_CAPACITY: usize = 1024;

/// Fachada que usa la interfaz. Es barata de clonar y se puede compartir entre hilos.
#[derive(Clone)]
pub struct Backend {
    gems: Arc<Vec<Arc<dyn Gem>>>,
    events: broadcast::Sender<Event>,
    pending: Pending,
    running: Arc<Mutex<HashMap<TaskId, CancelFlag>>>,
}

impl Backend {
    pub fn new(gems: Vec<Arc<dyn Gem>>) -> Self {
        let (events, _) = broadcast::channel(EVENT_CAPACITY);
        Self {
            gems: Arc::new(gems),
            events,
            pending: Pending::default(),
            running: Arc::default(),
        }
    }

    /// Pide cancelar una tarea en curso. La gem se detiene en el siguiente punto seguro y la tarea
    /// termina con `TaskFinished { success: false }` sin aviso de error. Si estaba esperando una
    /// respuesta a `Event::Confirm`, esa pregunta se descarta. Devuelve `false` si la tarea ya terminó.
    pub fn cancel(&self, task: TaskId) -> bool {
        let flag = self
            .running
            .lock()
            .ok()
            .and_then(|running| running.get(&task).cloned());
        let Some(flag) = flag else {
            return false;
        };
        // Primero se descartan sus preguntas, para que una respuesta que llegue ya no cuente.
        if let Ok(mut pending) = self.pending.lock() {
            pending.retain(|_, (owner, _)| *owner != task);
        }
        flag.cancel();
        true
    }

    /// Recibe todos los eventos que se emitan a partir de ahora. Se puede llamar varias veces
    /// (ventana principal, bandeja…).
    pub fn subscribe(&self) -> broadcast::Receiver<Event> {
        self.events.subscribe()
    }

    /// Responde a un `Event::Confirm`. Devuelve `false` si la pregunta ya no existe.
    pub fn respond(&self, response: ConfirmResponse) -> bool {
        let sender = self
            .pending
            .lock()
            .ok()
            .and_then(|mut pending| pending.remove(&response.id));
        sender.is_some_and(|(_, tx)| tx.send(response).is_ok())
    }

    pub fn gem_ids(&self) -> Vec<GemId> {
        self.gems.iter().map(|g| g.id()).collect()
    }

    fn gem(&self, id: GemId) -> Result<Arc<dyn Gem>> {
        self.gems
            .iter()
            .find(|g| g.id() == id)
            .cloned()
            .ok_or(Error::GemDisabled(id))
    }

    fn selected_gems(&self, filter: &[GemId]) -> Vec<Arc<dyn Gem>> {
        self.gems
            .iter()
            .filter(|g| filter.is_empty() || filter.contains(&g.id()))
            .cloned()
            .collect()
    }

    /// Envuelve una operación en `TaskStarted` / `TaskFinished`.
    async fn run_task<T, F, Fut>(&self, title: String, op: F) -> Result<T>
    where
        F: FnOnce(TaskContext) -> Fut,
        Fut: Future<Output = Result<T>>,
    {
        let task = TaskId(next_id());
        let flag = CancelFlag::default();
        if let Ok(mut running) = self.running.lock() {
            running.insert(task, flag.clone());
        }
        let _ = self.events.send(Event::TaskStarted { task, title });
        let ctx = TaskContext::new(task, self.events.clone(), self.pending.clone(), flag);
        let result = op(ctx.clone()).await;
        if let Ok(mut running) = self.running.lock() {
            running.remove(&task);
        }
        if let Err(err) = &result
            && !matches!(err, Error::Cancelled)
        {
            ctx.message(MessageLevel::Error, "Error", err.to_string());
        }
        let _ = self.events.send(Event::TaskFinished {
            task,
            success: result.is_ok(),
        });
        // libalpm y libflatpak liberan lo que cargaron, pero glibc no lo devuelve solo (~100 MB con
        // datos reales). Se hace aparte para no frenar a quien espera el resultado.
        tokio::task::spawn_blocking(gekko_mem::release_freed_memory);
        result
    }

    /// Ejecuta `op` en todas las gems a la vez. Una gem que falla se informa con un aviso y no
    /// tumba al resto.
    async fn fan_out<T, F, Fut>(&self, gems: Vec<Arc<dyn Gem>>, ctx: &TaskContext, op: F) -> Vec<T>
    where
        T: Send + 'static,
        F: Fn(Arc<dyn Gem>, TaskContext) -> Fut,
        Fut: Future<Output = Result<T>> + Send + 'static,
    {
        let mut set = JoinSet::new();
        for gem in gems {
            let id = gem.id();
            let fut = op(gem, ctx.clone());
            set.spawn(async move { (id, fut.await) });
        }
        let mut out = Vec::new();
        while let Some(joined) = set.join_next().await {
            match joined {
                Ok((_, Ok(value))) => out.push(value),
                Ok((id, Err(err))) => {
                    ctx.message(MessageLevel::Warning, id.as_str(), err.to_string())
                }
                Err(join_err) => ctx.message(MessageLevel::Error, "gem", join_err.to_string()),
            }
        }
        out
    }

    pub async fn search(&self, query: Query) -> Result<SearchResult> {
        let gems = self.selected_gems(&query.gems);
        let title = t!("task-search", text = query.text.as_str());
        self.run_task(title, |ctx| async move {
            let query = Arc::new(query);
            let parts = self
                .fan_out(gems, &ctx, move |gem, ctx| {
                    let query = Arc::clone(&query);
                    async move { gem.search(&query, &ctx).await }
                })
                .await;
            let mut result = SearchResult::default();
            parts.into_iter().for_each(|part| result.extend(part));
            Ok(result)
        })
        .await
    }

    pub async fn installed(&self) -> Result<Vec<Package>> {
        let gems = self.selected_gems(&[]);
        self.run_task(t!("task-installed"), |ctx| async move {
            let parts = self
                .fan_out(
                    gems,
                    &ctx,
                    |gem, ctx| async move { gem.installed(&ctx).await },
                )
                .await;
            Ok(parts.into_iter().flatten().collect())
        })
        .await
    }

    pub async fn updates(&self) -> Result<Vec<PackageUpdate>> {
        let gems = self.selected_gems(&[]);
        self.run_task(t!("task-updates"), |ctx| async move {
            let parts = self
                .fan_out(
                    gems,
                    &ctx,
                    |gem, ctx| async move { gem.updates(&ctx).await },
                )
                .await;
            Ok(parts.into_iter().flatten().collect())
        })
        .await
    }

    pub async fn install(&self, id: PackageId) -> Result<()> {
        let gem = self.gem(id.gem)?;
        self.run_task(
            t!("task-install", name = id.name.as_str()),
            |ctx| async move { gem.install(&id, &ctx).await },
        )
        .await
    }

    pub async fn uninstall(&self, id: PackageId) -> Result<()> {
        let gem = self.gem(id.gem)?;
        self.run_task(
            t!("task-uninstall", name = id.name.as_str()),
            |ctx| async move { gem.uninstall(&id, &ctx).await },
        )
        .await
    }

    /// Actualiza los paquetes indicados, gem por gem (pacman no admite transacciones en paralelo).
    pub async fn upgrade(&self, ids: Vec<PackageId>) -> Result<()> {
        let mut by_gem: BTreeMap<GemId, Vec<PackageId>> = BTreeMap::new();
        for id in ids {
            by_gem.entry(id.gem).or_default().push(id);
        }
        let mut gems = Vec::with_capacity(by_gem.len());
        for (gem_id, pkgs) in by_gem {
            gems.push((self.gem(gem_id)?, pkgs));
        }
        self.run_task(t!("task-upgrade"), |ctx| async move {
            for (gem, pkgs) in gems {
                gem.upgrade(&pkgs, &ctx).await?;
            }
            Ok(())
        })
        .await
    }

    pub async fn info(&self, id: &PackageId) -> Result<PackageInfo> {
        self.gem(id.gem)?.info(id).await
    }

    pub async fn history(&self, id: &PackageId) -> Result<Vec<HistoryEntry>> {
        self.gem(id.gem)?.history(id).await
    }

    /// Marca (`true`) o desmarca un paquete para que no salga en `updates`. No es una tarea: no emite
    /// `TaskStarted`. Tras llamarlo, `installed` y `search` devuelven el `Package::ignored_updates` nuevo.
    pub async fn set_ignore_updates(&self, id: &PackageId, ignore: bool) -> Result<()> {
        self.gem(id.gem)?.set_ignore_updates(id, ignore).await
    }

    /// Pone (`Some`) o quita (`None`) la URL fija de la que se actualiza `id` (hoy, AppImage). No es
    /// una tarea: no emite `TaskStarted`. Consulta la URL, así que puede tardar unos segundos.
    pub async fn set_update_url(&self, id: &PackageId, url: Option<String>) -> Result<()> {
        self.gem(id.gem)?.set_update_url(id, url).await
    }

    /// Instala desde un archivo local con la gem `gem` (hoy, `.AppImage` con `GemId::AppImage`).
    pub async fn install_file(&self, gem: GemId, path: std::path::PathBuf) -> Result<()> {
        let gem = self.gem(gem)?;
        let file = path
            .file_name()
            .map(|f| f.to_string_lossy().into_owned())
            .unwrap_or_default();
        self.run_task(t!("task-install-file", file = file), |ctx| async move {
            gem.install_file(&path, &ctx).await
        })
        .await
    }

    /// Actualiza la instalada `id` con un archivo local (hoy, una `.AppImage` nueva).
    pub async fn upgrade_from_file(&self, id: PackageId, path: std::path::PathBuf) -> Result<()> {
        let gem = self.gem(id.gem)?;
        let file = path
            .file_name()
            .map(|f| f.to_string_lossy().into_owned())
            .unwrap_or_default();
        let title = t!(
            "task-upgrade-from-file",
            name = id.name.as_str(),
            file = file
        );
        self.run_task(title, |ctx| async move {
            gem.upgrade_from_file(&id, &path, &ctx).await
        })
        .await
    }

    /// Instala `version` (una de las que devuelve `history`) en lugar de la actual.
    pub async fn downgrade(&self, id: PackageId, version: String) -> Result<()> {
        let gem = self.gem(id.gem)?;
        let title = t!(
            "task-downgrade",
            name = id.name.as_str(),
            version = version.as_str()
        );
        self.run_task(title, |ctx| async move {
            gem.downgrade(&id, &version, &ctx).await
        })
        .await
    }
}
