//! Cómo se actualiza una AppImage, según la especificación de AppImage («update information»):
//!
//! - `zsync|https://…/App.AppImage.zsync`
//! - `gh-releases-zsync|dueño|repo|latest|App-*-x86_64.AppImage.zsync`
//!
//! El `.zsync` publicado trae el SHA-1 del archivo nuevo: si no coincide con el del instalado, hay
//! actualización. Es exacto incluso con lanzamientos «continuous», donde el nombre nunca cambia.

use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateInfo {
    Zsync {
        url: String,
    },
    GithubReleases {
        owner: String,
        repo: String,
        /// `latest`, `latest-pre`, `latest-all` o el nombre de una etiqueta.
        tag: String,
        pattern: String,
    },
    /// No viene en el archivo: se dedujo de la URL de descarga que guardó la versión Python
    /// (`github.com/<dueño>/<repo>/releases/download/…`). `pattern` es el nombre del `.AppImage` con
    /// la versión cambiada por `*`, y se busca en el último release.
    GithubAsset {
        owner: String,
        repo: String,
        pattern: String,
    },
    /// La puso el usuario: una URL que siempre lleva a la última versión (p. ej.
    /// `…/installer/download/EpicGamesLauncher-x86_64.AppImage`). Se sabe que cambió porque cambia a
    /// dónde redirige (o su ETag o su tamaño).
    FixedUrl {
        url: String,
    },
}

/// Máximo de una URL fija: las de verdad caben de sobra.
const MAX_URL_LEN: usize = 2048;

/// Una URL fija aceptable: HTTPS, sin espacios ni controles, sin usuario ni contraseña.
pub fn valid_fixed_url(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    url.len() <= MAX_URL_LEN
        && !host.is_empty()
        && !host.contains('@')
        && !url.chars().any(|c| c.is_whitespace() || c.is_control())
}

/// Deshace los `%XX` de una ruta (lo que no es UTF-8 válido se queda como estaba).
fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = bytes
            .get(i + 1..i + 3)
            .and_then(|h| std::str::from_utf8(h).ok())
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        match (bytes[i], hex) {
            (b'%', Some(byte)) => {
                out.push(byte);
                i += 3;
            }
            (byte, _) => {
                out.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8(out).unwrap_or_else(|_| text.to_owned())
}

/// Lo que identifica lo publicado en una URL fija: la URL final sin query (las firmadas cambian en
/// cada consulta), el ETag y el tamaño.
pub fn fingerprint(resolved: &gekko_core::net::Resolved) -> String {
    format!(
        "{}|{}|{}",
        resolved.url.split(['?', '#']).next().unwrap_or_default(),
        resolved.etag.as_deref().unwrap_or_default(),
        resolved.size.map(|s| s.to_string()).unwrap_or_default()
    )
}

/// El último trozo de la ruta, decodificado.
pub fn file_name_from_url(url: &str) -> Option<String> {
    let path = url.split(['?', '#']).next()?;
    let name = percent_decode(path.rsplit('/').next()?);
    (!name.is_empty()).then_some(name)
}

/// La versión que lleva la ruta de una descarga: el primer trozo (de la ruta, o del nombre del
/// archivo partido por `-` y `_`) que empieza por dígito (o `v` + dígito) y lleva punto.
/// `…/Builds/EGLv2/0.130.0%2Bge0f031e/Linux/App.AppImage` → `0.130.0+ge0f031e`.
pub fn version_from_url(url: &str) -> Option<String> {
    let path = url.split(['?', '#']).next()?.strip_prefix("https://")?;
    let path = percent_decode(path.split_once('/')?.1);
    let segments: Vec<&str> = path.split('/').collect();
    let (file, dirs) = segments.split_last()?;
    let file_tokens = file
        .strip_suffix(".AppImage")
        .or_else(|| file.strip_suffix(".appimage"))
        .unwrap_or(file)
        .split(['-', '_']);
    dirs.iter()
        .copied()
        .chain(file_tokens)
        .map(|t| {
            t.strip_prefix(['v', 'V'])
                .filter(|r| r.starts_with(|c: char| c.is_ascii_digit()))
                .unwrap_or(t)
        })
        .find(|t| {
            t.starts_with(|c: char| c.is_ascii_digit())
                && t.contains('.')
                && t.len() <= 40
                && t.chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '+' | '~'))
        })
        .map(str::to_owned)
}

pub fn valid_github_token(s: &str) -> bool {
    // `.` y `..` pasan el filtro de caracteres, pero en una URL suben de nivel.
    !s.is_empty()
        && s != "."
        && s != ".."
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

pub fn parse(info: &str) -> Option<UpdateInfo> {
    let parts: Vec<&str> = info.trim().split('|').collect();
    match parts.as_slice() {
        ["zsync", url] if url.starts_with("https://") => Some(UpdateInfo::Zsync {
            url: (*url).to_owned(),
        }),
        ["gh-releases-zsync", owner, repo, tag, pattern]
            if valid_github_token(owner)
                && valid_github_token(repo)
                && !tag.is_empty()
                && pattern.ends_with(".zsync") =>
        {
            Some(UpdateInfo::GithubReleases {
                owner: (*owner).to_owned(),
                repo: (*repo).to_owned(),
                tag: (*tag).to_owned(),
                pattern: (*pattern).to_owned(),
            })
        }
        _ => None,
    }
}

/// Deduce de dónde actualizar a partir de la URL con la que se descargó y la versión instalada:
/// `https://github.com/o/r/releases/download/v1.18.0/App-1.18.0-x86_64.AppImage` + `1.18.0` →
/// `App-*-x86_64.AppImage` en `o/r`. Sin la versión en el nombre (p. ej. «continuous») no se
/// puede saber cuál es el archivo nuevo, y no se adivina.
pub fn from_download_url(url: &str, version: &str) -> Option<UpdateInfo> {
    let rest = url.strip_prefix("https://github.com/")?;
    let parts: Vec<&str> = rest.split('/').collect();
    let [owner, repo, "releases", "download", _tag, file] = parts.as_slice() else {
        return None;
    };
    let version = version.trim();
    if !valid_github_token(owner)
        || !valid_github_token(repo)
        || version.is_empty()
        || !file.to_ascii_lowercase().ends_with(".appimage")
    {
        return None;
    }
    let (before, after) = file.split_once(version)?;
    Some(UpdateInfo::GithubAsset {
        owner: (*owner).to_owned(),
        repo: (*repo).to_owned(),
        pattern: format!("{before}*{after}"),
    })
}

/// URL de la API de GitHub para la etiqueta pedida. `latest-pre`/`latest-all` piden la lista y
/// se queda el primero (GitHub la ordena del más nuevo al más viejo).
pub fn github_api_url(owner: &str, repo: &str, tag: &str) -> String {
    let base = format!("https://api.github.com/repos/{owner}/{repo}/releases");
    match tag {
        "latest" => format!("{base}/latest"),
        "latest-pre" | "latest-all" => format!("{base}?per_page=10"),
        tag => format!("{base}/tags/{tag}"),
    }
}

/// Comodín `*` (cualquier cosa, también nada), como en los patrones de `gh-releases-zsync`.
pub fn glob_match(pattern: &str, name: &str) -> bool {
    let mut parts = pattern.split('*');
    let first = parts.next().unwrap_or_default();
    let Some(mut rest) = name.strip_prefix(first) else {
        return false;
    };
    let parts: Vec<&str> = parts.collect();
    let Some((last, middle)) = parts.split_last() else {
        return rest.is_empty();
    };
    for part in middle {
        match rest.find(part) {
            Some(at) => rest = &rest[at + part.len()..],
            None => return false,
        }
    }
    rest.len() >= last.len() && rest.ends_with(last)
}

#[derive(Debug, Clone, Deserialize)]
pub struct Release {
    pub tag_name: String,
    #[serde(default)]
    pub prerelease: bool,
    #[serde(default)]
    pub assets: Vec<Asset>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Asset {
    pub name: String,
    pub browser_download_url: String,
}

/// El release que toca según la etiqueta: `latest-pre` es el primer prerelease; `latest-all`, el
/// primero de cualquier tipo. Para `latest` o una etiqueta concreta la API ya devuelve uno solo.
pub fn pick_release(tag: &str, releases: Vec<Release>) -> Option<Release> {
    let mut releases = releases.into_iter();
    match tag {
        "latest-pre" => releases.find(|r| r.prerelease),
        _ => releases.next(),
    }
}

/// El archivo del release que coincide con el patrón (un `.zsync` o el `.AppImage` mismo).
pub fn zsync_asset<'a>(release: &'a Release, pattern: &str) -> Option<&'a Asset> {
    release
        .assets
        .iter()
        .find(|asset| glob_match(pattern, &asset.name))
}

/// El `.zsync` publicado junto a un `.AppImage`, si lo hay: trae su SHA-1.
pub fn sibling_zsync<'a>(release: &'a Release, appimage: &str) -> Option<&'a Asset> {
    let wanted = format!("{appimage}.zsync");
    release.assets.iter().find(|asset| asset.name == wanted)
}

/// Lo que importa de la cabecera de un `.zsync` (texto `Clave: valor` hasta la primera línea vacía).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZsyncHeader {
    pub filename: Option<String>,
    /// URL del archivo, a menudo relativa al `.zsync`.
    pub url: Option<String>,
    pub sha1: String,
}

pub fn parse_zsync_header(bytes: &[u8]) -> Option<ZsyncHeader> {
    let mut filename = None;
    let mut url = None;
    let mut sha1 = None;
    for line in bytes.split(|&b| b == b'\n') {
        let line = std::str::from_utf8(line).ok()?.trim_end_matches('\r');
        if line.is_empty() {
            break;
        }
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim();
        match key {
            "Filename" => filename = Some(value.to_owned()),
            "URL" => url = Some(value.to_owned()),
            "SHA-1" if value.len() == 40 && value.bytes().all(|b| b.is_ascii_hexdigit()) => {
                sha1 = Some(value.to_ascii_lowercase());
            }
            _ => {}
        }
    }
    Some(ZsyncHeader {
        filename,
        url,
        sha1: sha1?,
    })
}

/// Resuelve la URL del archivo contra la del `.zsync`; sin `URL:` en la cabecera, es la del
/// `.zsync` sin la extensión. Solo HTTPS.
pub fn resolve_download_url(zsync_url: &str, header: &ZsyncHeader) -> Option<String> {
    let resolved = match header.url.as_deref() {
        Some(url) if url.starts_with("https://") => url.to_owned(),
        Some(url) if url.contains("://") => return None,
        Some(relative) => {
            let base = &zsync_url[..zsync_url.rfind('/')? + 1];
            format!("{base}{}", relative.trim_start_matches("./"))
        }
        None => zsync_url.strip_suffix(".zsync")?.to_owned(),
    };
    resolved.starts_with("https://").then_some(resolved)
}

/// Versión legible a partir de la etiqueta: `v1.2.3` → `1.2.3`.
pub fn version_from_tag(tag: &str) -> String {
    tag.strip_prefix('v')
        .filter(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
        .unwrap_or(tag)
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_from_download_urls() {
        let v = |u: &str| version_from_url(u);
        assert_eq!(
            v(
                "https://content-download-egs.distro.on.epicgames.com/Builds/EGLv2/0.130.0%2Bge0f031e/Linux/EpicGamesLauncher-x86_64.AppImage?launcherfilename=EpicGamesLauncher-x86_64.AppImage"
            ),
            Some("0.130.0+ge0f031e".into())
        );
        assert_eq!(
            v(
                "https://github.com/o/r/releases/download/v1.18.0/LocalSend-1.18.0-linux-x86-64.AppImage"
            ),
            Some("1.18.0".into())
        );
        assert_eq!(v("https://example.org/dl/App-x86_64.AppImage"), None);
        assert_eq!(
            v("https://example.org/2024/App.AppImage"),
            None,
            "sin punto no es versión"
        );
    }

    #[test]
    fn fingerprints_ignore_the_query() {
        let resolved = |url: &str| gekko_core::net::Resolved {
            url: url.into(),
            size: Some(10),
            etag: Some("e".into()),
        };
        assert_eq!(
            fingerprint(&resolved("https://cdn.example/1.2/App.AppImage?sig=abc")),
            fingerprint(&resolved("https://cdn.example/1.2/App.AppImage?sig=xyz"))
        );
        assert_ne!(
            fingerprint(&resolved("https://cdn.example/1.2/App.AppImage")),
            fingerprint(&resolved("https://cdn.example/1.3/App.AppImage"))
        );
        assert_eq!(
            file_name_from_url("https://cdn.example/a/My%20App.AppImage?x=1").as_deref(),
            Some("My App.AppImage")
        );
    }

    #[test]
    fn fixed_urls_are_plain_https() {
        assert!(valid_fixed_url(
            "https://launcher-public-service-prod06.ol.epicgames.com/launcher/api/installer/download/EpicGamesLauncher-x86_64.AppImage"
        ));
        assert!(
            valid_fixed_url("https://example.org/a?b=c@d"),
            "una @ en la query no es usuario"
        );
        assert!(!valid_fixed_url("http://example.org/a"));
        assert!(!valid_fixed_url("https://user:pw@example.org/a"));
        assert!(!valid_fixed_url("https://example.org/a b"));
        assert!(!valid_fixed_url("https:///a"));
        assert!(!valid_fixed_url(&format!(
            "https://example.org/{}",
            "a".repeat(2100)
        )));
    }

    #[test]
    fn parses_update_information() {
        assert_eq!(
            parse(
                "gh-releases-zsync|obsidianmd|obsidian-releases|latest|Obsidian-*.AppImage.zsync"
            ),
            Some(UpdateInfo::GithubReleases {
                owner: "obsidianmd".into(),
                repo: "obsidian-releases".into(),
                tag: "latest".into(),
                pattern: "Obsidian-*.AppImage.zsync".into(),
            })
        );
        assert_eq!(
            parse("zsync|https://example.org/App-x86_64.AppImage.zsync"),
            Some(UpdateInfo::Zsync {
                url: "https://example.org/App-x86_64.AppImage.zsync".into()
            })
        );
        for bad in [
            "",
            "zsync|http://inseguro/App.zsync",
            "gh-releases-zsync|a|b|latest",
            "gh-releases-zsync|../x|b|latest|A.zsync",
            "gh-releases-zsync|a|b|latest|A.AppImage",
            "pling-v1-zsync|123|A.zsync",
        ] {
            assert_eq!(parse(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn derives_github_source_from_download_url() {
        let url = "https://github.com/localsend/localsend/releases/download/v1.18.0/LocalSend-1.18.0-linux-x86-64.AppImage";
        assert_eq!(
            from_download_url(url, "1.18.0"),
            Some(UpdateInfo::GithubAsset {
                owner: "localsend".into(),
                repo: "localsend".into(),
                pattern: "LocalSend-*-linux-x86-64.AppImage".into(),
            })
        );
        let continuous = "https://github.com/o/r/releases/download/continuous/App-x86_64.AppImage";
        assert_eq!(from_download_url(continuous, "continuous"), None);
        assert_eq!(from_download_url(url, ""), None);
        assert_eq!(
            from_download_url("https://example.org/App-1.0.AppImage", "1.0"),
            None
        );
        assert_eq!(
            from_download_url(
                "https://github.com/o/r/releases/download/v1/App-1.tar.gz",
                "1"
            ),
            None
        );
    }

    #[test]
    fn github_urls_per_tag() {
        assert_eq!(
            github_api_url("o", "r", "latest"),
            "https://api.github.com/repos/o/r/releases/latest"
        );
        assert_eq!(
            github_api_url("o", "r", "continuous"),
            "https://api.github.com/repos/o/r/releases/tags/continuous"
        );
        assert!(github_api_url("o", "r", "latest-pre").ends_with("/releases?per_page=10"));
    }

    #[test]
    fn glob_like_appimage_patterns() {
        assert!(glob_match(
            "Obsidian-*.AppImage.zsync",
            "Obsidian-1.8.9.AppImage.zsync"
        ));
        assert!(glob_match(
            "appimagetool-*x86_64.AppImage.zsync",
            "appimagetool-x86_64.AppImage.zsync"
        ));
        assert!(glob_match(
            "*-x86_64.AppImage.zsync",
            "Kdenlive-25.04-x86_64.AppImage.zsync"
        ));
        assert!(glob_match("exacto.zsync", "exacto.zsync"));
        assert!(!glob_match(
            "Obsidian-*.AppImage.zsync",
            "Obsidian-1.8.9-arm64.AppImage"
        ));
        assert!(!glob_match(
            "*-x86_64.AppImage.zsync",
            "Kdenlive-aarch64.AppImage.zsync"
        ));
        assert!(
            !glob_match("a*a", "a"),
            "el prefijo y el sufijo no se pueden encimar"
        );
    }

    #[test]
    fn picks_release_and_asset() {
        let releases: Vec<Release> = serde_json::from_str(
            r#"[
              {"tag_name":"v2.0-rc1","prerelease":true,"assets":[]},
              {"tag_name":"v1.9","prerelease":false,"assets":[
                {"name":"App-1.9-aarch64.AppImage.zsync","browser_download_url":"https://g/a"},
                {"name":"App-1.9-x86_64.AppImage.zsync","browser_download_url":"https://g/x"}
              ]}
            ]"#,
        )
        .unwrap();
        assert_eq!(
            pick_release("latest-pre", releases.clone())
                .unwrap()
                .tag_name,
            "v2.0-rc1"
        );
        assert_eq!(
            pick_release("latest-all", releases.clone())
                .unwrap()
                .tag_name,
            "v2.0-rc1"
        );
        let stable = releases[1].clone();
        let asset = zsync_asset(&stable, "App-*-x86_64.AppImage.zsync").unwrap();
        assert_eq!(asset.browser_download_url, "https://g/x");
        assert_eq!(version_from_tag(&stable.tag_name), "1.9");
        assert_eq!(version_from_tag("continuous"), "continuous");
        assert_eq!(version_from_tag("very-new"), "very-new");
    }

    #[test]
    fn zsync_header_and_download_url() {
        let raw = b"zsync: 0.6.2\nFilename: App-1.9-x86_64.AppImage\nMTime: Sat, 01 Nov 2026\nBlocksize: 2048\nLength: 123\nHash-Lengths: 2,2,5\nURL: App-1.9-x86_64.AppImage\nSHA-1: 0123456789ABCDEF0123456789abcdef01234567\n\n\x00\x01binario";
        let header = parse_zsync_header(raw).unwrap();
        assert_eq!(header.filename.as_deref(), Some("App-1.9-x86_64.AppImage"));
        assert_eq!(header.sha1, "0123456789abcdef0123456789abcdef01234567");
        assert_eq!(
            resolve_download_url(
                "https://g.com/o/r/releases/download/v1.9/App.zsync",
                &header
            )
            .as_deref(),
            Some("https://g.com/o/r/releases/download/v1.9/App-1.9-x86_64.AppImage")
        );

        let absolute = ZsyncHeader {
            url: Some("http://inseguro/App".into()),
            ..header.clone()
        };
        assert_eq!(resolve_download_url("https://g/App.zsync", &absolute), None);
        let missing = ZsyncHeader {
            url: None,
            ..header
        };
        assert_eq!(
            resolve_download_url("https://g/App.AppImage.zsync", &missing).as_deref(),
            Some("https://g/App.AppImage")
        );
        assert_eq!(parse_zsync_header(b"zsync: 0.6.2\nSHA-1: corto\n\n"), None);
    }
}
