use rusqlite::params;
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::commands::agents::AgentDb;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ProxySettings {
    pub http_proxy: Option<String>,
    pub https_proxy: Option<String>,
    pub no_proxy: Option<String>,
    pub all_proxy: Option<String>,
    pub enabled: bool,
}

impl Default for ProxySettings {
    fn default() -> Self {
        Self {
            http_proxy: None,
            https_proxy: None,
            no_proxy: None,
            all_proxy: None,
            enabled: false,
        }
    }
}

/// Get proxy settings from the database
#[tauri::command]
pub async fn get_proxy_settings(db: State<'_, AgentDb>) -> Result<ProxySettings, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;

    let mut settings = ProxySettings::default();

    // Query each proxy setting
    let keys = vec![
        ("proxy_enabled", "enabled"),
        ("proxy_http", "http_proxy"),
        ("proxy_https", "https_proxy"),
        ("proxy_no", "no_proxy"),
        ("proxy_all", "all_proxy"),
    ];

    for (db_key, field) in keys {
        if let Ok(value) = conn.query_row(
            "SELECT value FROM app_settings WHERE key = ?1",
            params![db_key],
            |row| row.get::<_, String>(0),
        ) {
            match field {
                "enabled" => settings.enabled = value == "true",
                "http_proxy" => settings.http_proxy = Some(value).filter(|s| !s.is_empty()),
                "https_proxy" => settings.https_proxy = Some(value).filter(|s| !s.is_empty()),
                "no_proxy" => settings.no_proxy = Some(value).filter(|s| !s.is_empty()),
                "all_proxy" => settings.all_proxy = Some(value).filter(|s| !s.is_empty()),
                _ => {}
            }
        }
    }

    Ok(settings)
}

/// Save proxy settings to the database
#[tauri::command]
pub async fn save_proxy_settings(
    db: State<'_, AgentDb>,
    settings: ProxySettings,
) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;

    // Save each setting
    let values = vec![
        ("proxy_enabled", settings.enabled.to_string()),
        (
            "proxy_http",
            settings.http_proxy.clone().unwrap_or_default(),
        ),
        (
            "proxy_https",
            settings.https_proxy.clone().unwrap_or_default(),
        ),
        ("proxy_no", settings.no_proxy.clone().unwrap_or_default()),
        ("proxy_all", settings.all_proxy.clone().unwrap_or_default()),
    ];

    for (key, value) in values {
        conn.execute(
            "INSERT OR REPLACE INTO app_settings (key, value) VALUES (?1, ?2)",
            params![key, value],
        )
        .map_err(|e| format!("Failed to save {}: {}", key, e))?;
    }

    // Apply the proxy settings immediately to the current process
    apply_proxy_settings(&settings);

    Ok(())
}

/// Strip credentials from a proxy URL so the rest can be logged.
///
/// A proxy URL carries its credentials in the authority component —
/// `scheme://user:password@host:port` — and that is the ordinary form whenever the
/// proxy needs authentication, not an unusual one. The host is worth logging for
/// diagnosis; the userinfo is a credential written to a file on disk.
///
/// Only the authority is examined. An `@` after the path separator belongs to the
/// path and is left alone.
fn redact_proxy_url(url: &str) -> String {
    let Some((scheme, rest)) = url.split_once("://") else {
        // No scheme means no authority component, so there is no userinfo to strip.
        return url.to_string();
    };

    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (authority, tail) = rest.split_at(authority_end);

    // rfind: a password may itself contain '@', and the last one ends the userinfo.
    match authority.rfind('@') {
        Some(at) => format!("{}://***@{}{}", scheme, &authority[at + 1..], tail),
        None => url.to_string(),
    }
}

/// Apply proxy settings as environment variables
pub fn apply_proxy_settings(settings: &ProxySettings) {
    log::info!("Applying proxy settings: enabled={}", settings.enabled);

    if !settings.enabled {
        // Clear proxy environment variables if disabled
        log::info!("Clearing proxy environment variables");
        std::env::remove_var("HTTP_PROXY");
        std::env::remove_var("HTTPS_PROXY");
        std::env::remove_var("NO_PROXY");
        std::env::remove_var("ALL_PROXY");
        // Also clear lowercase versions
        std::env::remove_var("http_proxy");
        std::env::remove_var("https_proxy");
        std::env::remove_var("no_proxy");
        std::env::remove_var("all_proxy");
        return;
    }

    // Ensure NO_PROXY includes localhost by default
    let mut no_proxy_list = vec!["localhost", "127.0.0.1", "::1", "0.0.0.0"];
    if let Some(user_no_proxy) = &settings.no_proxy {
        if !user_no_proxy.is_empty() {
            no_proxy_list.push(user_no_proxy.as_str());
        }
    }
    let no_proxy_value = no_proxy_list.join(",");

    // Set proxy environment variables (uppercase is standard)
    if let Some(http_proxy) = &settings.http_proxy {
        if !http_proxy.is_empty() {
            log::info!("Setting HTTP_PROXY={}", redact_proxy_url(http_proxy));
            std::env::set_var("HTTP_PROXY", http_proxy);
        }
    }

    if let Some(https_proxy) = &settings.https_proxy {
        if !https_proxy.is_empty() {
            log::info!("Setting HTTPS_PROXY={}", redact_proxy_url(https_proxy));
            std::env::set_var("HTTPS_PROXY", https_proxy);
        }
    }

    // Always set NO_PROXY to include localhost
    log::info!("Setting NO_PROXY={}", no_proxy_value);
    std::env::set_var("NO_PROXY", &no_proxy_value);

    if let Some(all_proxy) = &settings.all_proxy {
        if !all_proxy.is_empty() {
            log::info!("Setting ALL_PROXY={}", redact_proxy_url(all_proxy));
            std::env::set_var("ALL_PROXY", all_proxy);
        }
    }

    // Log current proxy environment variables for debugging
    log::info!("Current proxy environment variables:");
    for (key, value) in std::env::vars() {
        if key.contains("PROXY") || key.contains("proxy") {
            log::info!("  {}={}", key, redact_proxy_url(&value));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_user_and_password() {
        assert_eq!(
            redact_proxy_url("http://alice:s3cret@proxy.example.com:8080"),
            "http://***@proxy.example.com:8080"
        );
    }

    #[test]
    fn strips_user_without_password() {
        assert_eq!(
            redact_proxy_url("https://alice@proxy.example.com"),
            "https://***@proxy.example.com"
        );
    }

    #[test]
    fn leaves_credential_free_urls_alone() {
        assert_eq!(
            redact_proxy_url("http://proxy.example.com:8080"),
            "http://proxy.example.com:8080"
        );
    }

    /// A password may contain '@'; the last one in the authority ends the userinfo,
    /// so splitting on the first would leak the tail of the password.
    #[test]
    fn handles_at_inside_the_password() {
        assert_eq!(
            redact_proxy_url("http://alice:p@ss@proxy.example.com:8080"),
            "http://***@proxy.example.com:8080"
        );
    }

    /// An '@' after the authority belongs to the path and is not a credential.
    #[test]
    fn ignores_at_in_the_path() {
        assert_eq!(
            redact_proxy_url("http://proxy.example.com/path@here"),
            "http://proxy.example.com/path@here"
        );
    }

    #[test]
    fn preserves_the_tail_after_the_authority() {
        assert_eq!(
            redact_proxy_url("http://alice:s3cret@proxy:8080/pac?x=1"),
            "http://***@proxy:8080/pac?x=1"
        );
    }

    #[test]
    fn passes_through_values_without_a_scheme() {
        assert_eq!(
            redact_proxy_url("proxy.example.com:8080"),
            "proxy.example.com:8080"
        );
        assert_eq!(
            redact_proxy_url("localhost,127.0.0.1"),
            "localhost,127.0.0.1"
        );
        assert_eq!(redact_proxy_url(""), "");
    }

    /// The redacted form must never contain the secret, whatever the shape.
    #[test]
    fn never_emits_the_password() {
        for url in [
            "http://alice:s3cret@proxy:8080",
            "https://alice:s3cret@proxy",
            "socks5://alice:s3cret@proxy:1080/x",
            "http://alice:p@ss:more@proxy:8080",
        ] {
            assert!(
                !redact_proxy_url(url).contains("s3cret")
                    && !redact_proxy_url(url).contains("p@ss"),
                "leaked credentials for {url}"
            );
        }
    }
}
