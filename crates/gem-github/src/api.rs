//! Lo que se le pregunta a la API pública de GitHub (sin token: 60 consultas por hora). Por eso
//! solo se consulta cuando el usuario lo pide de forma explícita (ver `lib.rs::search`).

use serde::Deserialize;

use crate::repo::valid_component;

const API: &str = "https://api.github.com";
/// GitHub no deja pedir más de 100 por página.
const MAX_PER_PAGE: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Repository {
    pub full_name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub stargazers_count: u64,
    #[serde(default)]
    pub homepage: Option<String>,
    #[serde(default)]
    pub license: Option<License>,
    #[serde(default)]
    pub archived: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct License {
    #[serde(default)]
    pub spdx_id: Option<String>,
}

#[derive(Deserialize)]
struct SearchPage {
    items: Vec<Repository>,
}

impl Repository {
    /// `(dueño, repo)` validados: lo que venga de la red no se usa como ruta sin revisar.
    pub fn owner_and_name(&self) -> Option<(&str, &str)> {
        let (owner, name) = self.full_name.split_once('/')?;
        (valid_component(owner) && valid_component(name)).then_some((owner, name))
    }

    pub fn license_id(&self) -> Option<&str> {
        self.license
            .as_ref()
            .and_then(|l| l.spdx_id.as_deref())
            .filter(|id| *id != "NOASSERTION")
    }
}

pub fn parse_repository(body: &[u8]) -> Result<Repository, String> {
    serde_json::from_slice(body)
        .map_err(|err| gekko_i18n::t!("error-unexpected-github-response", error = err.to_string()))
}

pub fn parse_search(body: &[u8]) -> Result<Vec<Repository>, String> {
    serde_json::from_slice::<SearchPage>(body)
        .map(|page| page.items)
        .map_err(|err| gekko_i18n::t!("error-unexpected-github-response", error = err.to_string()))
}

pub fn repository(owner: &str, repo: &str) -> Result<Repository, String> {
    parse_repository(&gekko_core::net::get(
        &format!("{API}/repos/{owner}/{repo}"),
        None,
    )?)
}

pub fn search(text: &str, limit: usize) -> Result<Vec<Repository>, String> {
    let url = format!(
        "{API}/search/repositories?q={}&per_page={}",
        gekko_core::net::encode_query(text),
        limit.clamp(1, MAX_PER_PAGE)
    );
    parse_search(&gekko_core::net::get(&url, None)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_repository_and_search() {
        let repo = parse_repository(
            br#"{"full_name":"The-Gekko/The-Gekko-Bauh","description":"Gestor","stargazers_count":12,
                "homepage":"","license":{"spdx_id":"GPL-3.0"},"archived":false,"otro":1}"#,
        )
        .unwrap();
        assert_eq!(repo.owner_and_name(), Some(("The-Gekko", "The-Gekko-Bauh")));
        assert_eq!(repo.license_id(), Some("GPL-3.0"));

        let found = parse_search(
            br#"{"total_count":2,"items":[
                {"full_name":"a/b","license":{"spdx_id":"NOASSERTION"}},
                {"full_name":"../x","description":null}
            ]}"#,
        )
        .unwrap();
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].license_id(), None);
        assert_eq!(found[1].owner_and_name(), None, "un nombre raro no pasa");
    }

    /// `cargo test -p gem-github -- --ignored --nocapture`
    #[test]
    #[ignore = "consulta GitHub"]
    fn real_api() {
        let repo = repository("localsend", "localsend").unwrap();
        println!("{repo:?}");
        assert_eq!(repo.owner_and_name(), Some(("localsend", "localsend")));
        let found = search("pfetch", 3).unwrap();
        println!("{found:?}");
        assert!(!found.is_empty());
    }
}
