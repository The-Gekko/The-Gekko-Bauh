//! Catálogo de AppImageHub (`https://appimage.github.io/feed.json`): el catálogo oficial de
//! AppImage, mantenido al día (el de la versión Python, `vinifmor/bauh-files`, dejó de
//! actualizarse en septiembre de 2026).
//!
//! Solo cuentan las apps con repo de GitHub: de su último release se baja la AppImage. El feed
//! (~3 MB) se guarda un día en `~/.cache/gekko-bauh/appimage/feed.json`; sin red, se usa el guardado.

use std::path::Path;
use std::time::{Duration, SystemTime};

use serde::Deserialize;

use crate::update::{Asset, valid_github_token};

pub const FEED_URL: &str = "https://appimage.github.io/feed.json";
/// Donde viven los iconos y capturas que nombra el feed.
pub const DATABASE_URL: &str = "https://appimage.github.io/database/";
pub const FEED_TTL: Duration = Duration::from_secs(24 * 60 * 60);

/// Cada app se lee por separado: una entrada rara del feed se salta sin tumbar el catálogo.
#[derive(Debug, Clone, Deserialize)]
struct Feed {
    items: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Link {
    #[serde(rename = "type")]
    pub kind: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Item {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    /// El feed trae `[null]` en cientos de apps.
    #[serde(default)]
    pub categories: Option<Vec<Option<String>>>,
    #[serde(default)]
    pub license: Option<String>,
    #[serde(default)]
    pub links: Option<Vec<Link>>,
    #[serde(default)]
    pub screenshots: Option<Vec<String>>,
}

impl Item {
    /// `(dueño, repo)` del enlace de GitHub, validados.
    pub fn github(&self) -> Option<(&str, &str)> {
        let link = self.links.as_ref()?.iter().find(|l| l.kind == "GitHub")?;
        let (owner, repo) = link.url.trim_matches('/').split_once('/')?;
        (valid_github_token(owner) && valid_github_token(repo) && !repo.contains('/'))
            .then_some((owner, repo))
    }

    pub fn category_names(&self) -> Vec<&str> {
        self.categories
            .iter()
            .flatten()
            .flatten()
            .map(String::as_str)
            .collect()
    }

    /// Capturas como URL completas (las rutas raras se descartan).
    pub fn screenshot_urls(&self) -> Vec<String> {
        self.screenshots
            .iter()
            .flatten()
            .filter(|p| !p.contains("..") && !p.starts_with('/') && !p.contains("://"))
            .map(|p| format!("{DATABASE_URL}{p}"))
            .collect()
    }
}

/// Lee el feed y se queda con lo instalable (con repo de GitHub).
pub fn parse(bytes: &[u8]) -> Result<Vec<Item>, String> {
    let feed: Feed = serde_json::from_slice(bytes).map_err(|err| err.to_string())?;
    Ok(feed
        .items
        .into_iter()
        .filter_map(|value| serde_json::from_value::<Item>(value).ok())
        .filter(|item| item.github().is_some() && !item.name.trim().is_empty())
        .collect())
}

fn is_fresh(path: &Path, max_age: Duration) -> bool {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|at| SystemTime::now().duration_since(at).ok())
        .is_some_and(|age| age < max_age)
}

/// El catálogo desde la caché si es reciente; si no, se baja. Sin red, vale el guardado aunque
/// sea viejo.
pub fn load(cache: &Path, max_age: Duration) -> Result<Vec<Item>, String> {
    if is_fresh(cache, max_age)
        && let Ok(bytes) = std::fs::read(cache)
        && let Ok(items) = parse(&bytes)
    {
        return Ok(items);
    }
    match gekko_core::net::get(FEED_URL, None) {
        Ok(bytes) => {
            let items = parse(&bytes)?;
            if let Some(dir) = cache.parent() {
                let tmp = cache.with_extension("json.tmp");
                if std::fs::create_dir_all(dir).is_ok() && std::fs::write(&tmp, &bytes).is_ok() {
                    let _ = std::fs::rename(tmp, cache);
                }
            }
            Ok(items)
        }
        Err(err) => std::fs::read(cache)
            .ok()
            .and_then(|bytes| parse(&bytes).ok())
            .ok_or(err),
    }
}

/// Coincidencias con `text`, de mejor a peor: nombre exacto, nombre que lo contiene, descripción.
pub fn search<'a>(items: &'a [Item], text: &str, limit: usize) -> Vec<&'a Item> {
    let text = text.trim().to_lowercase();
    if text.is_empty() {
        return Vec::new();
    }
    let mut ranked: Vec<(u8, &Item)> = items
        .iter()
        .filter_map(|item| {
            let name = item.name.to_lowercase();
            let rank = if name == text {
                0
            } else if name.contains(&text) {
                1
            } else if item
                .description
                .as_deref()
                .is_some_and(|d| d.to_lowercase().contains(&text))
            {
                2
            } else {
                return None;
            };
            Some((rank, item))
        })
        .collect();
    ranked.sort_by(|(ra, a), (rb, b)| ra.cmp(rb).then_with(|| a.name.cmp(&b.name)));
    ranked
        .into_iter()
        .take(limit)
        .map(|(_, item)| item)
        .collect()
}

const OTHER_ARCHES: [&str; 7] = [
    "arm64", "aarch64", "armhf", "armv7", "arm32", "i386", "i686",
];
const X86_64_MARKS: [&str; 4] = ["x86_64", "x86-64", "amd64", "x64"];
const AARCH64_MARKS: [&str; 2] = ["aarch64", "arm64"];

/// La AppImage del release para `arch` (`x86_64` o `aarch64`). En x86_64, un archivo sin
/// arquitectura en el nombre se da por x86_64 (es lo habitual); en aarch64 se exige la marca.
pub fn pick_asset<'a>(assets: &'a [Asset], arch: &str) -> Option<&'a Asset> {
    let appimages: Vec<&Asset> = assets
        .iter()
        .filter(|a| a.name.to_ascii_lowercase().ends_with(".appimage"))
        .collect();
    let marked = |a: &Asset, marks: &[&str]| {
        let name = a.name.to_ascii_lowercase();
        marks.iter().any(|m| name.contains(m))
    };
    match arch {
        "x86_64" => appimages
            .iter()
            .find(|a| marked(a, &X86_64_MARKS))
            .or_else(|| appimages.iter().find(|a| !marked(a, &OTHER_ARCHES)))
            .copied(),
        "aarch64" => appimages
            .iter()
            .find(|a| marked(a, &AARCH64_MARKS))
            .copied(),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FEED: &str = r#"{"items":[
      {"name":"Obsidian","description":"Notas en markdown","categories":["Office"],"license":null,
       "links":[{"type":"GitHub","url":"obsidianmd/obsidian-releases"},{"type":"Download","url":"https://x"}],
       "screenshots":["Obsidian/screenshot.png","../evil.png"]},
      {"name":"Kdenlive","description":"Video editor","links":null},
      {"name":"Nula","categories":[null],"links":[{"type":"GitHub","url":"n/nula"}]},
      {"name":null,"links":[{"type":"GitHub","url":"x/y"}]},
      {"name":"Notas","description":"Otra app para obsidian y más","links":[{"type":"GitHub","url":"a/notas"}]},
      {"name":"Rara","links":[{"type":"GitHub","url":"../x"}]}
    ]}"#;

    #[test]
    fn keeps_only_installable_apps() {
        let items = parse(FEED.as_bytes()).unwrap();
        let names: Vec<&str> = items.iter().map(|i| i.name.as_str()).collect();
        assert_eq!(
            names,
            ["Obsidian", "Nula", "Notas"],
            "una entrada rota se salta"
        );
        assert!(items[1].category_names().is_empty());
        assert_eq!(items[0].github(), Some(("obsidianmd", "obsidian-releases")));
        assert_eq!(
            items[0].screenshot_urls(),
            ["https://appimage.github.io/database/Obsidian/screenshot.png"]
        );
    }

    #[test]
    fn ranks_name_before_description() {
        let items = parse(FEED.as_bytes()).unwrap();
        let found: Vec<&str> = search(&items, "obsidian", 10)
            .iter()
            .map(|i| i.name.as_str())
            .collect();
        assert_eq!(found, ["Obsidian", "Notas"]);
        assert_eq!(search(&items, "obsidian", 1).len(), 1);
        assert!(search(&items, "  ", 10).is_empty());
    }

    #[test]
    fn picks_the_right_architecture() {
        let asset = |name: &str| Asset {
            name: name.into(),
            browser_download_url: format!("https://g/{name}"),
        };
        let obsidian = [
            asset("Obsidian-1.15.1-arm64.AppImage"),
            asset("Obsidian-1.15.1.AppImage"),
            asset("obsidian_1.15.1_amd64.deb"),
        ];
        assert_eq!(
            pick_asset(&obsidian, "x86_64").map(|a| a.name.as_str()),
            Some("Obsidian-1.15.1.AppImage")
        );
        assert_eq!(
            pick_asset(&obsidian, "aarch64").map(|a| a.name.as_str()),
            Some("Obsidian-1.15.1-arm64.AppImage")
        );
        let marked = [
            asset("App-aarch64.AppImage"),
            asset("App-x86_64.AppImage"),
            asset("App-x86_64.AppImage.zsync"),
        ];
        assert_eq!(
            pick_asset(&marked, "x86_64").map(|a| a.name.as_str()),
            Some("App-x86_64.AppImage")
        );
        // Lo que hace la actualización deducida de la URL: filtra por patrón y luego por arquitectura.
        let matching: Vec<Asset> = obsidian
            .iter()
            .filter(|a| crate::update::glob_match("Obsidian-*.AppImage", &a.name))
            .cloned()
            .collect();
        assert_eq!(matching.len(), 2, "el patrón atrapa también la de arm64");
        assert_eq!(
            pick_asset(&matching, "x86_64").map(|a| a.name.as_str()),
            Some("Obsidian-1.15.1.AppImage")
        );
        assert_eq!(pick_asset(&[asset("App-armhf.AppImage")], "x86_64"), None);
        assert_eq!(pick_asset(&[asset("App.AppImage")], "aarch64"), None);
    }

    /// `cargo test -p gem-appimage -- --ignored --nocapture`
    #[test]
    #[ignore = "baja el feed de AppImageHub"]
    fn real_feed() {
        let cache = std::env::temp_dir().join(format!("gekko-feed-{}.json", std::process::id()));
        let items = load(&cache, FEED_TTL).unwrap();
        println!("{} apps instalables", items.len());
        for item in search(&items, "localsend", 3) {
            println!("  {} → {:?}", item.name, item.github());
        }
        assert!(items.len() > 1000);
        let _ = std::fs::remove_file(cache);
    }
}
