use laravel_rust_simple_analytics::{SimpleAnalyticsSettings, noscript, script};

#[test]
fn renders_the_script_with_a_valid_hostname() {
    let mut settings = SimpleAnalyticsSettings {
        enabled: true,
        hostname: Some("example.com".into()),
    };
    assert_eq!(
        script(&settings, Some("n")),
        r#"<script nonce="n" async src="https://scripts.simpleanalyticscdn.com/latest.js" data-hostname="example.com"></script>"#
    );
    settings.hostname = Some("not a host".into());
    assert!(!script(&settings, None).contains("data-hostname"));
    assert!(noscript(&settings).contains("noscript.gif"));
}

#[test]
fn renders_nothing_when_disabled() {
    assert_eq!(script(&SimpleAnalyticsSettings::default(), None), "");
    assert_eq!(noscript(&SimpleAnalyticsSettings::default()), "");
}
