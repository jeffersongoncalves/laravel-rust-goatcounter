![Laravel Rust Goatcounter](banners/laravel-rust-goatcounter.png)

# Laravel Rust Goatcounter

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-goatcounter?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-goatcounter/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-goatcounter/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-goatcounter/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-goatcounter?style=flat-square)](LICENSE.md)

[GoatCounter script](https://www.goatcounter.com) for [Laravel for Rust](https://laravel.com/rust), with its settings stored in the database: change them without a deploy.

Rust port of [jeffersongoncalves/laravel-goatcounter](https://github.com/jeffersongoncalves/laravel-goatcounter). The settings live in the same `settings` rows (group `goatcounter`), through [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings), so a PHP app and a Rust app can share them.

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
jeffersongoncalves-laravel-rust-goatcounter = "0.1"
jeffersongoncalves-laravel-rust-settings = "0.1"
```

Register the settings provider (it creates the `settings` table):

```rust
providers.add(laravel_rust_settings::SettingsServiceProvider);
```

## Usage

```rust
use laravel_rust_goatcounter::GoatCounterSettings;

laravel_rust_settings::save(&GoatCounterSettings { code: Some("my-site".into()) }).await?;

// in your layout's <head>; "" without a valid code
let goatcounter = laravel_rust_goatcounter::render().await?;
```

`render` adds the request's CSP nonce (`laravel::view::csp_nonce()`, set by [laravel-rust-security-headers](https://github.com/jeffersongoncalves/laravel-rust-security-headers)). `script(&settings, nonce)` renders from given settings.

## Settings

| Setting | Default | Meaning |
|---|---|---|
| `code` | `None` | GoatCounter code (`<code>.goatcounter.com`): letters, digits and dashes. Anything else renders nothing. |

Missing rows read as the defaults above (the PHP settings migration's values).

## Errors

`render` fails when the settings can't be read.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
