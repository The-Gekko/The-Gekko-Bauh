//! Analizadores tolerantes para la salida de `eopkg` (Solus).
//!
//! Port directo de `bauh/gems/eopkg/parsers.py` de la versión Python, con las mismas expresiones y
//! sus mismos casos de prueba (los de `tests/gems/eopkg/test_parsers.py`). Lo que se sabe del formato:
//!
//! - Los comandos van con `--no-color`, que solo quita el color ANSI y no los prompts (para eso
//!   está `-y`). Aun así se quitan las secuencias ANSI por si el binario las ignorase.
//! - Las lecturas se lanzan con la locale C para tener los textos en inglés, pero se reconocen
//!   también las variantes en español, por si el entorno está mal configurado.
//! - `sr`/`li`/`list-upgrades` dan `nombre - resumen` por línea. Con `--install-info` es una tabla
//!   con `|`, y también se admite una tabla con espacios: `nombre versión release resumen`.
//! - Las líneas informativas (`No packages to upgrade.`, `Failed to record path /lib32`, las marcas
//!   `[✓] …`) no son paquetes ni errores: se descartan.

use regex::Regex;
use std::collections::{BTreeMap, HashSet};
use std::sync::LazyLock;

macro_rules! re {
    ($name:ident, $pattern:expr) => {
        static $name: LazyLock<Regex> = LazyLock::new(|| Regex::new($pattern).expect($pattern));
    };
}

re!(RE_ANSI, r"\x1B(?:[@-Z\\-_]|\[[0-?]*[ -/]*[@-~])");
// Un nombre de paquete de Solus: letras, dígitos y los separadores + . _ -
re!(RE_PKG_NAME, r"^[A-Za-z0-9][A-Za-z0-9+._-]*$");
// Una versión siempre empieza por dígito («3.0.20», «1.0.155», «2:1.4-1»).
re!(RE_VERSION, r"^\d[\w.+~:-]*$");
// «Installing discord, version 1.0.155, release 176» / «Instalando discord, versión …»
re!(
    RE_INSTALLING,
    r"(?i)^(?:installing|instalando)\s+(?P<name>[A-Za-z0-9][A-Za-z0-9+._-]*)\s*,\s*(?:version|versi[oó]n)\s*:?\s*(?P<version>[^\s,]+)\s*,\s*(?:release|lanzamiento|revisi[oó]n)\s*:?\s*(?P<release>\S+)\s*$"
);
re!(
    RE_REMOVAL_HEADER,
    r"(?i)(will be removed|ser[aá]n? (?:removid|eliminad)|lista de paquetes)"
);
re!(
    RE_CONTINUE_PROMPT,
    r"(?i)(want to continue|desea continuar)"
);
re!(
    RE_NO_UPGRADES,
    r"(?i)(no packages? to upgrade|no hay paquetes (?:que|para) actualizar)"
);
// Línea compuesta de `eopkg info`: «Name : vlc, version: 3.0.20, release: 78». El release se acota
// con [^\s:]+: eopkg puede dejar la línea cortada justo detrás de «release:», y con \S+ ese resto
// casaba con release=':'.
re!(
    RE_INFO_NAME_LINE,
    r"(?i)^(?:name|nombre)\s*:\s*(?P<name>[^\s,]+)\s*,\s*(?:version|versi[oó]n)\s*:?\s*(?P<version>[^\s,]+)\s*,\s*(?:release|lanzamiento|revisi[oó]n)\s*:?\s*(?P<release>[^\s:]+)\s*$"
);
re!(RE_INFO_NAME_START, r"(?i)^(?:name|nombre)\s*:");
// Final de una línea compuesta cortada: eopkg parte por el último espacio, y ahí solo hay espacios
// detrás de una coma o de «version:»/«release:».
re!(RE_INFO_NAME_CUT, r"[,:]$");
re!(RE_INFO_FIELD, r"^(?P<key>[^:]{1,60}?)\s*:\s*(?P<value>.*)$");
re!(RE_INFO_BLOCK_HEADER, r"^(?P<title>[^:]{1,80}):\s*$");

static RE_NOISE: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    [
        r"(?i)^failed to record path\b",
        r"^\s*\[[^\]]{1,4}\]\s", // « [✓] Syncing filesystems   success»
        r"(?i)^(?:downloading|downloaded|descargando|descargado)\b",
        r"(?i)^(?:finished downloading|extracting the files|extrayendo)\b",
        r"(?i)^(?:disabling keyboard interrupts|total (?:size|installed size)|tama[ñn]o total)\b",
        r"(?i)^(?:there are extra packages|hay paquetes adicionales)\b",
        r"(?i)^(?:updating repository|actualizando repositorio)\b",
    ]
    .iter()
    .map(|p| Regex::new(p).expect(p))
    .collect()
});

/// Claves de `eopkg info` → nombre canónico.
fn key_alias(key: &str) -> Option<&'static str> {
    Some(match key {
        "name" | "nombre" => "name",
        "summary" | "resumen" => "summary",
        "description" | "descripcion" | "descripción" => "description",
        "license" | "licenses" | "licencia" | "licencias" => "licenses",
        "component" | "componente" => "component",
        "dependencies" | "dependencias" => "dependencies",
        "reverse dependencies" => "reverse_dependencies",
        "distribution" | "distribucion" | "distribución" => "distribution",
        "installed size" | "tamano instalado" | "tamaño instalado" => "installed_size",
        "package size" | "tamano del paquete" | "tamaño del paquete" => "package_size",
        "size" | "tamano" | "tamaño" => "size",
        "version" | "versión" => "version",
        "release" | "lanzamiento" => "release",
        "distro release" => "distro_release",
        "installed time" => "installed_time",
        "homepage" => "homepage",
        _ => return None,
    })
}

const KNOWN_FIELD_KEYS: [&str; 16] = [
    "name",
    "summary",
    "description",
    "licenses",
    "component",
    "dependencies",
    "reverse_dependencies",
    "distribution",
    "installed_size",
    "package_size",
    "size",
    "version",
    "release",
    "distro_release",
    "installed_time",
    "homepage",
];

pub fn strip_ansi(text: &str) -> String {
    RE_ANSI.replace_all(text, "").into_owned()
}

pub fn is_noise_line(line: &str) -> bool {
    line.is_empty() || RE_NOISE.iter().any(|re| re.is_match(line))
}

fn content_lines(output: &str) -> Vec<String> {
    strip_ansi(output)
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !is_noise_line(l))
        .map(str::to_string)
        .collect()
}

pub fn normalize_key(key: &str) -> String {
    let normalized = key
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    key_alias(&normalized)
        .map(str::to_string)
        .unwrap_or_else(|| normalized.replace(' ', "_"))
}

/// Versión para mostrar: `3.0.20-78`.
pub fn format_version(version: Option<&str>, release: Option<&str>) -> Option<String> {
    let version = version.filter(|v| !v.is_empty())?;
    Some(match release.filter(|r| !r.is_empty()) {
        Some(release) => format!("{version}-{release}"),
        None => version.to_string(),
    })
}

/// Una línea de un listado de paquetes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub version: Option<String>,
    pub release: Option<String>,
    pub summary: String,
}

fn split_table_line(line: &str) -> Option<Entry> {
    let fields: Vec<&str> = line.split('|').map(str::trim).collect();
    let name = fields[0];
    if !RE_PKG_NAME.is_match(name) {
        return None;
    }
    let rest = &fields[1..];
    let mut version = None;
    let mut release = None;
    for (idx, field) in rest.iter().enumerate() {
        if RE_VERSION.is_match(field) {
            version = Some(field.to_string());
            if let Some(next) = rest.get(idx + 1)
                && is_digits(next)
            {
                release = Some(next.to_string());
            }
            break;
        }
    }
    Some(Entry {
        name: name.to_string(),
        version,
        release,
        summary: String::new(),
    })
}

fn is_digits(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_digit())
}

fn split_columns_line(line: &str) -> Option<Entry> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    let first = parts.first()?;
    if !RE_PKG_NAME.is_match(first) {
        return None;
    }
    if parts.len() == 1 {
        return Some(Entry {
            name: first.to_string(),
            version: None,
            release: None,
            summary: String::new(),
        });
    }
    // Solo si el segundo campo parece una versión: descarta frases como «No packages to upgrade.».
    if !RE_VERSION.is_match(parts[1]) {
        return None;
    }
    let (release, summary_idx) = match parts.get(2) {
        Some(p) if is_digits(p) => (Some(p.to_string()), 3),
        _ => (None, 2),
    };
    Some(Entry {
        name: first.to_string(),
        version: Some(parts[1].to_string()),
        release,
        summary: parts.get(summary_idx..).unwrap_or_default().join(" "),
    })
}

/// Una línea de listado en cualquiera de los formatos conocidos, o `None` si no describe un paquete.
///
/// Las estrategias se prueban en cascada y ninguna aborta: un resumen con « - » o «|»
/// («ranger - Console file manager | vim-like») haría fracasar a la especializada.
pub fn parse_package_line(line: &str) -> Option<Entry> {
    if line.is_empty() || line.ends_with(':') {
        return None;
    }
    if line.contains('|')
        && let Some(entry) = split_table_line(line)
    {
        return Some(entry);
    }
    if let Some(entry) = split_columns_line(line) {
        return Some(entry);
    }
    if let Some((name, summary)) = line.split_once(" - ") {
        let name = name.trim();
        if RE_PKG_NAME.is_match(name) {
            return Some(Entry {
                name: name.to_string(),
                version: None,
                release: None,
                summary: summary.trim().to_string(),
            });
        }
    }
    None
}

/// Listado de paquetes (`sr`, `li`, `la`) sin duplicados.
pub fn parse_package_list(output: &str) -> Vec<Entry> {
    let mut seen = HashSet::new();
    content_lines(output)
        .iter()
        .filter_map(|line| parse_package_line(line))
        .filter(|entry| seen.insert(entry.name.clone()))
        .collect()
}

pub fn parse_search(output: &str) -> Vec<Entry> {
    parse_package_list(output)
}

/// Entradas de `eopkg list-upgrades`, ignorando «No packages to upgrade.» (que en la versión
/// original producía una actualización fantasma llamada «No»).
pub fn parse_upgradable_entries(output: &str) -> Vec<Entry> {
    let mut seen = HashSet::new();
    content_lines(output)
        .iter()
        .filter(|line| !RE_NO_UPGRADES.is_match(line))
        .filter_map(|line| parse_package_line(line))
        .filter(|entry| seen.insert(entry.name.clone()))
        .collect()
}

pub fn parse_upgradable(output: &str) -> Vec<String> {
    parse_upgradable_entries(output)
        .into_iter()
        .map(|e| e.name)
        .collect()
}

/// Rejunta la línea compuesta de `eopkg info` cuando eopkg la parte porque el nombre es largo.
/// Corta por el último espacio antes de la columna 58: tras la coma, tras `version:` o tras
/// `release:`. Solo se absorben continuaciones indentadas y hasta completar la línea.
fn merge_wrapped_name_lines(lines: &[&str]) -> Vec<String> {
    let mut merged = Vec::with_capacity(lines.len());
    let mut idx = 0;
    while idx < lines.len() {
        let mut line = lines[idx].to_string();
        let stripped = lines[idx].trim();
        if RE_INFO_NAME_START.is_match(stripped)
            && !RE_INFO_NAME_LINE.is_match(stripped)
            && RE_INFO_NAME_CUT.is_match(stripped)
        {
            let mut joined = stripped.to_string();
            while idx + 1 < lines.len()
                && lines[idx + 1]
                    .chars()
                    .next()
                    .is_some_and(char::is_whitespace)
            {
                joined = format!("{joined} {}", lines[idx + 1].trim());
                idx += 1;
                if RE_INFO_NAME_LINE.is_match(&joined) {
                    break;
                }
            }
            line = joined;
        }
        merged.push(line);
        idx += 1;
    }
    merged
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Installed,
    Repository,
}

fn classify_section(title: &str) -> Option<Section> {
    let lowered = title.trim().to_lowercase();
    if lowered.contains("repositor") {
        Some(Section::Repository)
    } else if lowered.contains("install") || lowered.contains("instalad") {
        Some(Section::Installed)
    } else {
        None
    }
}

/// Un bloque de `eopkg info` (un paquete en una sección).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InfoBlock {
    pub section: Option<Section>,
    pub name: Option<String>,
    pub version: Option<String>,
    pub release: Option<String>,
    pub fields: BTreeMap<String, String>,
}

impl InfoBlock {
    pub fn get(&self, key: &str) -> Option<&str> {
        self.fields
            .get(key)
            .map(String::as_str)
            .filter(|v| !v.is_empty())
    }

    pub fn display_version(&self) -> Option<String> {
        format_version(self.version.as_deref(), self.release.as_deref())
    }
}

pub fn parse_info_blocks(output: &str) -> Vec<InfoBlock> {
    let clean = strip_ansi(output);
    let raw_lines: Vec<&str> = clean.lines().collect();
    let mut blocks: Vec<InfoBlock> = Vec::new();
    let mut pending_section = None;
    let mut last_key: Option<String> = None;

    for raw in merge_wrapped_name_lines(&raw_lines) {
        let line = raw.trim();
        if line.is_empty() || is_noise_line(line) {
            continue;
        }
        if let Some(caps) = RE_INFO_NAME_LINE.captures(line) {
            blocks.push(InfoBlock {
                section: pending_section.take(),
                name: Some(caps["name"].to_string()),
                version: Some(caps["version"].to_string()),
                release: Some(caps["release"].to_string()),
                fields: BTreeMap::new(),
            });
            last_key = Some("name".into());
            continue;
        }
        if let Some(caps) = RE_INFO_BLOCK_HEADER.captures(line) {
            pending_section = classify_section(&caps["title"]);
            continue;
        }
        let indented = raw.chars().next().is_some_and(char::is_whitespace);
        if let Some(caps) = RE_INFO_FIELD.captures(line) {
            let key = normalize_key(&caps["key"]);
            let value = caps["value"].trim().to_string();
            if !indented || KNOWN_FIELD_KEYS.contains(&key.as_str()) {
                if key == "name" {
                    blocks.push(InfoBlock {
                        section: pending_section.take(),
                        name: Some(value).filter(|v| !v.is_empty()),
                        ..InfoBlock::default()
                    });
                    last_key = Some("name".into());
                    continue;
                }
                if let Some(current) = blocks.last_mut() {
                    current.fields.insert(key.clone(), value);
                    last_key = Some(key);
                }
                continue;
            }
        }
        if indented && let (Some(current), Some(key)) = (blocks.last_mut(), &last_key) {
            let previous = current.fields.get(key).cloned().unwrap_or_default();
            current
                .fields
                .insert(key.clone(), format!("{previous} {line}").trim().to_string());
        }
    }
    blocks
}

/// Los bloques de un paquete. Un bloque sin sección es el instalado si todavía no hay uno, y si no
/// el del repositorio.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InfoSections {
    pub installed: Option<InfoBlock>,
    pub repository: Option<InfoBlock>,
}

pub fn index_info_blocks(blocks: Vec<InfoBlock>) -> BTreeMap<String, InfoSections> {
    let mut index: BTreeMap<String, InfoSections> = BTreeMap::new();
    for block in blocks {
        let Some(name) = block.name.clone() else {
            continue;
        };
        let sections = index.entry(name).or_default();
        let section = block.section.unwrap_or(if sections.installed.is_none() {
            Section::Installed
        } else {
            Section::Repository
        });
        let slot = match section {
            Section::Installed => &mut sections.installed,
            Section::Repository => &mut sections.repository,
        };
        if slot.is_none() {
            *slot = Some(block);
        }
    }
    index
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installing {
    pub name: String,
    pub version: String,
    pub release: String,
}

/// «Installing X, version Y, release Z».
pub fn parse_installing_package(line: &str) -> Option<Installing> {
    let clean = strip_ansi(line);
    let caps = RE_INSTALLING.captures(clean.trim())?;
    Some(Installing {
        name: caps["name"].to_string(),
        version: caps["version"].to_string(),
        release: caps["release"].to_string(),
    })
}

/// Reconstruye, línea a línea, la lista de paquetes que eopkg anuncia antes de actuar
/// (cabecera, nombres y la pregunta de confirmación que `-y` responde sola).
pub struct TransactionTargetsCollector {
    header: &'static LazyLock<Regex>,
    in_list: bool,
    completed: bool,
    pub targets: Vec<String>,
}

impl TransactionTargetsCollector {
    /// Para la lista que anuncia `eopkg rmf` (el paquete y sus huérfanas).
    pub fn removal() -> Self {
        Self::with_header(&RE_REMOVAL_HEADER)
    }

    fn with_header(header: &'static LazyLock<Regex>) -> Self {
        Self {
            header,
            in_list: false,
            completed: false,
            targets: Vec::new(),
        }
    }

    /// Procesa una línea. Devuelve `true` justo cuando la lista se completa.
    pub fn feed(&mut self, line: &str) -> bool {
        if self.completed {
            return false;
        }
        let clean = strip_ansi(line);
        let text = clean.trim();
        if text.is_empty() {
            return false;
        }
        if !self.in_list {
            if self.header.is_match(text) {
                self.in_list = true;
            }
            return false;
        }
        if RE_CONTINUE_PROMPT.is_match(text) || is_noise_line(text) {
            self.completed = !self.targets.is_empty();
            return self.completed;
        }
        let tokens: Vec<&str> = text.split_whitespace().collect();
        if !tokens.is_empty() && tokens.iter().all(|t| RE_PKG_NAME.is_match(t)) {
            for token in tokens {
                if !self.targets.iter().any(|t| t == token) {
                    self.targets.push(token.to_string());
                }
            }
            return false;
        }
        // Continuación de la cabecera («en el orden indicado, para satisfacer …:»).
        if text.ends_with(':') || text.ends_with(',') {
            return false;
        }
        self.completed = !self.targets.is_empty();
        self.completed
    }
}

#[cfg(test)]
#[path = "parsers_tests.rs"]
mod tests;
