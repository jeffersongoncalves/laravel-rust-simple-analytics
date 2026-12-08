//! Simple Analytics script for Laravel for Rust, configured from the database.
//!
//! [`SimpleAnalyticsSettings`] is stored with
//! [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings) in the
//! same `simple_analytics` group as the PHP package. [`render`] returns the HTML for your layout.

#[allow(unused_imports)]
use laravel_rust_settings::Settings;
use serde::{Deserialize, Serialize};

/// HTML-escape text for content and quoted attributes.
#[allow(dead_code)]
fn e(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#039;")
}

/// A JSON value safe inside a `<script>` (Laravel's `Js::from` / `@json` with the HEX flags).
#[allow(dead_code)]
fn js(value: impl Serialize) -> String {
    serde_json::to_string(&value)
        .unwrap_or_default()
        .replace('<', "\\u003C")
        .replace('>', "\\u003E")
        .replace('&', "\\u0026")
        .replace('\'', "\\u0027")
}

#[allow(dead_code)]
fn nonce_attribute(nonce: Option<&str>) -> String {
    nonce.map_or_else(String::new, |nonce| format!(" nonce=\"{}\"", e(nonce)))
}

/// The `simple_analytics` settings group.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SimpleAnalyticsSettings {
    /// Load the Simple Analytics script.
    pub enabled: bool,
    /// Optional hostname to report the visits under (`data-hostname`).
    pub hostname: Option<String>,
}

impl Settings for SimpleAnalyticsSettings {
    const GROUP: &'static str = "simple_analytics";
}

impl SimpleAnalyticsSettings {
    /// Letters, digits, dots and dashes, ending in a 2+ letter TLD.
    #[must_use]
    pub fn has_valid_hostname(&self) -> bool {
        self.hostname.as_deref().is_some_and(|host| {
            host.rsplit_once('.').is_some_and(|(name, tld)| {
                !name.is_empty()
                    && name
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
                    && tld.len() >= 2
                    && tld.chars().all(|c| c.is_ascii_alphabetic())
            })
        })
    }
}

/// The Simple Analytics `<script>`, or `""` when disabled.
#[must_use]
pub fn script(settings: &SimpleAnalyticsSettings, nonce: Option<&str>) -> String {
    if !settings.enabled {
        return String::new();
    }
    let hostname = match settings.hostname.as_deref() {
        Some(host) if settings.has_valid_hostname() => format!(" data-hostname=\"{}\"", e(host)),
        _ => String::new(),
    };
    format!(
        r#"<script{} async src="https://scripts.simpleanalyticscdn.com/latest.js"{hostname}></script>"#,
        nonce_attribute(nonce)
    )
}

/// The `<noscript>` pixel. Leave it out when a cookie banner holds the script until consent.
#[must_use]
pub fn noscript(settings: &SimpleAnalyticsSettings) -> String {
    if settings.enabled {
        r#"<noscript><img src="https://queue.simpleanalyticscdn.com/noscript.gif" alt="" referrerpolicy="no-referrer-when-downgrade"></noscript>"#.into()
    } else {
        String::new()
    }
}

/// [`script`] with the stored settings and the request's CSP nonce
/// (`laravel::view::csp_nonce`, set by e.g. laravel-rust-security-headers).
///
/// # Errors
///
/// When the settings can't be read.
pub async fn render() -> laravel::Result<String> {
    let settings = laravel_rust_settings::get::<SimpleAnalyticsSettings>().await?;
    Ok(script(&settings, laravel::view::csp_nonce().as_deref()))
}
