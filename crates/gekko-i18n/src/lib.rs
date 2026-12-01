//! Traducciones de gekko-bauh con [Fluent](https://projectfluent.org).
//!
//! - Un idioma por proceso. Lo fija `init` al arrancar (con `locale` de `config.toml`); si nadie
//!   llama a `init`, se toma de `LC_ALL`, `LC_MESSAGES` o `LANG`.
//! - Cada idioma tiene dos archivos: `locales/<idioma>/core.ftl` (núcleo, gems y bandeja) y
//!   `ui.ftl` (la interfaz), para que dos personas los editen sin pisarse. Van dentro del binario.
//! - Si a un idioma le falta una clave, se usa la inglesa; si tampoco existe, se devuelve la clave
//!   (los tests del crate impiden que eso llegue a una versión publicada).
//!
//! ```
//! use gekko_i18n::t;
//! gekko_i18n::init(Some("es"));
//! assert_eq!(t!("task-install", name = "pfetch"), "Instalando pfetch");
//! ```

use std::sync::OnceLock;

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource};
use unic_langid::LanguageIdentifier;

pub use fluent_bundle::FluentValue;

/// Idiomas con traducción, los mismos 7 de la versión Python.
pub const LANGUAGES: [&str; 7] = ["ca", "de", "en", "es", "fr", "it", "pt"];
/// El que siempre está completo y sirve de respaldo.
pub const FALLBACK: &str = "en";

macro_rules! sources {
    ($($lang:literal),+) => {
        &[$((
            $lang,
            include_str!(concat!("../locales/", $lang, "/core.ftl")),
            include_str!(concat!("../locales/", $lang, "/ui.ftl")),
        )),+]
    };
}

/// `(idioma, core.ftl, ui.ftl)`.
const SOURCES: &[(&str, &str, &str)] = sources!("ca", "de", "en", "es", "fr", "it", "pt");

/// Traduce `id` con argumentos con nombre: `t!("task-install", name = id.name)`.
#[macro_export]
macro_rules! t {
    ($id:expr) => {
        $crate::tr($id)
    };
    ($id:expr, $($name:ident = $value:expr),+ $(,)?) => {
        $crate::tr_args($id, &[$((stringify!($name), $crate::FluentValue::from($value))),+])
    };
}

pub struct Localizer {
    language: &'static str,
    primary: FluentBundle<FluentResource>,
    fallback: Option<FluentBundle<FluentResource>>,
}

fn sources_of(language: &str) -> Option<&'static (&'static str, &'static str, &'static str)> {
    SOURCES.iter().find(|(lang, _, _)| *lang == language)
}

/// Bundle de un idioma. Un archivo con errores de sintaxis aporta los mensajes que sí se pudieron
/// leer: los tests del crate impiden que eso pase en una versión publicada.
fn bundle(language: &'static str) -> FluentBundle<FluentResource> {
    let id: LanguageIdentifier = language.parse().unwrap_or_default();
    let mut bundle = FluentBundle::new_concurrent(vec![id]);
    // Sin las marcas de aislamiento bidi: en una terminal se ven como basura.
    bundle.set_use_isolating(false);
    if let Some((_, core, ui)) = sources_of(language) {
        for text in [core, ui] {
            let resource = FluentResource::try_new((*text).to_owned()).unwrap_or_else(|(r, _)| r);
            let _ = bundle.add_resource(resource);
        }
    }
    bundle
}

impl Localizer {
    pub fn new(language: &str) -> Self {
        let language = LANGUAGES
            .iter()
            .copied()
            .find(|l| *l == language)
            .unwrap_or(FALLBACK);
        Self {
            language,
            primary: bundle(language),
            fallback: (language != FALLBACK).then(|| bundle(FALLBACK)),
        }
    }

    pub fn language(&self) -> &'static str {
        self.language
    }

    pub fn has(&self, id: &str) -> bool {
        self.primary.has_message(id)
    }

    pub fn format(&self, id: &str, args: Option<&FluentArgs<'_>>) -> String {
        let bundles = std::iter::once(&self.primary).chain(self.fallback.as_ref());
        for bundle in bundles {
            if let Some(pattern) = bundle.get_message(id).and_then(|m| m.value()) {
                let mut errors = Vec::new();
                return bundle
                    .format_pattern(pattern, args, &mut errors)
                    .into_owned();
            }
        }
        id.to_owned()
    }
}

/// Idioma a partir de lo pedido o, si no, de las variables de entorno. `es_MX.UTF-8` → `es`.
/// Sin nada reconocible (o `C`/`POSIX`), inglés.
pub fn resolve(requested: Option<&str>, env: impl Fn(&str) -> Option<String>) -> &'static str {
    let from_env = || {
        ["LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .filter_map(|var| env(var))
            .find(|value| !value.is_empty())
    };
    let raw = requested
        .map(str::to_owned)
        .filter(|r| !r.trim().is_empty())
        .or_else(from_env)
        .unwrap_or_default();
    let code = raw
        .split(['_', '-', '.', '@'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    LANGUAGES
        .iter()
        .copied()
        .find(|l| *l == code)
        .unwrap_or(FALLBACK)
}

static LOCALIZER: OnceLock<Localizer> = OnceLock::new();

fn localizer() -> &'static Localizer {
    LOCALIZER.get_or_init(|| Localizer::new(resolve(None, |var| std::env::var(var).ok())))
}

/// Fija el idioma del proceso (`locale` de la configuración; `None` = el del sistema) y devuelve
/// el que quedó. Solo cuenta la primera llamada: cambiar de idioma pide reiniciar la app.
pub fn init(locale: Option<&str>) -> &'static str {
    LOCALIZER
        .get_or_init(|| Localizer::new(resolve(locale, |var| std::env::var(var).ok())))
        .language()
}

/// Idioma activo.
pub fn language() -> &'static str {
    localizer().language()
}

pub fn tr(id: &str) -> String {
    localizer().format(id, None)
}

pub fn tr_args(id: &str, args: &[(&str, FluentValue<'_>)]) -> String {
    let mut fluent_args = FluentArgs::new();
    for (name, value) in args {
        fluent_args.set(*name, value.clone());
    }
    localizer().format(id, Some(&fluent_args))
}

#[cfg(test)]
mod tests;
