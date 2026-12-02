//! Motor de temas GTK4 con soporte nativo para Matugen, GTK del sistema, Aurora (oscuro) y Claro.
//!
//! Lee declaraciones `@define-color` siguiendo `@import` relativos en el mismo orden de
//! preferencia que la versión Python (`bauh/stylesheet.py`), sin depender de `libadwaita`.

use gekko_i18n::t;
use gtk4::CssProvider;
use gtk4::gdk;
use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

const MAX_IMPORT_DEPTH: usize = 3;
const MAX_REF_ITERATIONS: usize = 10;
const MIN_SURFACE_CONTRAST: f64 = 1.06;

/// Modos de tema seleccionables desde la interfaz.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeMode {
    /// Sigue Matugen (`~/.config/gekko-bauh/matugen-colors.css`, `~/.cache/matugen/colors-gtk.css`)
    /// y como respaldo los colores GTK4 del sistema (`~/.config/gtk-4.0/gtk.css`), con base Aurora.
    #[default]
    Matugen,
    /// Tema oscuro Aurora propio de gekko-bauh.
    Aurora,
    /// Tema claro nativo.
    Light,
}

impl ThemeMode {
    pub const ALL: [ThemeMode; 3] = [ThemeMode::Matugen, ThemeMode::Aurora, ThemeMode::Light];

    pub fn label(self) -> String {
        match self {
            ThemeMode::Matugen => t!("theme-matugen"),
            ThemeMode::Aurora => t!("theme-aurora"),
            ThemeMode::Light => t!("theme-light"),
        }
    }

    pub fn from_index(index: u32) -> Self {
        match index {
            1 => ThemeMode::Aurora,
            2 => ThemeMode::Light,
            _ => ThemeMode::Matugen,
        }
    }

    pub fn to_index(self) -> u32 {
        match self {
            ThemeMode::Matugen => 0,
            ThemeMode::Aurora => 1,
            ThemeMode::Light => 2,
        }
    }

    /// Valor estable para guardar en `config.toml` (`ui.theme`).
    pub fn as_config_str(self) -> &'static str {
        match self {
            ThemeMode::Matugen => "matugen",
            ThemeMode::Aurora => "aurora",
            ThemeMode::Light => "light",
        }
    }

    /// Interpreta `ui.theme` desde `config.toml` (por omisión: `Matugen`).
    pub fn from_config_str(value: Option<&str>) -> Self {
        match value.map(str::trim) {
            Some(v) if v.eq_ignore_ascii_case("aurora") || v.eq_ignore_ascii_case("dark") => {
                ThemeMode::Aurora
            }
            Some(v) if v.eq_ignore_ascii_case("light") || v.eq_ignore_ascii_case("claro") => {
                ThemeMode::Light
            }
            _ => ThemeMode::Matugen,
        }
    }
}

/// Paleta resuelta en formato hexadecimal `#RRGGBB`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Palette {
    pub window_bg: String,
    pub view_bg: String,
    pub sidebar_bg: String,
    pub card_bg: String,
    pub hover_bg: String,
    pub border: String,
    pub fg: String,
    pub fg_muted: String,
    pub accent: String,
    pub accent_fg: String,
    pub accent_hover: String,
    pub success: String,
    pub warning: String,
    pub error: String,
    pub source_label: String,
}

impl Palette {
    pub fn aurora() -> Self {
        Self {
            window_bg: "#161B22".into(),
            view_bg: "#0D1117".into(),
            sidebar_bg: "#21262D".into(),
            card_bg: "#282F38".into(),
            hover_bg: "#2F3844".into(),
            border: "#30363D".into(),
            fg: "#E6EDF3".into(),
            fg_muted: "#8B949E".into(),
            accent: "#58A6FF".into(),
            accent_fg: "#0D1117".into(),
            accent_hover: "#79C0FF".into(),
            success: "#7EE787".into(),
            warning: "#E3B341".into(),
            error: "#FF7B72".into(),
            source_label: t!("theme-source-aurora"),
        }
    }

    pub fn light() -> Self {
        Self {
            window_bg: "#F6F8FA".into(),
            view_bg: "#FFFFFF".into(),
            sidebar_bg: "#EAEFF5".into(),
            card_bg: "#FFFFFF".into(),
            hover_bg: "#E2E8F0".into(),
            border: "#D0D7DE".into(),
            fg: "#1F2328".into(),
            fg_muted: "#59636E".into(),
            accent: "#0969DA".into(),
            accent_fg: "#FFFFFF".into(),
            accent_hover: "#0550AE".into(),
            success: "#1A7F37".into(),
            warning: "#9A6700".into(),
            error: "#CF222E".into(),
            source_label: t!("theme-source-light"),
        }
    }

    /// Construye una paleta a partir de los colores `@define-color` de Matugen/GTK,
    /// rellenando cualquier clave faltante con `fallback`.
    pub fn from_dynamic_colors(
        colors: &HashMap<String, String>,
        fallback: &Palette,
        source_label: impl Into<String>,
    ) -> Self {
        let pick = |names: &[&str], default: &str| -> String {
            for name in names {
                if let Some(val) = colors.get(*name) {
                    return val.clone();
                }
            }
            default.to_string()
        };

        let window_bg = pick(&["window_bg_color", "theme_bg_color"], &fallback.window_bg);
        let view_bg = pick(&["view_bg_color", "theme_base_color"], &fallback.view_bg);
        let fg = pick(&["window_fg_color", "theme_fg_color"], &fallback.fg);
        let raw_sidebar = pick(
            &["sidebar_bg_color", "headerbar_bg_color"],
            &fallback.sidebar_bg,
        );
        let raw_card = pick(&["card_bg_color", "popover_bg_color"], &fallback.card_bg);
        let accent = pick(
            &["accent_color", "accent_bg_color", "theme_selected_bg_color"],
            &fallback.accent,
        );
        let accent_fg = colors
            .get("accent_fg_color")
            .cloned()
            .unwrap_or_else(|| contrast_color(&accent));
        let error = pick(&["destructive_color", "error_color"], &fallback.error);
        let warning = pick(&["warning_color"], &fallback.warning);
        let success = pick(&["success_color"], &fallback.success);

        let sidebar_bg = separate_from(&raw_sidebar, &window_bg, &fg, 0.07);
        let card_bg = separate_from(&raw_card, &window_bg, &fg, 0.13);
        let border = colors
            .get("border_color")
            .cloned()
            .unwrap_or_else(|| separate_from(&card_bg, &window_bg, &fg, 0.20));
        let fg_muted =
            blend_colors(&fg, &window_bg, 0.65).unwrap_or_else(|| fallback.fg_muted.clone());
        let hover_bg =
            blend_colors(&card_bg, &fg, 0.88).unwrap_or_else(|| fallback.hover_bg.clone());
        let accent_hover =
            blend_colors(&accent, &fg, 0.85).unwrap_or_else(|| fallback.accent_hover.clone());

        Self {
            window_bg,
            view_bg,
            sidebar_bg,
            card_bg,
            hover_bg,
            border,
            fg,
            fg_muted,
            accent,
            accent_fg,
            accent_hover,
            success,
            warning,
            error,
            source_label: source_label.into(),
        }
    }
}

/// Resuelve la paleta efectiva para el `ThemeMode` elegido.
pub fn resolve_palette(mode: ThemeMode) -> Palette {
    match mode {
        ThemeMode::Aurora => Palette::aurora(),
        ThemeMode::Light => Palette::light(),
        ThemeMode::Matugen => load_matugen_palette(),
    }
}

/// Busca archivos de color de Matugen y GTK4 en el sistema y construye la paleta dinámica.
pub fn load_matugen_palette() -> Palette {
    let fallback = Palette::aurora();
    let groups: [(String, Vec<PathBuf>); 3] = [
        (
            t!("theme-source-matugen-user"),
            vec![expand_home("~/.config/gekko-bauh/matugen-colors.css")],
        ),
        (
            t!("theme-source-matugen-cache"),
            vec![expand_home("~/.cache/matugen/colors-gtk.css")],
        ),
        (
            t!("theme-source-gtk-system"),
            vec![
                PathBuf::from("/etc/gtk-4.0/gtk.css"),
                expand_home("~/.config/gtk-4.0/gtk.css"),
            ],
        ),
    ];

    for (label, paths) in groups {
        let colors = read_color_group(&paths);
        if !colors.is_empty() {
            return Palette::from_dynamic_colors(&colors, &fallback, label);
        }
    }

    Palette {
        source_label: t!("theme-source-matugen-fallback"),
        ..fallback
    }
}

/// Registra un `CssProvider` de aplicación en el display actual y aplica el tema indicado.
pub fn attach_provider(mode: ThemeMode) -> (CssProvider, Palette) {
    let provider = CssProvider::new();
    if let Some(display) = gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
    let palette = apply_theme(&provider, mode);
    (provider, palette)
}

/// Carga el CSS resuelto para `mode` dentro de `provider` y devuelve la paleta aplicada.
pub fn apply_theme(provider: &CssProvider, mode: ThemeMode) -> Palette {
    let palette = resolve_palette(mode);
    let css = build_css(&palette);
    provider.load_from_string(&css);
    palette
}

/// Genera el CSS completo de GTK4 a partir de una `Palette`.
pub fn build_css(p: &Palette) -> String {
    format!(
        r#"
@define-color gekko_window_bg {window_bg};
@define-color gekko_view_bg {view_bg};
@define-color gekko_sidebar_bg {sidebar_bg};
@define-color gekko_card_bg {card_bg};
@define-color gekko_hover_bg {hover_bg};
@define-color gekko_border {border};
@define-color gekko_fg {fg};
@define-color gekko_fg_muted {fg_muted};
@define-color gekko_accent {accent};
@define-color gekko_accent_fg {accent_fg};
@define-color gekko_accent_hover {accent_hover};
@define-color gekko_success {success};
@define-color gekko_warning {warning};
@define-color gekko_error {error};

window.gekko-window,
window.gekko-dialog {{
    background-color: @gekko_window_bg;
    color: @gekko_fg;
}}

.gekko-header {{
    background-color: @gekko_sidebar_bg;
    border-bottom: 1px solid @gekko_border;
    padding: 10px 14px;
}}

.gekko-title {{
    font-size: 16px;
    font-weight: 700;
    color: @gekko_fg;
}}

.gekko-subtitle {{
    font-size: 11px;
    color: @gekko_fg_muted;
}}

.gekko-toolbar {{
    background-color: @gekko_window_bg;
    border-bottom: 1px solid @gekko_border;
    padding: 8px 14px;
}}

entry.gekko-search,
searchentry.gekko-search {{
    background-color: @gekko_view_bg;
    color: @gekko_fg;
    border: 1px solid @gekko_border;
    border-radius: 8px;
    padding: 4px 8px;
    min-height: 32px;
}}

entry.gekko-search:focus-within,
searchentry.gekko-search:focus-within {{
    border-color: @gekko_accent;
}}

button.gekko-btn {{
    background-color: @gekko_sidebar_bg;
    color: @gekko_fg;
    border: 1px solid @gekko_border;
    border-radius: 8px;
    padding: 5px 12px;
    font-weight: 600;
}}

button.gekko-btn:hover {{
    background-color: @gekko_hover_bg;
}}

button.gekko-btn-primary {{
    background-color: @gekko_accent;
    color: @gekko_accent_fg;
    border: 1px solid @gekko_accent;
    border-radius: 8px;
    padding: 5px 12px;
    font-weight: 700;
}}

button.gekko-btn-primary:hover {{
    background-color: @gekko_accent_hover;
}}

button.gekko-btn-danger {{
    background-color: transparent;
    color: @gekko_error;
    border: 1px solid @gekko_error;
    border-radius: 8px;
    padding: 5px 10px;
    font-weight: 600;
}}

button.gekko-btn-danger:hover {{
    background-color: alpha(@gekko_error, 0.16);
}}

button.gekko-chip {{
    background-color: @gekko_view_bg;
    color: @gekko_fg;
    border: 1px solid @gekko_border;
    border-radius: 16px;
    padding: 3px 11px;
    font-size: 12px;
    font-weight: 600;
}}

button.gekko-chip:checked,
button.gekko-chip.active {{
    background-color: @gekko_accent;
    color: @gekko_accent_fg;
    border-color: @gekko_accent;
}}

.gekko-table-header {{
    background-color: @gekko_sidebar_bg;
    border-bottom: 1px solid @gekko_border;
    padding: 6px 14px;
    font-size: 11px;
    font-weight: 700;
    color: @gekko_fg_muted;
}}

list.gekko-list {{
    background-color: @gekko_view_bg;
    color: @gekko_fg;
}}

list.gekko-list row {{
    padding: 8px 12px;
    border-bottom: 1px solid alpha(@gekko_border, 0.55);
    background-color: transparent;
}}

list.gekko-list row:hover {{
    background-color: alpha(@gekko_hover_bg, 0.65);
}}

list.gekko-list row:selected {{
    background-color: alpha(@gekko_accent, 0.18);
}}

.gekko-pkg-name {{
    font-weight: 700;
    font-size: 13px;
    color: @gekko_fg;
}}

.gekko-pkg-summary {{
    font-size: 12px;
    color: @gekko_fg_muted;
}}

.gekko-pkg-id {{
    font-size: 11px;
    color: @gekko_fg_muted;
}}

.gekko-pkg-icon {{
    border-radius: 6px;
}}

.gekko-screenshot-frame {{
    background-color: @gekko_view_bg;
    border: 1px solid @gekko_border;
    border-radius: 8px;
    padding: 6px;
}}

.gekko-badge {{
    border-radius: 10px;
    padding: 2px 8px;
    font-size: 11px;
    font-weight: 700;
    background-color: @gekko_card_bg;
    color: @gekko_fg;
    border: 1px solid @gekko_border;
}}

.gekko-badge-arch {{
    background-color: alpha(@gekko_accent, 0.18);
    color: @gekko_accent;
    border-color: alpha(@gekko_accent, 0.45);
}}

.gekko-badge-aur {{
    background-color: alpha(@gekko_warning, 0.22);
    color: @gekko_warning;
    border-color: alpha(@gekko_warning, 0.65);
}}

.gekko-badge-flatpak {{
    background-color: alpha(@gekko_success, 0.16);
    color: @gekko_success;
    border-color: alpha(@gekko_success, 0.45);
}}

.gekko-badge-imported {{
    background-color: alpha(@gekko_warning, 0.18);
    color: @gekko_warning;
    border-color: alpha(@gekko_warning, 0.55);
}}

.gekko-badge-update {{
    background-color: alpha(@gekko_warning, 0.20);
    color: @gekko_warning;
    border-color: alpha(@gekko_warning, 0.55);
}}

.gekko-badge-installed {{
    background-color: alpha(@gekko_success, 0.16);
    color: @gekko_success;
    border-color: alpha(@gekko_success, 0.45);
}}

.gekko-badge-danger {{
    background-color: alpha(@gekko_error, 0.18);
    color: @gekko_error;
    border-color: alpha(@gekko_error, 0.55);
}}

.gekko-badge-ignored {{
    background-color: alpha(@gekko_fg_muted, 0.16);
    color: @gekko_fg_muted;
    border-color: alpha(@gekko_fg_muted, 0.45);
}}

.gekko-inspector {{
    background-color: @gekko_window_bg;
    border-left: 1px solid @gekko_border;
    padding: 12px;
}}

.gekko-card {{
    background-color: @gekko_card_bg;
    border: 1px solid @gekko_border;
    border-radius: 10px;
    padding: 10px 12px;
}}

.gekko-banner-info {{
    background-color: alpha(@gekko_accent, 0.16);
    border: 1px solid @gekko_accent;
    border-radius: 8px;
    padding: 8px 12px;
    color: @gekko_fg;
}}

.gekko-banner-warning {{
    background-color: alpha(@gekko_warning, 0.18);
    border: 1px solid @gekko_warning;
    border-radius: 8px;
    padding: 8px 12px;
    color: @gekko_fg;
}}

.gekko-banner-error {{
    background-color: alpha(@gekko_error, 0.20);
    border: 1px solid @gekko_error;
    border-radius: 8px;
    padding: 8px 12px;
    color: @gekko_fg;
}}

.gekko-statusbar {{
    background-color: @gekko_sidebar_bg;
    border-top: 1px solid @gekko_border;
    padding: 8px 14px;
}}

progressbar.gekko-progress trough {{
    background-color: @gekko_view_bg;
    border: 1px solid @gekko_border;
    border-radius: 6px;
    min-height: 8px;
}}

progressbar.gekko-progress progress {{
    background-color: @gekko_accent;
    border-radius: 6px;
    min-height: 8px;
}}

textview.gekko-log,
textview.gekko-log text {{
    background-color: @gekko_view_bg;
    color: @gekko_fg;
    font-family: monospace;
    font-size: 12px;
}}

.gekko-log-frame {{
    background-color: @gekko_view_bg;
    border-top: 1px solid @gekko_border;
    padding: 8px 12px;
}}

.gekko-confirm-option {{
    background-color: @gekko_card_bg;
    border: 1px solid @gekko_border;
    border-radius: 8px;
    padding: 8px 10px;
}}

.gekko-confirm-option-remove {{
    background-color: alpha(@gekko_error, 0.14);
    border: 1px solid alpha(@gekko_error, 0.65);
    border-radius: 8px;
    padding: 8px 10px;
}}

.gekko-confirm-option-aur {{
    background-color: alpha(@gekko_warning, 0.10);
    border: 1px solid alpha(@gekko_warning, 0.55);
    border-radius: 8px;
    padding: 8px 10px;
}}

.gekko-confirm-option-selected {{
    border-color: @gekko_accent;
    background-color: alpha(@gekko_accent, 0.12);
}}

.gekko-confirm-option-aur.gekko-confirm-option-selected {{
    border-color: @gekko_warning;
    background-color: alpha(@gekko_warning, 0.18);
}}

.gekko-confirm-cmd {{
    background-color: @gekko_view_bg;
    color: @gekko_fg;
    border: 1px solid @gekko_border;
    border-radius: 6px;
    padding: 6px 10px;
    font-family: monospace;
    font-size: 12px;
}}

.gekko-pkgbuild-frame {{
    background-color: @gekko_view_bg;
    border: 1px solid @gekko_border;
    border-radius: 8px;
    padding: 4px;
}}

textview.gekko-pkgbuild,
textview.gekko-pkgbuild text {{
    background-color: @gekko_view_bg;
    color: @gekko_fg;
    font-family: monospace;
    font-size: 12px;
}}
"#,
        window_bg = p.window_bg,
        view_bg = p.view_bg,
        sidebar_bg = p.sidebar_bg,
        card_bg = p.card_bg,
        hover_bg = p.hover_bg,
        border = p.border,
        fg = p.fg,
        fg_muted = p.fg_muted,
        accent = p.accent,
        accent_fg = p.accent_fg,
        accent_hover = p.accent_hover,
        success = p.success,
        warning = p.warning,
        error = p.error,
    )
}

/// Lee un grupo de archivos CSS en orden (los últimos tienen prioridad) y resuelve sus referencias.
pub fn read_color_group(paths: &[PathBuf]) -> HashMap<String, String> {
    let mut raw = HashMap::new();
    for path in paths {
        if path.is_file() {
            let mut visited = HashSet::new();
            let parsed = read_define_colors(path, &mut visited, 0);
            raw.extend(parsed);
        }
    }
    resolve_color_references(&raw)
}

fn expand_home(path: &str) -> PathBuf {
    if let Some(rest) = path.strip_prefix("~/")
        && let Ok(home) = env::var("HOME")
    {
        return PathBuf::from(home).join(rest);
    }
    PathBuf::from(path)
}

fn read_define_colors(
    path: &Path,
    visited: &mut HashSet<PathBuf>,
    depth: usize,
) -> HashMap<String, String> {
    if depth > MAX_IMPORT_DEPTH {
        return HashMap::new();
    }

    let canonical = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    if !visited.insert(canonical.clone()) {
        return HashMap::new();
    }

    let Ok(content) = fs::read_to_string(&canonical) else {
        return HashMap::new();
    };

    let base_dir = canonical.parent().unwrap_or_else(|| Path::new("."));
    let stripped = strip_css_comments(&content);

    let mut colors = HashMap::new();
    for statement in stripped.split(';') {
        let trimmed = statement.trim();
        if let Some(import_target) = parse_import_statement(trimmed) {
            if let Some(resolved) = resolve_import_path(&import_target, base_dir) {
                colors.extend(read_define_colors(&resolved, visited, depth + 1));
            }
        } else if let Some((name, value)) = parse_define_color_statement(trimmed) {
            colors.insert(name, value);
        }
    }
    colors
}

fn strip_css_comments(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        if let Some(end) = after.find("*/") {
            rest = &after[end + 2..];
        } else {
            return out;
        }
    }
    out.push_str(rest);
    out
}

fn parse_import_statement(stmt: &str) -> Option<String> {
    let rest = stmt.strip_prefix("@import")?.trim();
    let inner = if let Some(after_url) = rest.strip_prefix("url(") {
        after_url.strip_suffix(')')?.trim()
    } else {
        rest
    };
    let unquoted = inner.trim_matches('"').trim_matches('\'').trim();
    if unquoted.is_empty() {
        None
    } else {
        Some(unquoted.to_string())
    }
}

fn resolve_import_path(import_target: &str, base_dir: &Path) -> Option<PathBuf> {
    let cleaned = import_target
        .strip_prefix("file://")
        .unwrap_or(import_target);
    let candidate = if cleaned.starts_with("~/") {
        expand_home(cleaned)
    } else {
        let p = PathBuf::from(cleaned);
        if p.is_absolute() { p } else { base_dir.join(p) }
    };
    candidate.is_file().then_some(candidate)
}

fn parse_define_color_statement(stmt: &str) -> Option<(String, String)> {
    let rest = stmt.strip_prefix("@define-color")?.trim();
    let mut parts = rest.splitn(2, char::is_whitespace);
    let name = parts.next()?.trim();
    let value = parts.next()?.trim();
    if name.is_empty() || value.is_empty() {
        return None;
    }
    Some((name.to_string(), value.to_string()))
}

fn split_top_level_args(expr: &str) -> Vec<&str> {
    let mut args = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    for (idx, ch) in expr.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                args.push(expr[start..idx].trim());
                start = idx + 1;
            }
            _ => {}
        }
    }
    args.push(expr[start..].trim());
    args
}

fn unwrap_color_function(value: &str) -> String {
    let mut current = value.trim().to_string();
    let wrappers = [
        "alpha",
        "shade",
        "mix",
        "darker",
        "lighter",
        "transparentize",
    ];

    for _ in 0..MAX_REF_ITERATIONS {
        let lower = current.to_ascii_lowercase();
        let matched = wrappers.iter().find_map(|func| {
            let after_name = lower.strip_prefix(func)?;
            let trimmed = after_name.trim_start();
            if trimmed.starts_with('(') && current.ends_with(')') {
                let open_idx = current.find('(')?;
                Some(&current[open_idx + 1..current.len() - 1])
            } else {
                None
            }
        });

        let Some(inner) = matched else {
            break;
        };
        let args = split_top_level_args(inner);
        let Some(first) = args.first() else {
            break;
        };
        current = (*first).to_string();
    }
    current
}

fn resolve_color_references(raw: &HashMap<String, String>) -> HashMap<String, String> {
    let mut values: HashMap<String, String> = raw
        .iter()
        .map(|(k, v)| (k.clone(), unwrap_color_function(v)))
        .collect();

    for _ in 0..MAX_REF_ITERATIONS {
        let mut changed = false;
        let snapshot = values.clone();
        for (key, value) in &mut values {
            if let Some(target_name) = value.strip_prefix('@')
                && let Some(target_val) = snapshot.get(target_name)
                && target_val != value
                && target_name != key
            {
                *value = unwrap_color_function(target_val);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }

    values
        .into_iter()
        .filter_map(|(k, v)| normalize_color(&v).map(|hex| (k, hex)))
        .collect()
}

/// Normaliza colores `#RGB`, `#RGBA`, `#RRGGBB`, `#RRGGBBAA`, `rgb(...)`, `rgba(...)` o nombres CSS a `#RRGGBB`.
pub fn normalize_color(color: &str) -> Option<String> {
    let value = color.trim();
    if let Some(hex) = value.strip_prefix('#') {
        if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        let expanded = match hex.len() {
            3 | 4 => hex.chars().take(3).flat_map(|c| [c, c]).collect::<String>(),
            6 | 8 => hex[..6].to_string(),
            _ => return None,
        };
        return Some(format!("#{}", expanded.to_ascii_uppercase()));
    }

    if let Some((r, g, b)) = parse_rgb_function(value) {
        return Some(format!("#{r:02X}{g:02X}{b:02X}"));
    }

    css_color_name_to_hex(&value.to_ascii_lowercase()).map(str::to_string)
}

fn parse_rgb_function(value: &str) -> Option<(u8, u8, u8)> {
    let lower = value.to_ascii_lowercase();
    let inner = lower
        .strip_prefix("rgba(")
        .or_else(|| lower.strip_prefix("rgb("))?
        .strip_suffix(')')?;
    let args = split_top_level_args(inner);
    if args.len() != 3 && args.len() != 4 {
        return None;
    }

    let mut channels = [0u8; 3];
    for (slot, arg) in channels.iter_mut().zip(args.iter().take(3)) {
        let numeric = if let Some(pct) = arg.strip_suffix('%') {
            pct.trim().parse::<f64>().ok()? * 255.0 / 100.0
        } else {
            arg.parse::<f64>().ok()?
        };
        *slot = numeric.round().clamp(0.0, 255.0) as u8;
    }
    Some((channels[0], channels[1], channels[2]))
}

fn css_color_name_to_hex(name: &str) -> Option<&'static str> {
    match name {
        "black" | "transparent" => Some("#000000"),
        "white" => Some("#FFFFFF"),
        "red" => Some("#FF0000"),
        "green" => Some("#008000"),
        "blue" => Some("#0000FF"),
        "gray" | "grey" => Some("#808080"),
        "silver" => Some("#C0C0C0"),
        "orange" => Some("#FFA500"),
        "yellow" => Some("#FFFF00"),
        "purple" => Some("#800080"),
        "navy" => Some("#000080"),
        "teal" => Some("#008080"),
        "lime" => Some("#00FF00"),
        "maroon" => Some("#800000"),
        "olive" => Some("#808000"),
        "aqua" | "cyan" => Some("#00FFFF"),
        "fuchsia" | "magenta" => Some("#FF00FF"),
        _ => None,
    }
}

fn parse_hex_rgb(color: &str) -> Option<(u8, u8, u8)> {
    let normalized = normalize_color(color)?;
    let digits = normalized.strip_prefix('#')?;
    let r = u8::from_str_radix(&digits[0..2], 16).ok()?;
    let g = u8::from_str_radix(&digits[2..4], 16).ok()?;
    let b = u8::from_str_radix(&digits[4..6], 16).ok()?;
    Some((r, g, b))
}

fn color_luminance(color: &str) -> Option<f64> {
    let (r, g, b) = parse_hex_rgb(color)?;
    Some((0.2126 * f64::from(r) + 0.7152 * f64::from(g) + 0.0722 * f64::from(b)) / 255.0)
}

fn contrast_ratio(first: &str, second: &str) -> Option<f64> {
    let l1 = color_luminance(first)?;
    let l2 = color_luminance(second)?;
    let (lighter, darker) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    Some((lighter + 0.05) / (darker + 0.05))
}

fn contrast_color(color: &str) -> String {
    if color_luminance(color).is_some_and(|lum| lum < 0.45) {
        "#FFFFFF".into()
    } else {
        "#000000".into()
    }
}

fn blend_colors(first: &str, second: &str, ratio: f64) -> Option<String> {
    let (r1, g1, b1) = parse_hex_rgb(first)?;
    let (r2, g2, b2) = parse_hex_rgb(second)?;
    let mix = |a: u8, b: u8| -> u8 {
        (f64::from(a) * ratio + f64::from(b) * (1.0 - ratio))
            .round()
            .clamp(0.0, 255.0) as u8
    };
    Some(format!(
        "#{:02X}{:02X}{:02X}",
        mix(r1, r2),
        mix(g1, g2),
        mix(b1, b2)
    ))
}

fn separate_from(color: &str, base: &str, toward: &str, ratio: f64) -> String {
    if contrast_ratio(color, base).is_some_and(|c| c < MIN_SURFACE_CONTRAST) {
        blend_colors(toward, base, ratio).unwrap_or_else(|| color.to_string())
    } else {
        color.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_dir(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = env::temp_dir().join(format!("gekko_ui_theme_{name}_{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn parses_matugen_define_colors_and_relative_imports() {
        let dir = unique_temp_dir("imports");
        let accent_file = dir.join("custom-accent.css");
        let main_file = dir.join("gtk.css");

        fs::write(
            &accent_file,
            r#"
            @define-color accent_bg_color #008e9e;
            @define-color accent_color oklab(from #008e9e min(l, 0.5) a b);
            @define-color window_bg_color rgb(20, 24, 32);
            "#,
        )
        .unwrap();

        fs::write(
            &main_file,
            r#"
            /* comentario de cabecera */
            @import url("custom-accent.css");
            @define-color card_bg_color alpha(@window_bg_color, 0.9);
            @define-color window_fg_color #e6edf3;
            "#,
        )
        .unwrap();

        let colors = read_color_group(&[main_file]);
        assert_eq!(
            colors.get("accent_bg_color").map(String::as_str),
            Some("#008E9E")
        );
        assert!(!colors.contains_key("accent_color"));
        assert_eq!(
            colors.get("window_bg_color").map(String::as_str),
            Some("#141820")
        );
        assert_eq!(
            colors.get("card_bg_color").map(String::as_str),
            Some("#141820")
        );

        let palette = Palette::from_dynamic_colors(&colors, &Palette::aurora(), "test");
        assert_eq!(palette.accent, "#008E9E");
        assert_eq!(palette.window_bg, "#141820");
        // card_bg coincidía con window_bg, así que debe separarse para mantener contraste
        assert_ne!(palette.card_bg, palette.window_bg);

        let css = build_css(&palette);
        assert!(css.contains("@define-color gekko_accent #008E9E;"));
        assert!(css.contains(".gekko-banner-error"));

        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn normalizes_short_hex_rgba_and_named_colors() {
        assert_eq!(normalize_color("#0af"), Some("#00AAFF".into()));
        assert_eq!(normalize_color("#11223380"), Some("#112233".into()));
        assert_eq!(
            normalize_color("rgba(100%, 0%, 50%, 0.5)"),
            Some("#FF0080".into())
        );
        assert_eq!(normalize_color("white"), Some("#FFFFFF".into()));
        assert_eq!(normalize_color("oklab(0.5 0.1 -0.1)"), None);
    }

    #[test]
    fn maps_theme_mode_to_and_from_config_str() {
        assert_eq!(ThemeMode::Matugen.as_config_str(), "matugen");
        assert_eq!(ThemeMode::Aurora.as_config_str(), "aurora");
        assert_eq!(ThemeMode::Light.as_config_str(), "light");

        assert_eq!(ThemeMode::from_config_str(None), ThemeMode::Matugen);
        assert_eq!(
            ThemeMode::from_config_str(Some("matugen")),
            ThemeMode::Matugen
        );
        assert_eq!(
            ThemeMode::from_config_str(Some("aurora")),
            ThemeMode::Aurora
        );
        assert_eq!(ThemeMode::from_config_str(Some("DARK")), ThemeMode::Aurora);
        assert_eq!(ThemeMode::from_config_str(Some("light")), ThemeMode::Light);
        assert_eq!(ThemeMode::from_config_str(Some("claro")), ThemeMode::Light);
        assert_eq!(
            ThemeMode::from_config_str(Some("desconocido")),
            ThemeMode::Matugen
        );
    }
}
