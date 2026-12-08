![Laravel Rust Simple Analytics](banners/laravel-rust-simple-analytics.png)

# Laravel Rust Simple Analytics

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-simple-analytics?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-simple-analytics/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-simple-analytics/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-simple-analytics/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-simple-analytics?style=flat-square)](LICENSE.md)

[Simple Analytics script](https://www.simpleanalytics.com) for [Laravel for Rust](https://laravel.com/rust), with its settings stored in the database: change them without a deploy.

Rust port of [jeffersongoncalves/laravel-simple-analytics](https://github.com/jeffersongoncalves/laravel-simple-analytics). The settings live in the same `settings` rows (group `simple_analytics`), through [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings), so a PHP app and a Rust app can share them.

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
jeffersongoncalves-laravel-rust-simple-analytics = "0.1"
jeffersongoncalves-laravel-rust-settings = "0.1"
```

Register the settings provider (it creates the `settings` table):

```rust
providers.add(laravel_rust_settings::SettingsServiceProvider);
```

## Usage

```rust
use laravel_rust_simple_analytics::SimpleAnalyticsSettings;

laravel_rust_settings::save(&SimpleAnalyticsSettings {
    enabled: true,
    hostname: Some("example.com".into()),
})
.await?;

// in your layout; "" when disabled
let script = laravel_rust_simple_analytics::render().await?;
let fallback = laravel_rust_simple_analytics::noscript(
    &laravel_rust_settings::get::<SimpleAnalyticsSettings>().await?,
);
```

`render` adds the request's CSP nonce (`laravel::view::csp_nonce()`, set by [laravel-rust-security-headers](https://github.com/jeffersongoncalves/laravel-rust-security-headers)). `script(&settings, nonce)` renders from given settings.

The `<noscript>` pixel can't wait for consent: leave it out when a cookie banner holds the script until the visitor agrees, as the PHP package does.

## Settings

| Setting | Default | Meaning |
|---|---|---|
| `enabled` | `false` | Load the script. |
| `hostname` | `None` | Report the visits under this hostname (`data-hostname`). Ignored when not a valid hostname. |

Missing rows read as the defaults above (the PHP settings migration's values).

## Errors

`render` fails when the settings can't be read.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
