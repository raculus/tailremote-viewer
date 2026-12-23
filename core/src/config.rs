use crate::i18n;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use url::Url;

const MAX_RECENT_HOSTS: usize = 8;

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub recent_hosts: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

impl Settings {
    pub fn effective_language(&self) -> &'static i18n::Locale {
        match self.language.as_deref().and_then(i18n::normalize_code) {
            Some(code) => i18n::locale(code),
            None => i18n::locale(i18n::detect_system()),
        }
    }
}

pub fn settings_path() -> PathBuf {
    crate::log::log_dir().join("settings.json")
}

pub fn load_settings() -> Settings {
    let path = settings_path();
    let Ok(data) = fs::read_to_string(path) else {
        return Settings::default();
    };
    serde_json::from_str(&data).unwrap_or_default()
}

pub fn save_settings(settings: &Settings) {
    let path = settings_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(settings) {
        let _ = fs::write(path, json);
    }
}

/// Stores only the origin so a Direct Network `?token=` secret is never written to disk.
pub fn add_recent_host(settings: &mut Settings, url: &Url) {
    let Some(origin) = origin_string(url) else {
        return;
    };
    settings.recent_hosts.retain(|h| h != &origin);
    settings.recent_hosts.insert(0, origin);
    settings.recent_hosts.truncate(MAX_RECENT_HOSTS);
    save_settings(settings);
}

pub fn origin_string(url: &Url) -> Option<String> {
    let scheme = url.scheme().to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return None;
    }
    let host = url.host_str()?;
    let default_port = if scheme == "https" { 443 } else { 80 };
    match url.port() {
        Some(port) if port != default_port => Some(format!("{scheme}://{host}:{port}/")),
        _ => Some(format!("{scheme}://{host}/")),
    }
}

/// Accepts "device.tailnet.ts.net", "device.tailnet.ts.net:7443", or a full URL.
pub fn normalize_url(raw: &str) -> Option<Url> {
    let mut text = raw.trim().to_string();
    if text.is_empty() {
        return None;
    }
    if !text.contains("://") {
        text = format!("https://{text}");
    }
    let mut url = Url::parse(&text).ok()?;
    let scheme = url.scheme().to_ascii_lowercase();
    if scheme != "https" && scheme != "http" {
        return None;
    }
    if url.host_str().is_none_or(|h| h.is_empty()) {
        return None;
    }
    if url.port().is_none() && scheme == "https" {
        let _ = url.set_port(Some(7443));
    }
    if url.path().is_empty() {
        url.set_path("/");
    }
    Some(url)
}

pub fn is_same_origin(a: &Url, b: &Url) -> bool {
    let port_or_default = |u: &Url| {
        u.port()
            .unwrap_or_else(|| if u.scheme().eq_ignore_ascii_case("https") { 443 } else { 80 })
    };
    a.scheme().eq_ignore_ascii_case(b.scheme())
        && a.host_str()
            .zip(b.host_str())
            .is_some_and(|(ha, hb)| ha.eq_ignore_ascii_case(hb))
        && port_or_default(a) == port_or_default(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_bare_host_to_https_7443() {
        let u = normalize_url("device.tailnet.ts.net").unwrap();
        assert_eq!(u.as_str(), "https://device.tailnet.ts.net:7443/");
    }

    #[test]
    fn keeps_explicit_http_and_token_in_memory_only() {
        let u = normalize_url("http://100.64.0.1:8080/app?token=secret").unwrap();
        assert_eq!(u.as_str(), "http://100.64.0.1:8080/app?token=secret");
        assert_eq!(origin_string(&u).unwrap(), "http://100.64.0.1:8080/");
    }

    #[test]
    fn same_origin_matches_case_and_default_ports() {
        let a = Url::parse("https://Host.TS.net:443/foo").unwrap();
        let b = Url::parse("https://host.ts.net/bar").unwrap();
        assert!(is_same_origin(&a, &b));
        let c = Url::parse("https://host.ts.net:7443/bar").unwrap();
        assert!(!is_same_origin(&a, &c));
    }

    #[test]
    fn rejects_non_web_schemes() {
        assert!(normalize_url("file:///C:/Windows/System32").is_none());
        assert!(normalize_url("javascript:alert(1)").is_none());
    }
}
