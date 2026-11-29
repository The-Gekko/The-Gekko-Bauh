//! Backend simulado para desarrollar la interfaz sin tocar el sistema.
//!
//! `Backend::mock()` da un Arch (repos + AUR) y un Flatpak con datos falsos que simulan esperas,
//! progreso, log en vivo, preguntas de confirmación y errores:
//! - instalar `paquete-roto` falla a mitad de camino (para probar la pantalla de error);
//! - instalar `yay-bin` (AUR) pregunta antes por sus dependencias;
//! - actualizar pregunta qué paquetes incluir y avisa de un paquete que se quitará.

use crate::backend::Backend;
use crate::error::{Error, Result};
use crate::event::{ConfirmOption, MessageLevel};
use crate::gem::{Gem, TaskContext};
use crate::model::{
    GemId, HistoryEntry, InfoField, Package, PackageId, PackageInfo, PackageKind, PackageUpdate,
    Query, SearchResult,
};
use async_trait::async_trait;
use std::sync::{Arc, Mutex};
use std::time::Duration;

impl Backend {
    /// Backend con gems simuladas y esperas realistas (unos 2 s por instalación).
    pub fn mock() -> Self {
        Self::mock_with_delay(Duration::from_millis(120))
    }

    /// Igual que `mock()` con otra espera por paso; `Duration::ZERO` para los tests.
    pub fn mock_with_delay(step: Duration) -> Self {
        Backend::new(vec![
            Arc::new(MockGem::new(GemId::Arch, arch_catalog(), step)),
            Arc::new(MockGem::new(GemId::Flatpak, flatpak_catalog(), step)),
        ])
    }
}

pub struct MockGem {
    id: GemId,
    packages: Mutex<Vec<Package>>,
    step: Duration,
}

impl MockGem {
    pub fn new(id: GemId, packages: Vec<Package>, step: Duration) -> Self {
        Self {
            id,
            packages: Mutex::new(packages),
            step,
        }
    }

    fn snapshot(&self) -> Result<Vec<Package>> {
        self.packages
            .lock()
            .map(|p| p.clone())
            .map_err(|_| Error::Other("catálogo simulado corrupto".into()))
    }

    fn update<F: FnOnce(&mut Package)>(&self, id: &PackageId, f: F) -> Result<()> {
        let mut packages = self
            .packages
            .lock()
            .map_err(|_| Error::Other("catálogo simulado corrupto".into()))?;
        let pkg = packages
            .iter_mut()
            .find(|p| &p.id == id)
            .ok_or_else(|| Error::PackageNotFound(id.clone()))?;
        f(pkg);
        Ok(())
    }

    fn find(&self, id: &PackageId) -> Result<Package> {
        self.snapshot()?
            .into_iter()
            .find(|p| &p.id == id)
            .ok_or_else(|| Error::PackageNotFound(id.clone()))
    }

    async fn wait(&self) {
        if !self.step.is_zero() {
            tokio::time::sleep(self.step).await;
        }
    }

    /// Simula una descarga e instalación con progreso y log.
    async fn simulate_transaction(&self, verb: &str, name: &str, ctx: &TaskContext) -> Result<()> {
        ctx.status(format!("{verb} {name}"));
        ctx.progress(Some(0));
        for i in 1..=10u8 {
            tokio::select! {
                () = self.wait() => {}
                () = ctx.cancelled() => {}
            }
            ctx.check_cancelled()?;
            ctx.progress(Some(i * 10));
            ctx.log(format!("({i}/10) {verb} {name}…"));
            if name == "paquete-roto" && i == 6 {
                return Err(Error::Command {
                    command: "pacman -S paquete-roto".into(),
                    message: "conflicto de archivos: /usr/bin/roto existe en el sistema".into(),
                });
            }
        }
        ctx.progress(None);
        Ok(())
    }
}

#[async_trait]
impl Gem for MockGem {
    fn id(&self) -> GemId {
        self.id
    }

    async fn can_work(&self) -> Result<()> {
        Ok(())
    }

    async fn search(&self, query: &Query, ctx: &TaskContext) -> Result<SearchResult> {
        ctx.substatus(format!("{}: buscando", self.id));
        self.wait().await;
        let needle = query.text.to_lowercase();
        let mut result = SearchResult::default();
        for pkg in self.snapshot()? {
            let hit = needle.is_empty()
                || pkg.id.name.to_lowercase().contains(&needle)
                || pkg.display_name.to_lowercase().contains(&needle)
                || pkg
                    .summary
                    .as_deref()
                    .is_some_and(|s| s.to_lowercase().contains(&needle));
            if !hit {
                continue;
            }
            if pkg.is_installed() {
                result.installed.push(pkg);
            } else {
                result.available.push(pkg);
            }
        }
        if let Some(limit) = query.limit {
            result.available.truncate(limit);
        }
        Ok(result)
    }

    async fn installed(&self, _ctx: &TaskContext) -> Result<Vec<Package>> {
        self.wait().await;
        Ok(self
            .snapshot()?
            .into_iter()
            .filter(Package::is_installed)
            .collect())
    }

    async fn updates(&self, _ctx: &TaskContext) -> Result<Vec<PackageUpdate>> {
        self.wait().await;
        Ok(self
            .snapshot()?
            .into_iter()
            .filter(Package::has_update)
            .filter_map(|p| {
                Some(PackageUpdate {
                    from_version: p.installed_version?,
                    to_version: p.latest_version?,
                    id: p.id,
                })
            })
            .collect())
    }

    async fn install(&self, id: &PackageId, ctx: &TaskContext) -> Result<()> {
        let pkg = self.find(id)?;
        if pkg.is_installed() {
            return Err(Error::Other(format!("{} ya está instalado", id.name)));
        }
        if id.name == "yay-bin" {
            let deps = vec![
                locked_option("git", "git", "2.47.1-1"),
                ConfirmOption {
                    selected: true,
                    detail: Some("1.23.4-1".into()),
                    description: Some("Opcional: compilar desde código".into()),
                    ..ConfirmOption::new("go", "go")
                },
            ];
            let answer = ctx
                .confirm(
                    "Dependencias necesarias",
                    "yay-bin necesita instalar estos paquetes:",
                    deps,
                    true,
                )
                .await?;
            if !answer.accepted {
                return Err(Error::Cancelled);
            }
            for dep in &answer.selected {
                ctx.log(format!("dependencia aceptada: {dep}"));
            }
        }
        self.simulate_transaction("Instalando", &id.name, ctx)
            .await?;
        self.update(id, |p| p.installed_version = p.latest_version.clone())?;
        ctx.message(
            MessageLevel::Info,
            "Listo",
            format!("{} se instaló", pkg.display_name),
        );
        Ok(())
    }

    async fn uninstall(&self, id: &PackageId, ctx: &TaskContext) -> Result<()> {
        let pkg = self.find(id)?;
        if !pkg.is_installed() {
            return Err(Error::Other(format!("{} no está instalado", id.name)));
        }
        let answer = ctx
            .confirm(
                "Desinstalar",
                format!("¿Seguro que quieres desinstalar {}?", pkg.display_name),
                Vec::new(),
                false,
            )
            .await?;
        if !answer.accepted {
            return Err(Error::Cancelled);
        }
        self.simulate_transaction("Desinstalando", &id.name, ctx)
            .await?;
        self.update(id, |p| p.installed_version = None)
    }

    async fn upgrade(&self, ids: &[PackageId], ctx: &TaskContext) -> Result<()> {
        ctx.status("Calculando la actualización");
        self.wait().await;
        let mut options = Vec::new();
        for id in ids {
            let pkg = self.find(id)?;
            options.push(ConfirmOption {
                selected: true,
                detail: Some(format!(
                    "{} → {}",
                    pkg.installed_version.unwrap_or_default(),
                    pkg.latest_version.unwrap_or_default()
                )),
                ..ConfirmOption::new(id.name.clone(), pkg.display_name)
            });
        }
        if self.id == GemId::Arch {
            options.push(ConfirmOption {
                description: Some("Se quitará: reemplazado por python-legacy-nuevo".into()),
                ..locked_option("python-legacy", "python-legacy", "eliminar")
            });
        }
        let answer = ctx
            .confirm(
                "Actualizar paquetes",
                "Revisa lo que se va a actualizar:",
                options,
                true,
            )
            .await?;
        if !answer.accepted {
            return Err(Error::Cancelled);
        }
        for id in ids.iter().filter(|id| answer.selected.contains(&id.name)) {
            self.simulate_transaction("Actualizando", &id.name, ctx)
                .await?;
            self.update(id, |p| p.installed_version = p.latest_version.clone())?;
        }
        Ok(())
    }

    async fn info(&self, id: &PackageId) -> Result<PackageInfo> {
        let pkg = self.find(id)?;
        Ok(PackageInfo {
            description: pkg.summary.clone(),
            homepage: Some(format!("https://example.org/{}", id.name)),
            license: Some("MPL-2.0".into()),
            screenshots: Vec::new(),
            fields: vec![
                field("info.origin", &id.origin),
                field(
                    "info.version",
                    pkg.installed_version.as_deref().unwrap_or("-"),
                ),
                field("info.latest", pkg.latest_version.as_deref().unwrap_or("-")),
            ],
        })
    }

    async fn history(&self, id: &PackageId) -> Result<Vec<HistoryEntry>> {
        let pkg = self.find(id)?;
        let current = pkg.installed_version.unwrap_or_default();
        Ok(vec![
            HistoryEntry {
                version: current,
                date: Some("2026-11-20".into()),
                is_current: true,
            },
            HistoryEntry {
                version: "anterior-1".into(),
                date: Some("2026-10-02".into()),
                is_current: false,
            },
        ])
    }

    async fn set_ignore_updates(&self, id: &PackageId, ignore: bool) -> Result<()> {
        self.update(id, |p| p.ignored_updates = ignore)
    }

    async fn downgrade(&self, id: &PackageId, version: &str, ctx: &TaskContext) -> Result<()> {
        let pkg = self.find(id)?;
        if !pkg.is_installed() {
            return Err(Error::Other(format!("{} no está instalado", id.name)));
        }
        self.simulate_transaction("Volviendo a la versión anterior de", &id.name, ctx)
            .await?;
        self.update(id, |p| p.installed_version = Some(version.to_string()))
    }
}

fn locked_option(id: &str, label: &str, detail: &str) -> ConfirmOption {
    ConfirmOption {
        selected: true,
        locked: true,
        detail: Some(detail.into()),
        ..ConfirmOption::new(id, label)
    }
}

fn field(key: &str, value: &str) -> InfoField {
    InfoField {
        key: key.into(),
        value: value.into(),
    }
}

#[allow(clippy::too_many_arguments)]
fn pkg(
    gem: GemId,
    origin: &str,
    name: &str,
    display: &str,
    summary: &str,
    kind: PackageKind,
    installed: Option<&str>,
    latest: &str,
) -> Package {
    Package {
        id: PackageId::new(gem, origin, name),
        display_name: display.into(),
        summary: Some(summary.into()),
        kind,
        installed_version: installed.map(Into::into),
        latest_version: Some(latest.into()),
        icon: None,
        installed_size: Some(48 * 1024 * 1024),
        ignored_updates: false,
    }
}

fn arch_catalog() -> Vec<Package> {
    use PackageKind::*;
    let a = GemId::Arch;
    vec![
        pkg(
            a,
            "extra",
            "firefox",
            "Firefox",
            "Navegador web",
            App,
            Some("133.0-1"),
            "133.0.3-1",
        ),
        pkg(
            a,
            "extra",
            "neovim",
            "Neovim",
            "Editor de texto",
            App,
            Some("0.10.2-1"),
            "0.10.2-1",
        ),
        pkg(
            a,
            "extra",
            "gimp",
            "GIMP",
            "Editor de imágenes",
            App,
            None,
            "3.0.2-1",
        ),
        pkg(
            a,
            "extra",
            "mesa",
            "mesa",
            "Controladores OpenGL",
            Library,
            Some("24.2.7-1"),
            "24.3.1-1",
        ),
        pkg(
            a,
            "chaotic-aur",
            "visual-studio-code-bin",
            "VS Code",
            "Editor de código",
            App,
            None,
            "1.96.0-1",
        ),
        pkg(
            a,
            "aur",
            "yay-bin",
            "yay",
            "Ayudante del AUR",
            Other,
            None,
            "12.4.2-1",
        ),
        pkg(
            a,
            "aur",
            "paquete-roto",
            "Paquete roto",
            "Falla al instalar (prueba de errores)",
            Other,
            None,
            "1.0-1",
        ),
    ]
}

fn flatpak_catalog() -> Vec<Package> {
    use PackageKind::*;
    let f = GemId::Flatpak;
    vec![
        pkg(
            f,
            "flathub",
            "com.spotify.Client",
            "Spotify",
            "Música en streaming",
            App,
            Some("1.2.50"),
            "1.2.52",
        ),
        pkg(
            f,
            "flathub",
            "com.obsproject.Studio",
            "OBS Studio",
            "Grabación y streaming",
            App,
            None,
            "31.0.0",
        ),
        pkg(
            f,
            "flathub",
            "org.gnome.Platform",
            "GNOME Platform",
            "Runtime de GNOME",
            Runtime,
            Some("47"),
            "47",
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::{ConfirmResponse, Event};

    fn backend() -> Backend {
        Backend::mock_with_delay(Duration::ZERO)
    }

    /// Responde a todas las preguntas aceptando las opciones ya marcadas.
    fn auto_accept(backend: &Backend) -> tokio::task::JoinHandle<Vec<Event>> {
        let mut rx = backend.subscribe();
        let backend = backend.clone();
        tokio::spawn(async move {
            let mut seen = Vec::new();
            while let Ok(event) = rx.recv().await {
                if let Event::Confirm(req) = &event {
                    backend.respond(ConfirmResponse {
                        id: req.id,
                        accepted: true,
                        selected: req
                            .options
                            .iter()
                            .filter(|o| o.selected)
                            .map(|o| o.id.clone())
                            .collect(),
                    });
                }
                let done = matches!(event, Event::TaskFinished { .. });
                seen.push(event);
                if done {
                    break;
                }
            }
            seen
        })
    }

    #[tokio::test]
    async fn search_splits_installed_and_available_across_gems() {
        let result = backend().search(Query::new("")).await.unwrap();
        assert!(result.installed.iter().any(|p| p.id.name == "firefox"));
        assert!(result.installed.iter().any(|p| p.id.gem == GemId::Flatpak));
        assert!(result.available.iter().all(|p| !p.is_installed()));
    }

    #[tokio::test]
    async fn updates_lists_only_changed_versions() {
        let updates = backend().updates().await.unwrap();
        let names: Vec<_> = updates.iter().map(|u| u.id.name.as_str()).collect();
        assert!(names.contains(&"firefox"));
        assert!(names.contains(&"com.spotify.Client"));
        assert!(!names.contains(&"neovim"));
    }

    #[tokio::test]
    async fn install_with_confirmation_marks_package_installed() {
        let backend = backend();
        let listener = auto_accept(&backend);
        let id = PackageId::new(GemId::Arch, "aur", "yay-bin");
        backend.install(id.clone()).await.unwrap();
        let events = listener.await.unwrap();
        assert!(events.iter().any(|e| matches!(e, Event::Confirm(_))));
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::TaskFinished { success: true, .. }))
        );
        let installed = backend.installed().await.unwrap();
        assert!(installed.iter().any(|p| p.id == id));
    }

    #[tokio::test]
    async fn broken_package_fails_and_reports_error() {
        let backend = backend();
        let listener = auto_accept(&backend);
        let err = backend
            .install(PackageId::new(GemId::Arch, "aur", "paquete-roto"))
            .await
            .unwrap_err();
        assert!(matches!(err, Error::Command { .. }));
        let events = listener.await.unwrap();
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::TaskFinished { success: false, .. }))
        );
    }

    #[tokio::test]
    async fn confirm_without_listener_cancels_instead_of_hanging() {
        let err = backend()
            .uninstall(PackageId::new(GemId::Arch, "extra", "neovim"))
            .await
            .unwrap_err();
        assert!(matches!(err, Error::Cancelled));
    }

    #[tokio::test]
    async fn cancel_stops_a_running_install_without_error_message() {
        let backend = Backend::mock_with_delay(Duration::from_millis(50));
        let mut rx = backend.subscribe();
        let canceller = backend.clone();
        let watcher = tokio::spawn(async move {
            let mut events = Vec::new();
            while let Ok(event) = rx.recv().await {
                if let Event::Progress {
                    task,
                    percent: Some(30),
                } = event
                {
                    assert!(canceller.cancel(task));
                }
                let done = matches!(event, Event::TaskFinished { .. });
                events.push(event);
                if done {
                    break;
                }
            }
            events
        });
        let id = PackageId::new(GemId::Arch, "extra", "gimp");
        let err = backend.install(id.clone()).await.unwrap_err();
        assert!(matches!(err, Error::Cancelled));
        let events = watcher.await.unwrap();
        assert!(
            !events.iter().any(|e| matches!(e, Event::Message { .. })),
            "cancelar no es un error: no debe salir aviso"
        );
        assert!(
            !events.iter().any(|e| matches!(
                e,
                Event::Progress {
                    percent: Some(40),
                    ..
                }
            )),
            "se detiene en el siguiente paso"
        );
        let installed = backend.installed().await.unwrap();
        assert!(!installed.iter().any(|p| p.id == id));
    }

    #[tokio::test]
    async fn cancel_while_waiting_for_confirmation() {
        let backend = backend();
        let mut rx = backend.subscribe();
        let canceller = backend.clone();
        let watcher = tokio::spawn(async move {
            while let Ok(event) = rx.recv().await {
                if let Event::Confirm(req) = event {
                    assert!(canceller.cancel(req.task));
                    // La pregunta se descartó: responder ya no hace nada.
                    return canceller.respond(ConfirmResponse {
                        id: req.id,
                        accepted: true,
                        selected: Vec::new(),
                    });
                }
            }
            true
        });
        let err = backend
            .install(PackageId::new(GemId::Arch, "aur", "yay-bin"))
            .await
            .unwrap_err();
        assert!(matches!(err, Error::Cancelled));
        assert!(!watcher.await.unwrap());
    }

    #[tokio::test]
    async fn cancel_unknown_task_returns_false() {
        assert!(!backend().cancel(crate::event::TaskId(u64::MAX)));
    }

    #[tokio::test]
    async fn ignored_package_leaves_the_update_list() {
        let backend = backend();
        let id = PackageId::new(GemId::Arch, "extra", "firefox");
        backend.set_ignore_updates(&id, true).await.unwrap();
        assert!(!backend.updates().await.unwrap().iter().any(|u| u.id == id));
        let firefox = backend
            .installed()
            .await
            .unwrap()
            .into_iter()
            .find(|p| p.id == id)
            .unwrap();
        assert!(firefox.ignored_updates);
        backend.set_ignore_updates(&id, false).await.unwrap();
        assert!(backend.updates().await.unwrap().iter().any(|u| u.id == id));
    }

    #[tokio::test]
    async fn downgrade_installs_the_requested_version() {
        let backend = backend();
        let id = PackageId::new(GemId::Arch, "extra", "neovim");
        backend
            .downgrade(id.clone(), "anterior-1".into())
            .await
            .unwrap();
        let neovim = backend
            .installed()
            .await
            .unwrap()
            .into_iter()
            .find(|p| p.id == id)
            .unwrap();
        assert_eq!(neovim.installed_version.as_deref(), Some("anterior-1"));
        assert!(
            neovim.has_update(),
            "la versión vieja queda con actualización disponible"
        );
    }

    #[tokio::test]
    async fn upgrade_applies_selected_packages() {
        let backend = backend();
        let listener = auto_accept(&backend);
        let id = PackageId::new(GemId::Arch, "extra", "firefox");
        backend.upgrade(vec![id.clone()]).await.unwrap();
        listener.await.unwrap();
        let updates = backend.updates().await.unwrap();
        assert!(!updates.iter().any(|u| u.id == id));
    }
}
