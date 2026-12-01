//! Consultas HTTPS de las gems (API de GitHub, `.zsync`…), por `curl`.
//!
//! `curl` ya es dependencia del paquete y trae proxy, certificados del sistema y HTTP/2; un cliente
//! HTTP en Rust sumaría cientos de KB a cada binario para lo mismo. Solo HTTPS, también en las
//! redirecciones. Bloqueante: se llama dentro de `spawn_blocking`.

const USER_AGENT: &str = "gekko-bauh";
const TIMEOUT_SECS: &str = "30";

/// GET de `url`. `range` (`0-8191`) pide solo esos bytes. Con `Accept` de la API de GitHub: a
/// los demás servidores no les afecta.
pub fn get(url: &str, range: Option<&str>) -> Result<Vec<u8>, String> {
    let mut cmd = std::process::Command::new("curl");
    cmd.args([
        "--fail",
        "--location",
        "--silent",
        "--show-error",
        "--proto",
        "=https",
        "--proto-redir",
        "=https",
        "--max-time",
        TIMEOUT_SECS,
        "--user-agent",
        USER_AGENT,
        "--header",
        "Accept: application/vnd.github+json",
    ]);
    if let Some(range) = range {
        cmd.args(["--range", range]);
    }
    let output = cmd
        .arg("--")
        .arg(url)
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|err| format!("curl: {err}"))?;
    if output.status.success() {
        Ok(output.stdout)
    } else {
        Err(format!(
            "{url}: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

/// Codifica un texto para ponerlo en la query de una URL.
pub fn encode_query(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            b' ' => "+".to_owned(),
            other => format!("%{other:02X}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_queries() {
        assert_eq!(encode_query("rust gui"), "rust+gui");
        assert_eq!(encode_query("a&b=c/ñ"), "a%26b%3Dc%2F%C3%B1");
    }

    #[test]
    fn refuses_plain_http() {
        assert!(get("http://example.org/", None).is_err());
    }
}
