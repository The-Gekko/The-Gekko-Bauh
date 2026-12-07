//! Estado de la interfaz de usuario, filtros y manejo de eventos del contrato `gekko-core`.

use crate::theme::ThemeMode;
use gekko_core::{
    Config, ConfirmOption, ConfirmRequest, ConfirmResponse, Event, GemId, HistoryEntry,
    MessageLevel, Package, PackageId, PackageInfo, PackageKind, PackageUpdate, Query, SearchResult,
    TaskId,
};
use gekko_i18n::t;
use std::collections::HashSet;

/// Filtro de estado en la vista principal de paquetes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StatusFilter {
    #[default]
    All,
    Installed,
    Available,
    Updates,
}

impl StatusFilter {
    pub fn label(self) -> String {
        match self {
            StatusFilter::All => t!("filter-all"),
            StatusFilter::Installed => t!("filter-installed"),
            StatusFilter::Available => t!("filter-available"),
            StatusFilter::Updates => t!("filter-updates"),
        }
    }
}

/// Aviso no bloqueante originado por `Event::Message`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub id: u64,
    pub level: MessageLevel,
    pub title: String,
    pub body: String,
}

/// Máximo de líneas retenidas en memoria para compilaciones largas (`makepkg`).
const MAX_LOG_LINES: usize = 2000;
const LOG_TRIM_CHUNK: usize = 500;

/// Clasificación visual de una opción dentro de `Event::Confirm`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfirmOptionKind {
    Standard,
    RepoDep,
    AurBuild,
    RepoBuild,
    Remove,
    IgnoreUpdates,
}

/// Partes del cuerpo de una confirmación de compilación de repositorio (`github-build-body`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoBuildBodyParts {
    pub intro: Option<String>,
    pub command: Option<String>,
    pub warning: String,
}

/// Estado completo de la pantalla principal de `gekko-bauh`.
#[derive(Debug, Clone)]
pub struct UiState {
    pub packages: Vec<Package>,
    pub updates: Vec<PackageUpdate>,
    pub search_text: String,
    pub selected_gem: Option<GemId>,
    pub status_filter: StatusFilter,
    pub selected_pkg: Option<PackageId>,
    pub selected_info: Option<PackageInfo>,
    pub selected_history: Vec<HistoryEntry>,
    pub active_tasks: Vec<(TaskId, String)>,
    pub status_text: String,
    pub substatus_text: String,
    pub progress: Option<u8>,
    pub logs: Vec<String>,
    pub log_generation: u64,
    pub notices: Vec<Notice>,
    unsupported_reasons: HashSet<String>,
    next_notice_id: u64,
    pub theme_mode: ThemeMode,
    pub theme_source: String,
}

impl UiState {
    pub fn new(theme_mode: ThemeMode, theme_source: String) -> Self {
        Self {
            packages: Vec::new(),
            updates: Vec::new(),
            search_text: String::new(),
            selected_gem: None,
            status_filter: StatusFilter::All,
            selected_pkg: None,
            selected_info: None,
            selected_history: Vec::new(),
            active_tasks: Vec::new(),
            status_text: t!("status-ready"),
            substatus_text: String::new(),
            progress: None,
            logs: Vec::new(),
            log_generation: 1,
            notices: Vec::new(),
            unsupported_reasons: HashSet::new(),
            next_notice_id: 1,
            theme_mode,
            theme_source,
        }
    }

    /// Construye la `Query` para `Backend::search` respetando texto y filtro de gem.
    pub fn build_query(&self) -> Query {
        let mut query = Query::new(self.search_text.trim());
        if let Some(gem) = self.selected_gem {
            query.gems.push(gem);
        }
        query
    }

    pub fn set_search_result(&mut self, result: SearchResult) {
        self.packages.clear();
        self.packages.extend(result.installed);
        self.packages.extend(result.available);
        self.sync_updates_into_packages();

        if let Some(selected) = &self.selected_pkg
            && !self.packages.iter().any(|p| &p.id == selected)
        {
            self.selected_pkg = None;
            self.selected_info = None;
            self.selected_history.clear();
        }
    }

    /// Actualiza la lista de actualizaciones y sincroniza `latest_version` en `self.packages`.
    /// Devuelve `true` si cambió la versión disponible de algún paquete ya cargado.
    pub fn set_updates(&mut self, updates: Vec<PackageUpdate>) -> bool {
        self.updates = updates;
        self.sync_updates_into_packages()
    }

    fn sync_updates_into_packages(&mut self) -> bool {
        let mut changed = false;
        for upd in &self.updates {
            if let Some(pkg) = self
                .packages
                .iter_mut()
                .find(|p| p.id.gem == upd.id.gem && p.id.name == upd.id.name)
            {
                let target = Some(upd.to_version.clone());
                if pkg.latest_version != target {
                    pkg.latest_version = target;
                    changed = true;
                }
            }
        }
        changed
    }

    /// Paquetes visibles tras aplicar el filtro de estado y de gem.
    pub fn filtered_packages(&self) -> Vec<&Package> {
        self.packages
            .iter()
            .filter(|pkg| {
                if let Some(gem) = self.selected_gem
                    && pkg.id.gem != gem
                {
                    return false;
                }
                match self.status_filter {
                    StatusFilter::All => true,
                    StatusFilter::Installed => pkg.is_installed(),
                    StatusFilter::Available => !pkg.is_installed(),
                    StatusFilter::Updates => pkg.has_update(),
                }
            })
            .collect()
    }

    pub fn selected_package(&self) -> Option<&Package> {
        let id = self.selected_pkg.as_ref()?;
        self.packages.iter().find(|p| &p.id == id)
    }

    /// Nombres de paquete que aparecen más de una vez en la lista actual (p. ej. `pfetch` en
    /// `chaotic-aur` y en `aur`), para mostrar una etiqueta extra de desambiguación en la tabla.
    pub fn duplicate_package_names(&self) -> HashSet<String> {
        let mut seen = HashSet::new();
        let mut dupes = HashSet::new();
        for pkg in &self.packages {
            if !seen.insert(pkg.id.name.as_str()) {
                dupes.insert(pkg.id.name.clone());
            }
        }
        dupes
    }

    pub fn update_package_ids(&self) -> Vec<PackageId> {
        self.updates.iter().map(|u| u.id.clone()).collect()
    }

    pub fn current_task_id(&self) -> Option<TaskId> {
        self.active_tasks.last().map(|(id, _)| *id)
    }

    pub fn push_log(&mut self, line: impl Into<String>) {
        self.logs.push(line.into());
        if self.logs.len() > MAX_LOG_LINES {
            let trim = LOG_TRIM_CHUNK.min(self.logs.len());
            self.logs.drain(0..trim);
            self.log_generation += 1;
        }
    }

    pub fn push_notice(
        &mut self,
        level: MessageLevel,
        title: impl Into<String>,
        body: impl Into<String>,
    ) {
        let title = title.into();
        let body = body.into();
        let prefix = match level {
            MessageLevel::Info => t!("log-prefix-info"),
            MessageLevel::Warning => t!("log-prefix-warning"),
            MessageLevel::Error => t!("log-prefix-error"),
        };
        self.push_log(format!("[{prefix}] {title}: {body}"));
        let id = self.next_notice_id;
        self.next_notice_id += 1;
        self.notices.push(Notice {
            id,
            level,
            title,
            body,
        });
        // Limitar pila visual a los últimos 5 avisos.
        if self.notices.len() > 5 {
            let overflow = self.notices.len() - 5;
            self.notices.drain(0..overflow);
        }
    }

    /// Convierte un error `Error::Unsupported` en un aviso (`MessageLevel::Warning`) en vez de
    /// un error rojo, tanto si el `Event::Message` de `Backend::run_task` ya llegó como si llega después.
    pub fn record_unsupported_warning(&mut self, title: impl Into<String>, reason: &str) {
        let title = title.into();
        self.unsupported_reasons.insert(reason.to_string());
        if let Some(existing) = self.notices.iter_mut().rev().find(|n| n.body == reason) {
            existing.level = MessageLevel::Warning;
            existing.title = title;
        } else {
            self.push_notice(MessageLevel::Warning, title, reason);
        }
    }

    pub fn dismiss_notice(&mut self, id: u64) {
        self.notices.retain(|n| n.id != id);
    }

    pub fn clear_logs(&mut self) {
        self.logs.clear();
        self.log_generation += 1;
    }

    /// Aplica un evento emitido por `Backend::subscribe()` sobre el estado de la interfaz.
    pub fn apply_event(&mut self, event: &Event) {
        match event {
            Event::TaskStarted { task, title } => {
                self.active_tasks.retain(|(id, _)| id != task);
                self.active_tasks.push((*task, title.clone()));
                self.status_text = title.clone();
                self.substatus_text.clear();
                self.progress = None;
                self.push_log(format!("▶ {title}"));
            }
            Event::Status { text, .. } => {
                self.status_text = text.clone();
            }
            Event::Substatus { text, .. } => {
                self.substatus_text = text.clone();
            }
            Event::Progress { percent, .. } => {
                self.progress = *percent;
            }
            Event::Log { line, .. } => {
                self.push_log(line.clone());
            }
            Event::Message {
                level, title, body, ..
            } => {
                if *level == MessageLevel::Error {
                    if self.unsupported_reasons.remove(body) {
                        // Ya registrado como aviso amarillo por `record_unsupported_warning`.
                        if !self.notices.iter().any(|n| n.body == *body) {
                            self.push_notice(
                                MessageLevel::Warning,
                                t!("notice-warning-title"),
                                body.clone(),
                            );
                        }
                        return;
                    }
                    if is_unsupported_notice_body(body) {
                        self.push_notice(
                            MessageLevel::Warning,
                            t!("notice-warning-title"),
                            body.clone(),
                        );
                        return;
                    }
                }
                self.push_notice(*level, title.clone(), body.clone());
            }
            Event::Confirm(req) => {
                self.status_text = t!("status-waiting-confirm", title = req.title.as_str());
                self.push_log(t!("log-confirm-requested", title = req.title.as_str()));
            }
            Event::TaskFinished { task, success } => {
                self.active_tasks.retain(|(id, _)| id != task);
                if self.active_tasks.is_empty() {
                    self.progress = None;
                    self.substatus_text.clear();
                    if *success {
                        self.status_text = t!("status-done");
                    } else {
                        self.status_text = t!("status-failed-or-cancelled");
                    }
                } else if let Some((_, title)) = self.active_tasks.last() {
                    self.status_text = title.clone();
                }
                if *success {
                    self.push_log(t!("log-task-succeeded"));
                } else {
                    self.push_log(t!("log-task-failed"));
                }
            }
        }
    }
}

/// Detecta mensajes conocidos de `Error::Unsupported` emitidos por `Backend::run_task`
/// para que nunca parpadeen en rojo antes de llegar `MutationDone`.
fn is_unsupported_notice_body(body: &str) -> bool {
    body.contains("Arch Linux Archive solo tiene los repositorios oficiales")
        || body.contains("IgnorePkg de /etc/pacman.conf")
}

/// Clasifica una `ConfirmOption` según las convenciones de `gem-arch`, `gem-github` y el mock:
/// `remove:<nombre>`, `repo:<nombre>`, `aur:<base>`, `build`, `ignore` o estándar.
pub fn classify_confirm_option(opt: &ConfirmOption) -> ConfirmOptionKind {
    if opt.id.starts_with("remove:")
        || opt.detail.as_deref().is_some_and(|d| {
            d.eq_ignore_ascii_case("eliminar") || d.eq_ignore_ascii_case("se quitará")
        })
    {
        ConfirmOptionKind::Remove
    } else if opt.id == "ignore" {
        ConfirmOptionKind::IgnoreUpdates
    } else if opt.id == "build" {
        ConfirmOptionKind::RepoBuild
    } else if opt.id.starts_with("aur:") {
        ConfirmOptionKind::AurBuild
    } else if opt.id.starts_with("repo:") {
        ConfirmOptionKind::RepoDep
    } else {
        ConfirmOptionKind::Standard
    }
}

/// Detecta la confirmación de compilación de repositorio (`multiple == false` con opciones `clone-only` y `build`).
pub fn is_repo_build_confirm(req: &ConfirmRequest) -> bool {
    !req.multiple
        && req.options.iter().any(|o| o.id == "clone-only")
        && req.options.iter().any(|o| o.id == "build")
}

/// Separa el cuerpo de `github-build-body` en introducción, comando y aviso de seguridad final
/// (en los 7 idiomas viene separado por `\n\n`, siendo el último párrafo la advertencia de que ejecuta código del repo).
pub fn split_repo_build_body(body: &str) -> RepoBuildBodyParts {
    let blocks: Vec<&str> = body
        .split("\n\n")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    match blocks.as_slice() {
        [] => RepoBuildBodyParts {
            intro: None,
            command: None,
            warning: String::new(),
        },
        [only] => RepoBuildBodyParts {
            intro: None,
            command: None,
            warning: (*only).to_owned(),
        },
        [intro, warning] => RepoBuildBodyParts {
            intro: Some((*intro).to_owned()),
            command: None,
            warning: (*warning).to_owned(),
        },
        [intro, middle @ .., warning] => RepoBuildBodyParts {
            intro: Some((*intro).to_owned()),
            command: Some(middle.join("\n\n")),
            warning: (*warning).to_owned(),
        },
    }
}

/// Indica si un `ConfirmRequest` sin opciones debe abrirse como visor de código / PKGBUILD
/// con scroll y fuente monoespaciada.
pub fn is_pkgbuild_review(req: &ConfirmRequest) -> bool {
    req.options.is_empty()
        && (req.title.to_ascii_lowercase().contains("pkgbuild") || req.body.lines().count() > 8)
}

/// Construye la `ConfirmResponse` garantizando que las opciones bloqueadas (`locked`)
/// mantengan su selección original y que en selección única (`!multiple`) solo salga una opción.
pub fn build_confirm_response(
    req: &ConfirmRequest,
    accepted: bool,
    checked_ids: &[String],
) -> ConfirmResponse {
    if !accepted {
        return ConfirmResponse {
            id: req.id,
            accepted: false,
            selected: Vec::new(),
        };
    }

    let mut selected = Vec::new();
    for opt in &req.options {
        let is_selected = if opt.locked {
            opt.selected
        } else {
            checked_ids.iter().any(|id| id == &opt.id)
        };
        if is_selected {
            selected.push(opt.id.clone());
            if !req.multiple {
                break;
            }
        }
    }

    ConfirmResponse {
        id: req.id,
        accepted: true,
        selected,
    }
}

/// Formatea un tamaño en bytes de forma legible (KiB / MiB / GiB).
pub fn format_size(bytes: Option<u64>) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = 1024.0 * 1024.0;
    const GIB: f64 = 1024.0 * 1024.0 * 1024.0;

    let Some(size) = bytes else {
        return t!("size-unknown");
    };
    let val = size as f64;
    if val >= GIB {
        format!("{:.2} GiB", val / GIB)
    } else if val >= MIB {
        format!("{:.1} MiB", val / MIB)
    } else if val >= KIB {
        format!("{:.0} KiB", val / KIB)
    } else {
        format!("{size} B")
    }
}

/// Traduce claves `info.*` del contrato mediante `ui.ftl` cambiando puntos y guiones bajos por guiones.
pub fn translate_info_key(key: &str) -> String {
    let fluent_id = key.replace(['.', '_'], "-");
    let translated = gekko_i18n::tr(&fluent_id);
    if translated == fluent_id {
        key.to_owned()
    } else {
        translated
    }
}

/// Traduce una clave de `InfoField` teniendo en cuenta el contexto de la gem.
/// En GitHub, `info.file` representa la ruta local del clon.
pub fn translate_info_key_for_gem(gem: GemId, key: &str) -> String {
    if gem == GemId::Github && key == "info.file" {
        return t!("info-file-github");
    }
    translate_info_key(key)
}

/// Indica si esta gem ofrece historial de versiones por paquete.
/// `eopkg`, `appimage` y `github` no guardan historial por paquete.
pub fn supports_package_history(gem: GemId) -> bool {
    !matches!(gem, GemId::Eopkg | GemId::AppImage | GemId::Github)
}

/// Indica si el paquete soporta actualizarse desde un archivo local (`.AppImage` ya instalada).
pub fn supports_upgrade_from_file(pkg: &Package) -> bool {
    pkg.id.gem == GemId::AppImage && pkg.is_installed()
}

/// Indica si el paquete admite configurar una URL fija de actualización (`.AppImage` instalada).
pub fn supports_update_url(pkg: &Package) -> bool {
    pkg.id.gem == GemId::AppImage && pkg.is_installed()
}

/// Extrae el valor actual de `info.update_url` de `PackageInfo`, si existe y no está vacío.
pub fn info_update_url(info: &PackageInfo) -> Option<&str> {
    info.fields
        .iter()
        .find(|f| f.key == "info.update_url")
        .map(|f| f.value.trim())
        .filter(|v| !v.is_empty())
}

/// Indica si el paquete proviene directamente del AUR (`GemId::Arch` con `origin == "aur"`).
pub fn is_aur_package(pkg: &Package) -> bool {
    pkg.id.gem == GemId::Arch && pkg.id.origin == "aur"
}

/// Indica si el paquete es una AppImage importada manualmente (`origin == "imported"`).
pub fn is_imported_appimage(id: &PackageId) -> bool {
    id.gem == GemId::AppImage && id.origin.eq_ignore_ascii_case("imported")
}

/// Indica si el paquete proviene del catálogo de AppImageHub (`origin == "appimagehub"`).
pub fn is_appimagehub_package(id: &PackageId) -> bool {
    id.gem == GemId::AppImage && id.origin.eq_ignore_ascii_case("appimagehub")
}

/// Formatea el origen de AppImage (`imported` → `Importada`/`Imported`,
/// `appimagehub` → `AppImageHub`, `appimage` → `AppImage`).
pub fn format_appimage_origin(origin: &str) -> String {
    if origin.eq_ignore_ascii_case("imported") {
        t!("origin-imported")
    } else if origin.eq_ignore_ascii_case("appimagehub") {
        "AppImageHub".into()
    } else if origin.eq_ignore_ascii_case("appimage") {
        "AppImage".into()
    } else {
        origin.to_string()
    }
}

/// Formatea el origen de GitHub (`github` → `GitHub`).
pub fn format_github_origin(origin: &str) -> String {
    if origin.eq_ignore_ascii_case("github") {
        "GitHub".into()
    } else {
        origin.to_string()
    }
}

/// Pista contextual para la barra de búsqueda según el modo y la gem seleccionada.
pub fn search_placeholder_text(is_mock: bool, selected_gem: Option<GemId>) -> String {
    if is_mock {
        return t!("search-placeholder-mock");
    }
    match selected_gem {
        Some(GemId::Github) => t!("search-placeholder-github"),
        Some(GemId::Arch) => t!("search-placeholder-arch"),
        None => t!("search-placeholder-all"),
        Some(GemId::Flatpak | GemId::Eopkg | GemId::AppImage) => {
            t!("search-placeholder-generic")
        }
    }
}

/// Formatea el origen de Flatpak (`system/flathub` → `Flathub · sistema`, `user/flathub` → `Flathub · usuario`).
pub fn format_flatpak_origin(origin: &str) -> String {
    let pretty_remote = |remote: &str| -> String {
        if remote.eq_ignore_ascii_case("flathub") {
            "Flathub".into()
        } else {
            let mut chars = remote.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
                None => String::new(),
            }
        }
    };

    if let Some((scope, remote)) = origin.split_once('/') {
        let scope_label = match scope {
            "system" => t!("origin-scope-system"),
            "user" => t!("origin-scope-user"),
            other => other.to_string(),
        };
        format!("{} · {scope_label}", pretty_remote(remote))
    } else {
        pretty_remote(origin)
    }
}

/// Texto claro del badge de origen para diferenciar repositorios precompilados (incluido
/// `chaotic-aur`), paquetes del AUR (`origin == "aur"`), Flatpak (`Flathub · sistema`) y Solus.
pub fn origin_badge_text(id: &PackageId) -> String {
    match id.gem {
        GemId::Arch => match id.origin.as_str() {
            "aur" => "AUR".into(),
            "local" => "local".into(),
            repo => t!("origin-repo", repo = repo),
        },
        GemId::Flatpak => format_flatpak_origin(&id.origin),
        GemId::Eopkg => {
            if id.origin.eq_ignore_ascii_case("solus") {
                "Solus".into()
            } else {
                id.origin.clone()
            }
        }
        GemId::AppImage => format_appimage_origin(&id.origin),
        GemId::Github => format_github_origin(&id.origin),
    }
}

/// Identificador técnico breve para mostrar como subtítulo junto a `display_name`.
/// En Flatpak extrae solo el ID de aplicación (`org.mozilla.firefox`) a partir de refs largos
/// como `app/org.mozilla.firefox/x86_64/stable` o `org.mozilla.firefox//stable`.
pub fn short_technical_id(pkg: &Package) -> Option<String> {
    let candidate = if pkg.id.gem == GemId::Flatpak {
        let raw = pkg.id.name.as_str();
        if let Some((app_id, _)) = raw.split_once("//") {
            app_id
        } else {
            let mut parts = raw.split('/');
            match (parts.next(), parts.next()) {
                (Some("app" | "runtime"), Some(app_id)) => app_id,
                _ => raw,
            }
        }
    } else {
        pkg.id.name.as_str()
    };

    if candidate.is_empty() || candidate.eq_ignore_ascii_case(&pkg.display_name) {
        None
    } else {
        Some(candidate.to_string())
    }
}

/// Etiqueta corta legible para `PackageKind`.
pub fn kind_label(kind: PackageKind) -> String {
    match kind {
        PackageKind::App => t!("kind-app"),
        PackageKind::Library => t!("kind-library"),
        PackageKind::Runtime => t!("kind-runtime"),
        PackageKind::Other => t!("kind-other"),
    }
}

/// Convierte la selección de gems de la ventana de ajustes al formato de `Config::gems`.
///
/// Cuando están marcadas todas las fuentes conocidas (`GemId::ALL`), devuelve `None`
/// (que en `config.toml` significa «todas las disponibles en el sistema»).
pub fn gems_to_config(selected: &[GemId]) -> Option<Vec<String>> {
    let ordered: Vec<String> = GemId::ALL
        .iter()
        .filter(|gem| selected.contains(gem))
        .map(|gem| gem.as_str().to_owned())
        .collect();
    if ordered.len() == GemId::ALL.len() {
        None
    } else {
        Some(ordered)
    }
}

/// Indica si cambió qué gems están habilitadas entre dos configuraciones (inmune al orden).
pub fn gems_changed(before: &Config, after: &Config) -> bool {
    GemId::ALL
        .iter()
        .any(|&gem| before.gem_enabled(gem) != after.gem_enabled(gem))
}

/// Normaliza la elección de idioma (`None` para automático/vacío, o el código limpio).
pub fn normalize_locale_choice(choice: Option<&str>) -> Option<String> {
    let trimmed = choice?.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("auto") {
        None
    } else {
        Some(trimmed.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gekko_core::{Backend, Error};
    use std::time::Duration;

    fn mock_backend() -> Backend {
        Backend::mock_with_delay(Duration::ZERO)
    }

    #[tokio::test]
    async fn mock_case_install_yay_bin_confirm_dependencies_with_locked_option() {
        let backend = mock_backend();
        let mut rx = backend.subscribe();
        let responder_backend = backend.clone();

        let observer = tokio::spawn(async move {
            let mut state = UiState::new(ThemeMode::Matugen, "test".into());
            let mut saw_confirm = None;
            while let Ok(event) = rx.recv().await {
                state.apply_event(&event);
                if let Event::Confirm(req) = &event {
                    saw_confirm = Some(req.clone());
                    // Usuario decide desmarcar `go` (opcional), pero `git` está bloqueado y debe incluirse
                    let response = build_confirm_response(req, true, &[]);
                    assert!(responder_backend.respond(response));
                }
                if matches!(event, Event::TaskFinished { .. }) {
                    break;
                }
            }
            (state, saw_confirm)
        });

        let id = PackageId::new(GemId::Arch, "aur", "yay-bin");
        backend.install(id.clone()).await.unwrap();

        let (state, confirm) = observer.await.unwrap();
        let req = confirm.expect("yay-bin debe emitir Event::Confirm");
        assert!(req.multiple);
        assert!(
            req.options
                .iter()
                .any(|o| o.id == "git" && o.locked && o.selected)
        );
        assert!(req.options.iter().any(|o| o.id == "go" && !o.locked));

        // git (bloqueado) fue aceptado y registrado en el log; go (opcional desmarcado) no.
        assert!(
            state
                .logs
                .iter()
                .any(|l| l.contains("dependencia aceptada: git"))
        );
        assert!(
            !state
                .logs
                .iter()
                .any(|l| l.contains("dependencia aceptada: go"))
        );
        assert!(
            state
                .notices
                .iter()
                .any(|n| n.level == MessageLevel::Info && n.title == "Listo")
        );

        let installed = backend.installed().await.unwrap();
        assert!(installed.iter().any(|p| p.id == id && p.is_installed()));
    }

    #[tokio::test]
    async fn mock_case_install_paquete_roto_fails_midway_and_records_error_notice() {
        let backend = mock_backend();
        let mut rx = backend.subscribe();

        let observer = tokio::spawn(async move {
            let mut state = UiState::new(ThemeMode::Matugen, "test".into());
            let mut max_progress = 0u8;
            while let Ok(event) = rx.recv().await {
                if let Event::Progress {
                    percent: Some(p), ..
                } = event
                {
                    max_progress = max_progress.max(p);
                }
                state.apply_event(&event);
                if matches!(event, Event::TaskFinished { .. }) {
                    break;
                }
            }
            (state, max_progress)
        });

        let id = PackageId::new(GemId::Arch, "aur", "paquete-roto");
        let err = backend.install(id.clone()).await.unwrap_err();
        assert!(matches!(err, Error::Command { .. }));

        let (state, max_progress) = observer.await.unwrap();
        assert_eq!(max_progress, 60);
        assert!(
            state
                .notices
                .iter()
                .any(|n| n.level == MessageLevel::Error && n.body.contains("/usr/bin/roto"))
        );
        assert!(state.logs.iter().any(|l| l.contains("(6/10)")));

        let installed = backend.installed().await.unwrap();
        assert!(!installed.iter().any(|p| p.id == id));
    }

    #[tokio::test]
    async fn mock_case_uninstall_simple_confirmation_removes_package() {
        let backend = mock_backend();
        let mut rx = backend.subscribe();
        let responder_backend = backend.clone();

        let observer = tokio::spawn(async move {
            let mut state = UiState::new(ThemeMode::Matugen, "test".into());
            let mut confirm_options_count = None;
            while let Ok(event) = rx.recv().await {
                state.apply_event(&event);
                if let Event::Confirm(req) = &event {
                    confirm_options_count = Some(req.options.len());
                    let response = build_confirm_response(req, true, &[]);
                    assert!(responder_backend.respond(response));
                }
                if matches!(event, Event::TaskFinished { .. }) {
                    break;
                }
            }
            (state, confirm_options_count)
        });

        let id = PackageId::new(GemId::Arch, "extra", "neovim");
        backend.uninstall(id.clone()).await.unwrap();

        let (state, count) = observer.await.unwrap();
        assert_eq!(count, Some(0));
        assert!(
            state
                .logs
                .iter()
                .any(|l| l.contains("Desinstalando neovim"))
        );

        let installed = backend.installed().await.unwrap();
        assert!(!installed.iter().any(|p| p.id == id));
    }

    #[tokio::test]
    async fn mock_case_upgrade_lists_packages_and_locked_removal_option() {
        let backend = mock_backend();
        let updates = backend.updates().await.unwrap();
        assert!(!updates.is_empty());

        let mut rx = backend.subscribe();
        let responder_backend = backend.clone();

        let observer = tokio::spawn(async move {
            let mut state = UiState::new(ThemeMode::Matugen, "test".into());
            let mut saw_removal_opt = false;
            let mut saw_upgrade_opt = false;
            while let Ok(event) = rx.recv().await {
                state.apply_event(&event);
                if let Event::Confirm(req) = &event {
                    if req.options.iter().any(|o| {
                        o.id == "python-legacy"
                            && o.locked
                            && o.detail.as_deref() == Some("eliminar")
                    }) {
                        saw_removal_opt = true;
                    }
                    if req.options.iter().any(|o| o.id == "firefox") {
                        saw_upgrade_opt = true;
                    }
                    let all_selected: Vec<String> = req
                        .options
                        .iter()
                        .filter(|o| o.selected)
                        .map(|o| o.id.clone())
                        .collect();
                    let response = build_confirm_response(req, true, &all_selected);
                    assert!(responder_backend.respond(response));
                }
                if matches!(event, Event::TaskFinished { .. }) {
                    break;
                }
            }
            (state, saw_upgrade_opt, saw_removal_opt)
        });

        let ids: Vec<PackageId> = updates.into_iter().map(|u| u.id).collect();
        backend.upgrade(ids).await.unwrap();

        let (state, saw_upgrade_opt, saw_removal_opt) = observer.await.unwrap();
        assert!(saw_upgrade_opt);
        assert!(saw_removal_opt);
        assert!(
            state
                .logs
                .iter()
                .any(|l| l.contains("Actualizando firefox"))
        );

        let remaining = backend.updates().await.unwrap();
        assert!(remaining.is_empty());
    }

    #[tokio::test]
    async fn filters_packages_by_gem_and_status() {
        let backend = mock_backend();
        let result = backend.search(Query::new("")).await.unwrap();
        let mut state = UiState::new(ThemeMode::Matugen, "test".into());
        state.set_search_result(result);

        state.selected_gem = Some(GemId::Flatpak);
        state.status_filter = StatusFilter::All;
        assert!(
            state
                .filtered_packages()
                .iter()
                .all(|p| p.id.gem == GemId::Flatpak)
        );

        state.selected_gem = None;
        state.status_filter = StatusFilter::Updates;
        assert!(state.filtered_packages().iter().all(|p| p.has_update()));
    }

    #[test]
    fn set_updates_syncs_latest_version_for_update_filter() {
        let mut state = UiState::new(ThemeMode::Matugen, "test".into());
        let pkg = Package {
            id: PackageId::new(GemId::Arch, "extra", "firefox"),
            display_name: "firefox".into(),
            summary: Some("Navegador".into()),
            kind: PackageKind::App,
            installed_version: Some("133.0-1".into()),
            latest_version: Some("133.0-1".into()),
            icon: None,
            installed_size: Some(1024),
            ignored_updates: false,
        };
        state.set_search_result(SearchResult {
            installed: vec![pkg],
            available: Vec::new(),
        });
        assert!(!state.packages[0].has_update());

        let changed = state.set_updates(vec![PackageUpdate {
            id: PackageId::new(GemId::Arch, "extra", "firefox"),
            from_version: "133.0-1".into(),
            to_version: "134.0-1".into(),
        }]);
        assert!(changed);
        assert!(state.packages[0].has_update());
        state.status_filter = StatusFilter::Updates;
        assert_eq!(state.filtered_packages().len(), 1);
    }

    #[tokio::test]
    async fn cancel_active_task_stops_operation_without_error_notice() {
        let backend = Backend::mock_with_delay(Duration::from_millis(40));
        let mut rx = backend.subscribe();
        let canceller = backend.clone();

        let observer = tokio::spawn(async move {
            let mut state = UiState::new(ThemeMode::Matugen, "test".into());
            let mut cancelled = false;
            while let Ok(event) = rx.recv().await {
                state.apply_event(&event);
                if !cancelled
                    && let Event::Progress {
                        percent: Some(p), ..
                    } = event
                    && p >= 20
                {
                    let task = state.current_task_id().expect("debe haber tarea activa");
                    assert!(canceller.cancel(task));
                    cancelled = true;
                }
                if matches!(event, Event::TaskFinished { .. }) {
                    break;
                }
            }
            (state, cancelled)
        });

        let id = PackageId::new(GemId::Arch, "extra", "gimp");
        let err = backend.install(id).await.unwrap_err();
        assert!(matches!(err, Error::Cancelled));

        let (state, cancelled) = observer.await.unwrap();
        assert!(cancelled);
        assert!(state.current_task_id().is_none());
        assert!(
            state.notices.is_empty(),
            "cancelar no debe producir aviso de error"
        );
    }

    #[tokio::test]
    async fn set_ignore_updates_toggles_flag_and_unsupported_creates_warning_notice() {
        let backend = mock_backend();
        let id = PackageId::new(GemId::Arch, "extra", "firefox");

        backend.set_ignore_updates(&id, true).await.unwrap();
        let updates = backend.updates().await.unwrap();
        assert!(!updates.iter().any(|u| u.id == id));

        let installed = backend.installed().await.unwrap();
        assert!(installed.iter().any(|p| p.id == id && p.ignored_updates));

        backend.set_ignore_updates(&id, false).await.unwrap();
        assert!(backend.updates().await.unwrap().iter().any(|u| u.id == id));

        let mut state = UiState::new(ThemeMode::Matugen, "test".into());
        let err = Error::Unsupported("firefox está en IgnorePkg".into());
        if let Error::Unsupported(reason) = err {
            state.push_notice(MessageLevel::Warning, "Ignorar actualizaciones", reason);
        }
        assert!(
            state
                .notices
                .iter()
                .any(|n| { n.level == MessageLevel::Warning && n.body.contains("IgnorePkg") })
        );
    }

    #[tokio::test]
    async fn downgrade_from_history_changes_installed_version_in_mock() {
        let backend = mock_backend();
        let id = PackageId::new(GemId::Arch, "extra", "neovim");

        let history = backend.history(&id).await.unwrap();
        let previous = history
            .iter()
            .find(|h| !h.is_current)
            .expect("el mock incluye versión anterior");

        backend
            .downgrade(id.clone(), previous.version.clone())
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
        assert!(neovim.has_update());
    }

    #[test]
    fn upgrade_confirm_allows_unchecking_unlocked_and_identifies_removals() {
        use gekko_core::RequestId;

        let opt_firefox = ConfirmOption {
            selected: true,
            locked: false,
            detail: Some("133.0-1 → 133.0.3-1".into()),
            ..ConfirmOption::new("firefox", "firefox")
        };
        let opt_mesa = ConfirmOption {
            selected: true,
            locked: false,
            detail: Some("24.2-1 → 24.3-1".into()),
            ..ConfirmOption::new("mesa", "mesa")
        };
        let opt_remove = ConfirmOption {
            selected: true,
            locked: true,
            detail: Some("se quitará".into()),
            ..ConfirmOption::new("remove:python-legacy", "python-legacy")
        };

        assert_ne!(
            classify_confirm_option(&opt_firefox),
            ConfirmOptionKind::Remove
        );
        assert_eq!(
            classify_confirm_option(&opt_remove),
            ConfirmOptionKind::Remove
        );

        let req = ConfirmRequest {
            id: RequestId(1),
            task: TaskId(1),
            title: "Actualizar paquetes".into(),
            body: "Revisa".into(),
            options: vec![opt_firefox, opt_mesa, opt_remove],
            multiple: true,
            accept_label: None,
            cancel_label: None,
        };

        // El usuario desmarca `mesa` (locked=false) y deja `firefox`.
        let resp = build_confirm_response(&req, true, &["firefox".into()]);
        assert!(resp.accepted);
        assert!(resp.selected.contains(&"firefox".into()));
        assert!(!resp.selected.contains(&"mesa".into()));
        assert!(resp.selected.contains(&"remove:python-legacy".into()));
    }

    #[test]
    fn classifies_aur_repo_and_removal_confirm_options() {
        let repo_opt = ConfirmOption::new("repo:go", "go");
        let aur_opt = ConfirmOption::new("aur:yay", "yay");
        let remove_opt = ConfirmOption::new("remove:old-pkg", "old-pkg");
        let std_opt = ConfirmOption::new("firefox", "Firefox");

        assert_eq!(
            classify_confirm_option(&repo_opt),
            ConfirmOptionKind::RepoDep
        );
        assert_eq!(
            classify_confirm_option(&aur_opt),
            ConfirmOptionKind::AurBuild
        );
        assert_eq!(
            classify_confirm_option(&remove_opt),
            ConfirmOptionKind::Remove
        );
        assert_eq!(
            classify_confirm_option(&std_opt),
            ConfirmOptionKind::Standard
        );
    }

    #[test]
    fn detects_pkgbuild_review_confirm_requests() {
        use gekko_core::RequestId;

        let simple = ConfirmRequest {
            id: RequestId(1),
            task: TaskId(1),
            title: "Desinstalar".into(),
            body: "¿Seguro que quieres desinstalar Neovim?".into(),
            options: Vec::new(),
            multiple: false,
            accept_label: None,
            cancel_label: None,
        };
        assert!(!is_pkgbuild_review(&simple));

        let pkgbuild_body = (1..=120)
            .map(|i| format!("# línea {i} del PKGBUILD\npkgname=yay"))
            .collect::<Vec<_>>()
            .join("\n");
        let pkgbuild_req = ConfirmRequest {
            id: RequestId(2),
            task: TaskId(1),
            title: "Revisa el PKGBUILD de yay".into(),
            body: pkgbuild_body,
            options: Vec::new(),
            multiple: false,
            accept_label: None,
            cancel_label: None,
        };
        assert!(is_pkgbuild_review(&pkgbuild_req));
    }

    #[test]
    fn sequential_aur_confirms_and_indeterminate_makepkg_logs() {
        use gekko_core::RequestId;

        let mut state = UiState::new(ThemeMode::Matugen, "test".into());
        let task = TaskId(42);
        state.apply_event(&Event::TaskStarted {
            task,
            title: "Instalando yay".into(),
        });
        assert_eq!(state.current_task_id(), Some(task));

        // 1. Herramientas faltantes -> 2. Resumen AUR -> 3. Revisión PKGBUILD
        for (req_id, title, body, opts) in [
            (
                RequestId(1),
                "Faltan herramientas para compilar",
                "Instalar base-devel y git",
                vec![ConfirmOption::new("repo:base-devel", "base-devel")],
            ),
            (
                RequestId(2),
                "Instalar desde el AUR",
                "Resumen AUR",
                vec![
                    ConfirmOption::new("repo:go", "go"),
                    ConfirmOption::new("aur:yay", "yay"),
                ],
            ),
            (
                RequestId(3),
                "Revisa el PKGBUILD de yay",
                "pkgname=yay\npkgver=12.4.2\nbuild() { make; }\n",
                Vec::new(),
            ),
        ] {
            let req = ConfirmRequest {
                id: req_id,
                task,
                title: title.into(),
                body: body.into(),
                options: opts,
                multiple: true,
                accept_label: None,
                cancel_label: None,
            };
            state.apply_event(&Event::Confirm(req));
        }

        // Compilación con progreso indeterminado y muchas líneas de makepkg
        state.apply_event(&Event::Status {
            task,
            text: "Compilando yay".into(),
        });
        state.apply_event(&Event::Progress {
            task,
            percent: None,
        });
        let initial_gen = state.log_generation;
        for i in 0..2100 {
            state.apply_event(&Event::Log {
                task,
                line: format!("makepkg línea {i}"),
            });
        }
        assert!(state.progress.is_none());
        assert!(state.logs.len() <= MAX_LOG_LINES);
        assert!(state.log_generation > initial_gen);
    }

    #[test]
    fn distinguishes_duplicate_repo_and_aur_packages() {
        let repo_pfetch = Package {
            id: PackageId::new(GemId::Arch, "chaotic-aur", "pfetch"),
            display_name: "pfetch".into(),
            summary: Some("System information tool".into()),
            kind: PackageKind::Other,
            installed_version: None,
            latest_version: Some("0.6.0-1".into()),
            icon: None,
            installed_size: Some(32 * 1024),
            ignored_updates: false,
        };
        let aur_pfetch = Package {
            id: PackageId::new(GemId::Arch, "aur", "pfetch"),
            display_name: "pfetch".into(),
            summary: Some("System information tool".into()),
            kind: PackageKind::Other,
            installed_version: None,
            latest_version: Some("0.6.0-2".into()),
            icon: None,
            installed_size: None,
            ignored_updates: false,
        };

        assert!(!is_aur_package(&repo_pfetch));
        assert!(is_aur_package(&aur_pfetch));
        assert_eq!(
            origin_badge_text(&repo_pfetch.id),
            t!("origin-repo", repo = "chaotic-aur")
        );
        assert_eq!(origin_badge_text(&aur_pfetch.id), "AUR");

        let mut state = UiState::new(ThemeMode::Matugen, "test".into());
        state.set_search_result(SearchResult {
            installed: Vec::new(),
            available: vec![repo_pfetch, aur_pfetch],
        });
        let dupes = state.duplicate_package_names();
        assert!(dupes.contains("pfetch"));
    }

    #[test]
    fn unsupported_downgrade_on_chaotic_aur_is_shown_as_warning_not_red_error() {
        let mut state = UiState::new(ThemeMode::Matugen, "test".into());
        let reason = "pfetch 0.6.0-1 no está en la caché, y el Arch Linux Archive solo tiene los repositorios oficiales (pfetch es de chaotic-aur)";

        // Simula primero la emisión de `Backend::run_task` con `MessageLevel::Error`
        state.apply_event(&Event::Message {
            task: Some(TaskId(7)),
            level: MessageLevel::Error,
            title: "Error".into(),
            body: reason.into(),
        });
        state.record_unsupported_warning("Aviso", reason);

        assert_eq!(state.notices.len(), 1);
        assert_eq!(state.notices[0].level, MessageLevel::Warning);
        assert_eq!(state.notices[0].body, reason);
        assert!(!state.notices.iter().any(|n| n.level == MessageLevel::Error));

        // También si `record_unsupported_warning` llega antes que el broadcast del backend
        let mut state_reversed = UiState::new(ThemeMode::Matugen, "test".into());
        let custom_reason = "esta gem no soporta esta operación";
        state_reversed.record_unsupported_warning("Aviso", custom_reason);
        state_reversed.apply_event(&Event::Message {
            task: Some(TaskId(8)),
            level: MessageLevel::Error,
            title: "Error".into(),
            body: custom_reason.into(),
        });
        assert_eq!(state_reversed.notices.len(), 1);
        assert_eq!(state_reversed.notices[0].level, MessageLevel::Warning);
    }

    #[test]
    fn downgrade_confirm_option_ignore_is_preselected_and_toggleable() {
        use gekko_core::RequestId;

        let opt = ConfirmOption {
            selected: true,
            locked: false,
            description: Some(
                "Si no, la próxima actualización lo volverá a subir de versión".into(),
            ),
            ..ConfirmOption::new("ignore", "No ofrecer actualizaciones de firefox")
        };
        assert_eq!(
            classify_confirm_option(&opt),
            ConfirmOptionKind::IgnoreUpdates
        );

        let req = ConfirmRequest {
            id: RequestId(11),
            task: TaskId(2),
            title: "Volver a firefox 133.0-1".into(),
            body: "firefox pasará de 133.0.3-1 a 133.0-1".into(),
            options: vec![opt],
            multiple: true,
            accept_label: None,
            cancel_label: None,
        };

        let kept = build_confirm_response(&req, true, &["ignore".into()]);
        assert_eq!(kept.selected, vec!["ignore"]);

        let unchecked = build_confirm_response(&req, true, &[]);
        assert!(unchecked.selected.is_empty());
    }

    #[test]
    fn formats_flatpak_origin_and_short_app_id() {
        let sys_id = PackageId::new(
            GemId::Flatpak,
            "system/flathub",
            "app/org.mozilla.firefox/x86_64/stable",
        );
        let user_id = PackageId::new(
            GemId::Flatpak,
            "user/flathub",
            "org.mozilla.firefox//stable",
        );
        let sys_scope = t!("origin-scope-system");
        let user_scope = t!("origin-scope-user");
        assert_eq!(origin_badge_text(&sys_id), format!("Flathub · {sys_scope}"));
        assert_eq!(
            origin_badge_text(&user_id),
            format!("Flathub · {user_scope}")
        );
        assert_eq!(format_flatpak_origin("flathub"), "Flathub");

        let pkg_full = Package {
            id: sys_id,
            display_name: "Firefox".into(),
            summary: Some("Navegador web".into()),
            kind: PackageKind::App,
            installed_version: Some("133.0".into()),
            latest_version: Some("133.0".into()),
            icon: None,
            installed_size: Some(120 * 1024 * 1024),
            ignored_updates: false,
        };
        assert_eq!(
            short_technical_id(&pkg_full).as_deref(),
            Some("org.mozilla.firefox")
        );

        let pkg_partial = Package {
            id: user_id,
            ..pkg_full
        };
        assert_eq!(
            short_technical_id(&pkg_partial).as_deref(),
            Some("org.mozilla.firefox")
        );
    }

    #[test]
    fn eopkg_origin_and_history_visibility() {
        let id = PackageId::new(GemId::Eopkg, "solus", "firefox");
        assert_eq!(origin_badge_text(&id), "Solus");
        assert!(!supports_package_history(GemId::Eopkg));
        assert!(supports_package_history(GemId::Arch));
        assert!(supports_package_history(GemId::Flatpak));
        assert_eq!(translate_info_key("info.component"), t!("info-component"));
        assert_eq!(
            translate_info_key("info.installed_size"),
            t!("info-installed-size")
        );
        assert_eq!(
            translate_info_key("info.distribution"),
            t!("info-distribution")
        );
    }

    #[test]
    fn settings_helpers_map_gems_and_locale() {
        // Todas seleccionadas -> None ("todas")
        assert_eq!(gems_to_config(&GemId::ALL), None);

        // Subconjunto -> lista ordenada en formato estable de GemId::as_str
        assert_eq!(
            gems_to_config(&[GemId::Flatpak, GemId::Arch]),
            Some(vec!["arch".into(), "flatpak".into()])
        );

        // Comparación inmune al orden (p. ej. lista migrada desde YAML de Python)
        let migrated = Config {
            gems: Some(vec!["appimage".into(), "arch".into(), "flatpak".into()]),
            ..Config::default()
        };
        let reordered = Config {
            gems: Some(vec!["arch".into(), "flatpak".into(), "appimage".into()]),
            ..Config::default()
        };
        let all_gems = Config::default();
        let only_arch = Config {
            gems: Some(vec!["arch".into()]),
            ..Config::default()
        };
        assert!(!gems_changed(&migrated, &reordered));
        assert!(gems_changed(&migrated, &all_gems));
        assert!(gems_changed(&all_gems, &only_arch));

        assert_eq!(normalize_locale_choice(None), None);
        assert_eq!(normalize_locale_choice(Some("")), None);
        assert_eq!(normalize_locale_choice(Some(" auto ")), None);
        assert_eq!(normalize_locale_choice(Some(" es ")), Some("es".into()));
    }

    #[test]
    fn appimage_origins_fields_and_history() {
        use gekko_core::InfoField;

        assert_eq!(translate_info_key("info.file"), t!("info-file"));
        assert_eq!(
            translate_info_key("info.update_source"),
            t!("info-update-source")
        );
        assert_eq!(translate_info_key("info.update_url"), t!("info-update-url"));
        assert_eq!(translate_info_key("info.categories"), t!("info-categories"));

        let es = gekko_i18n::Localizer::new("es");
        let en = gekko_i18n::Localizer::new("en");
        assert_eq!(es.format("info-categories", None), "Categorías");
        assert_eq!(en.format("info-categories", None), "Categories");
        assert_eq!(es.format("info-update-url", None), "URL de actualización");
        assert_eq!(en.format("info-update-url", None), "Update URL");
        assert_eq!(es.format("ui-update-url-save", None), "Guardar");
        assert_eq!(es.format("ui-update-url-clear", None), "Quitar");
        assert_eq!(en.format("ui-update-url-save", None), "Save");
        assert_eq!(en.format("ui-update-url-clear", None), "Remove");
        assert_eq!(
            es.format("ui-btn-upgrade-from-file", None),
            "Actualizar desde archivo…"
        );
        assert_eq!(
            en.format("ui-btn-upgrade-from-file", None),
            "Update from file…"
        );

        let std_id = PackageId::new(GemId::AppImage, "appimage", "localsend");
        let imp_id = PackageId::new(GemId::AppImage, "imported", "epic_games_launcher");
        let hub_id = PackageId::new(GemId::AppImage, "appimagehub", "Obsidian");
        assert_eq!(origin_badge_text(&std_id), "AppImage");
        assert_eq!(origin_badge_text(&imp_id), t!("origin-imported"));
        assert_eq!(origin_badge_text(&hub_id), "AppImageHub");
        assert!(!is_imported_appimage(&std_id));
        assert!(is_imported_appimage(&imp_id));
        assert!(!is_imported_appimage(&hub_id));
        assert!(is_appimagehub_package(&hub_id));
        assert!(!is_appimagehub_package(&std_id));
        assert!(!supports_package_history(GemId::AppImage));

        let installed_ai = Package {
            id: imp_id,
            display_name: "Epic Games Launcher".into(),
            summary: None,
            kind: PackageKind::App,
            installed_version: Some("1.0".into()),
            latest_version: Some("1.0".into()),
            icon: None,
            installed_size: None,
            ignored_updates: false,
        };
        let available_ai = Package {
            id: hub_id,
            installed_version: None,
            ..installed_ai.clone()
        };
        let installed_arch = Package {
            id: PackageId::new(GemId::Arch, "extra", "firefox"),
            ..installed_ai.clone()
        };
        assert!(supports_upgrade_from_file(&installed_ai));
        assert!(!supports_upgrade_from_file(&available_ai));
        assert!(!supports_upgrade_from_file(&installed_arch));
        assert!(supports_update_url(&installed_ai));
        assert!(!supports_update_url(&available_ai));
        assert!(!supports_update_url(&installed_arch));

        let info_empty = PackageInfo::default();
        assert_eq!(info_update_url(&info_empty), None);
        let info_with_url = PackageInfo {
            fields: vec![InfoField {
                key: "info.update_url".into(),
                value: " https://example.com/App-x86_64.AppImage ".into(),
            }],
            ..PackageInfo::default()
        };
        assert_eq!(
            info_update_url(&info_with_url),
            Some("https://example.com/App-x86_64.AppImage")
        );
    }

    #[test]
    fn github_fields_origin_history_and_search_hint() {
        assert_eq!(translate_info_key("info.repository"), t!("info-repository"));
        assert_eq!(translate_info_key("info.branch"), t!("info-branch"));
        assert_eq!(
            translate_info_key("info.last_commit"),
            t!("info-last-commit")
        );
        assert_eq!(translate_info_key("info.stars"), t!("info-stars"));
        assert_eq!(translate_info_key("info.archived"), t!("info-archived"));
        assert_eq!(
            translate_info_key_for_gem(GemId::Github, "info.file"),
            t!("info-file-github")
        );
        assert_eq!(
            translate_info_key_for_gem(GemId::AppImage, "info.file"),
            t!("info-file")
        );
        assert_eq!(
            translate_info_key("info.custom_future"),
            "info.custom_future"
        );

        let gh_id = PackageId::new(GemId::Github, "github", "dylanaraps/pfetch");
        assert_eq!(origin_badge_text(&gh_id), "GitHub");
        assert!(!supports_package_history(GemId::Github));

        assert_eq!(
            search_placeholder_text(false, None),
            t!("search-placeholder-all")
        );
        assert_eq!(
            search_placeholder_text(false, Some(GemId::Github)),
            t!("search-placeholder-github")
        );

        let es = gekko_i18n::Localizer::new("es");
        let en = gekko_i18n::Localizer::new("en");
        assert_eq!(es.format("info-file-github", None), "Ruta del clon");
        assert_eq!(en.format("info-file-github", None), "Clone path");
        assert_eq!(es.format("origin-imported", None), "Importada");
        assert_eq!(en.format("origin-imported", None), "Imported");
        assert!(
            es.format("search-placeholder-all", None)
                .contains("dueño/repo o gh:texto")
        );
        assert!(
            en.format("search-placeholder-all", None)
                .contains("owner/repo or gh:text")
        );
    }

    #[test]
    fn github_build_confirm_radio_and_info_fields() {
        use gekko_core::RequestId;

        assert_eq!(
            translate_info_key("info.build_method"),
            t!("info-build-method")
        );
        assert_eq!(translate_info_key("info.artifacts"), t!("info-artifacts"));

        let es = gekko_i18n::Localizer::new("es");
        let en = gekko_i18n::Localizer::new("en");
        assert_eq!(
            es.format("info-build-method", None),
            "Método de compilación"
        );
        assert_eq!(en.format("info-build-method", None), "Build method");
        assert_eq!(es.format("info-artifacts", None), "Instalado como");
        assert_eq!(en.format("info-artifacts", None), "Installed as");

        let clone_opt = ConfirmOption {
            selected: true,
            ..ConfirmOption::new("clone-only", "Solo clonar (sin compilar)")
        };
        let build_opt = ConfirmOption {
            selected: false,
            description: Some("cargo install --path . --locked --force".into()),
            ..ConfirmOption::new("build", "Compilar e instalar con Cargo (Rust)")
        };
        assert_eq!(
            classify_confirm_option(&clone_opt),
            ConfirmOptionKind::Standard
        );
        assert_eq!(
            classify_confirm_option(&build_opt),
            ConfirmOptionKind::RepoBuild
        );

        let body = "yo/hola ya está clonado. También se puede compilar e instalar con Cargo (Rust):\n\ncargo install --path . --locked --force\n\nCompilar ejecuta código del repositorio en tu equipo (como tu usuario, nunca como root). Hazlo solo si confías en yo/hola.";
        let parts = split_repo_build_body(body);
        assert_eq!(
            parts.intro.as_deref(),
            Some("yo/hola ya está clonado. También se puede compilar e instalar con Cargo (Rust):")
        );
        assert_eq!(
            parts.command.as_deref(),
            Some("cargo install --path . --locked --force")
        );
        assert!(parts.warning.contains("ejecuta código del repositorio"));

        let two_parts = split_repo_build_body("Intro\n\nAviso de seguridad");
        assert_eq!(two_parts.intro.as_deref(), Some("Intro"));
        assert_eq!(two_parts.command, None);
        assert_eq!(two_parts.warning, "Aviso de seguridad");

        let one_part = split_repo_build_body("Solo aviso");
        assert_eq!(one_part.intro, None);
        assert_eq!(one_part.command, None);
        assert_eq!(one_part.warning, "Solo aviso");

        let req = ConfirmRequest {
            id: RequestId(21),
            task: TaskId(3),
            title: "¿Compilar yo/hola?".into(),
            body: body.into(),
            options: vec![clone_opt, build_opt],
            multiple: false,
            accept_label: None,
            cancel_label: None,
        };
        assert!(is_repo_build_confirm(&req));
        assert!(!is_pkgbuild_review(&req));

        let default_resp = build_confirm_response(&req, true, &["clone-only".into()]);
        assert!(default_resp.accepted);
        assert_eq!(default_resp.selected, vec!["clone-only"]);

        let build_resp = build_confirm_response(&req, true, &["build".into()]);
        assert!(build_resp.accepted);
        assert_eq!(build_resp.selected, vec!["build"]);

        let cancelled = build_confirm_response(&req, false, &["build".into()]);
        assert!(!cancelled.accepted);
        assert!(cancelled.selected.is_empty());

        // Una confirmación larga de 3 líneas (p. ej. recompilar tras git pull) no debe tratarse como PKGBUILD
        let rebuild_req = ConfirmRequest {
            id: RequestId(22),
            task: TaskId(4),
            title: "¿Recompilar organizacion-ejemplo/proyecto-con-nombre-bastante-largo?".into(),
            body: "organizacion-ejemplo/proyecto-con-nombre-bastante-largo se compiló con PKGBUILD. ¿Recompilarlo y reinstalarlo con los cambios nuevos y dependencias actualizadas en este equipo?\n\nmakepkg -f -c --noconfirm --nocheck && pacman -U <*.pkg.tar.zst>".into(),
            options: Vec::new(),
            multiple: false,
            accept_label: None,
            cancel_label: None,
        };
        assert!(rebuild_req.body.len() > 240);
        assert!(!is_pkgbuild_review(&rebuild_req));
    }
}
