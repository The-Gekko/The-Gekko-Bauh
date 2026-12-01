//! Configuración de gekko-bauh: `~/.config/gekko-bauh/config.toml`.
//!
//! La primera vez, si no existe el TOML pero sí el `config.yml` de la versión Python, se toma de ahí
//! lo que esta versión usa y se guarda el TOML. El YAML no se toca: la versión Python puede seguir
//! instalada y usándolo.
//!
//! Solo están las opciones que algo lee de verdad. Lo demás del YAML (estilo de Qt, respaldos,
//! contraseña guardada…) no tiene equivalente aquí y no se arrastra.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::GemId;

pub const DEFAULT_CHECK_INTERVAL_MIN: u64 = 5;
const FILE: &str = "config.toml";
const LEGACY_FILE: &str = "config.yml";
const HEADER: &str =
    "# Configuración de gekko-bauh. Las claves que falten toman su valor por omisión.\n\n";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Idioma de la interfaz (`es`, `en`…). Sin valor, el del sistema.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    /// Fuentes activas (`arch`, `flatpak`, `eopkg`, `appimage`, `github`). Sin valor, todas las que
    /// funcionen en el sistema.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gems: Option<Vec<String>>,
    pub updates: Updates,
    pub ui: Ui,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Updates {
    /// Minutos entre revisiones de la bandeja.
    pub check_interval: u64,
    /// Avisos del escritorio cuando hay actualizaciones nuevas.
    pub notifications: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ui {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theme: Option<String>,
}

impl Default for Updates {
    fn default() -> Self {
        Self {
            check_interval: DEFAULT_CHECK_INTERVAL_MIN,
            notifications: true,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("{}", gekko_i18n::t!("config-no-home"))]
    NoHome,
    #[error("{path}: {source}")]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("{path}: {message}")]
    Parse { path: PathBuf, message: String },
}

/// `$XDG_CONFIG_HOME/gekko-bauh` o `~/.config/gekko-bauh`.
pub fn config_dir() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(base.join("gekko-bauh"))
}

impl Config {
    /// ¿Esta fuente está activa según la configuración? (que funcione en el sistema es aparte).
    pub fn gem_enabled(&self, gem: GemId) -> bool {
        self.gems
            .as_ref()
            .is_none_or(|gems| gems.iter().any(|g| g == gem.as_str()))
    }

    /// Lee la configuración del usuario, migrando la de Python si hace falta.
    pub fn load() -> Result<Self, ConfigError> {
        Self::load_from(&config_dir().ok_or(ConfigError::NoHome)?)
    }

    /// Como `load`, pero un archivo roto no detiene a nadie: se avisa por stderr y se usan los
    /// valores por omisión.
    pub fn load_or_default() -> Self {
        Self::load().unwrap_or_else(|err| {
            eprintln!(
                "gekko-bauh: {}",
                gekko_i18n::t!("config-ignored", error = err.to_string())
            );
            Self::default()
        })
    }

    pub fn load_from(dir: &Path) -> Result<Self, ConfigError> {
        let path = dir.join(FILE);
        match std::fs::read_to_string(&path) {
            Ok(text) => toml::from_str(&text).map_err(|err| ConfigError::Parse {
                path,
                message: err.message().to_owned(),
            }),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                let Some(config) = read_legacy(&dir.join(LEGACY_FILE))? else {
                    return Ok(Self::default());
                };
                // Si no se puede guardar, igual se usa lo migrado; se reintenta la próxima vez.
                if let Err(err) = config.save_to(dir) {
                    eprintln!(
                        "gekko-bauh: {}",
                        gekko_i18n::t!("config-migration-not-saved", error = err.to_string())
                    );
                }
                Ok(config)
            }
            Err(source) => Err(ConfigError::Io { path, source }),
        }
    }

    pub fn save(&self) -> Result<(), ConfigError> {
        self.save_to(&config_dir().ok_or(ConfigError::NoHome)?)
    }

    /// Escritura atómica: un archivo a medias nunca reemplaza al bueno.
    pub fn save_to(&self, dir: &Path) -> Result<(), ConfigError> {
        let path = dir.join(FILE);
        let io = |source| ConfigError::Io {
            path: path.clone(),
            source,
        };
        let body = toml::to_string(self).map_err(|err| ConfigError::Parse {
            path: path.clone(),
            message: err.to_string(),
        })?;
        std::fs::create_dir_all(dir).map_err(io)?;
        let tmp = dir.join(format!(".{FILE}.tmp"));
        std::fs::write(&tmp, format!("{HEADER}{body}")).map_err(io)?;
        std::fs::rename(&tmp, &path).map_err(io)
    }
}

/// Lo que se aprovecha del `config.yml` de la versión Python. `None` si no existe.
fn read_legacy(path: &Path) -> Result<Option<Config>, ConfigError> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(source) => {
            return Err(ConfigError::Io {
                path: path.into(),
                source,
            });
        }
    };
    let docs = yaml_rust2::YamlLoader::load_from_str(&text).map_err(|err| ConfigError::Parse {
        path: path.into(),
        message: err.to_string(),
    })?;
    let Some(doc) = docs.first() else {
        return Ok(Some(Config::default()));
    };

    let mut config = Config {
        locale: doc["locale"]
            .as_str()
            .filter(|l| !l.is_empty())
            .map(str::to_owned),
        // Solo las gems que existen aquí: la de web, por ejemplo, ya se retiró.
        gems: doc["gems"].as_vec().map(|gems| {
            gems.iter()
                .filter_map(|g| g.as_str())
                .filter(|g| GemId::ALL.iter().any(|known| known.as_str() == *g))
                .map(str::to_owned)
                .collect()
        }),
        ui: Ui {
            theme: doc["ui"]["theme"].as_str().map(str::to_owned),
        },
        ..Config::default()
    };
    if let Some(minutes) = doc["updates"]["check_interval"].as_i64()
        && let Ok(minutes) = u64::try_from(minutes)
        && minutes > 0
    {
        config.updates.check_interval = minutes;
    }
    if let Some(notify) = doc["system"]["notifications"].as_bool() {
        config.updates.notifications = notify;
    }
    Ok(Some(config))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("gekko-config-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// El `config.yml` de la versión Python, recortado, con una gem que ya no existe (`web`).
    const LEGACY: &str = "\
backup:
  enabled: true
gems:
- appimage
- arch
- flatpak
- web
locale: null
store_root_password: true
system:
  notifications: false
ui:
  qt_style: fusion
  theme: aurora
updates:
  ask_for_reboot: true
  check_interval: 15
";

    #[test]
    fn nothing_on_disk_gives_defaults() {
        let dir = temp_dir("empty");
        let config = Config::load_from(&dir).unwrap();
        assert_eq!(config, Config::default());
        assert!(config.gem_enabled(GemId::Eopkg));
        assert!(
            !dir.join(FILE).exists(),
            "sin nada que migrar no se escribe"
        );
    }

    #[test]
    fn migrates_python_yaml_once() {
        let dir = temp_dir("migrate");
        std::fs::write(dir.join(LEGACY_FILE), LEGACY).unwrap();

        let config = Config::load_from(&dir).unwrap();
        assert_eq!(config.locale, None);
        assert_eq!(
            config.gems.as_deref(),
            Some(&["appimage".to_owned(), "arch".into(), "flatpak".into()][..])
        );
        assert!(config.gem_enabled(GemId::Flatpak));
        assert!(!config.gem_enabled(GemId::Eopkg));
        assert_eq!(config.updates.check_interval, 15);
        assert!(!config.updates.notifications);
        assert_eq!(config.ui.theme.as_deref(), Some("aurora"));

        // Quedó el TOML y el YAML sigue intacto.
        assert!(dir.join(FILE).exists());
        assert_eq!(
            std::fs::read_to_string(dir.join(LEGACY_FILE)).unwrap(),
            LEGACY
        );

        // A partir de aquí manda el TOML: cambiar el YAML ya no hace nada.
        std::fs::write(dir.join(LEGACY_FILE), "updates:\n  check_interval: 99\n").unwrap();
        assert_eq!(Config::load_from(&dir).unwrap(), config);
    }

    #[test]
    fn toml_round_trip_and_partial_files() {
        let dir = temp_dir("toml");
        let config = Config {
            locale: Some("es".into()),
            gems: Some(vec!["arch".into()]),
            updates: Updates {
                check_interval: 30,
                notifications: false,
            },
            ui: Ui {
                theme: Some("matugen".into()),
            },
        };
        config.save_to(&dir).unwrap();
        assert_eq!(Config::load_from(&dir).unwrap(), config);

        // Faltan claves: valores por omisión. Claves desconocidas: se ignoran.
        std::fs::write(
            dir.join(FILE),
            "[updates]\ncheck_interval = 10\nfuturo = 1\n",
        )
        .unwrap();
        let partial = Config::load_from(&dir).unwrap();
        assert_eq!(partial.updates.check_interval, 10);
        assert!(partial.updates.notifications);
        assert_eq!(partial.gems, None);
    }

    #[test]
    fn broken_toml_is_an_error_with_its_path() {
        let dir = temp_dir("broken");
        std::fs::write(dir.join(FILE), "[updates\n").unwrap();
        let err = Config::load_from(&dir).unwrap_err();
        assert!(matches!(err, ConfigError::Parse { .. }));
        assert!(err.to_string().contains("config.toml"), "{err}");
    }
}
