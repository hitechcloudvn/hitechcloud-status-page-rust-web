<p align="center"><img src="docs/presentation/images/banner-en.png" alt="HiTechCloud Status Page for Rust web: Verified HiTechCloud Status Page webhook extractors for axum and actix-web"></p>

# HiTechCloud Status Page for Rust web

**English** · [Tiếng Việt](README.vi.md)

Rust crate that receives webhooks from HiTechCloud Status Page. The extractor checks the signature and parses the event before your handler runs, so an unverified request never becomes a handler argument. It also shares one SDK client. For services built with axum 0.8 or actix-web 4; pick the framework with a Cargo feature.

**Showcase**: [features, flow, components](docs/presentation/SHOWCASE.md) · **Overview deck**: [PowerPoint](docs/presentation/hitechcloud-status-page-rust-web-en.pptx), [PDF](docs/presentation/hitechcloud-status-page-rust-web-en.pdf)

<p align="center"><img src="docs/presentation/images/features-en.png" alt="Incident webhooks in Rust: Verified extractor; Typed event; axum and actix-web; Shared client; JSON failures; Your own verifier"></p>

## How it works

<p align="center"><img src="docs/presentation/images/flow-en.png" alt="Event happens → The extractor checks it → Handler runs → Bad requests stop"></p>

## Crates

[![CI](https://github.com/hitechcloudvn/hitechcloud-status-page-rust-web/actions/workflows/ci.yml/badge.svg)](https://github.com/hitechcloudvn/hitechcloud-status-page-rust-web/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/hitechcloud-status-page-web)](https://crates.io/crates/hitechcloud-status-page-web)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

| Crate | Role |
| --- | --- |
| [`hitechcloud-status-page-web`](https://crates.io/crates/hitechcloud-status-page-web) | This crate: extractors for axum 0.8 (feature `axum`) and actix-web 4 (feature `actix`) |
| [`hitechcloud-status-page`](https://crates.io/crates/hitechcloud-status-page) | API client and `verify_webhook`, from the [HiTechCloud Status Page SDK](https://github.com/hitechcloudvn/hitechcloud-status-page-sdk) |
| [`hitechcloud-core`](https://crates.io/crates/hitechcloud-core) | Shared configuration, verifier trait and error answers ([repository](https://github.com/hitechcloudvn/hitechcloud-rust-core)) |

## Installation

```toml
[dependencies]
hitechcloud-status-page-web = { version = "0.1", features = ["axum"] }
```

Use `features = ["actix"]` for actix-web.

## Configuration

| Variable | Purpose |
| --- | --- |
| `HITECHCLOUD_STATUS_PAGE_WEBHOOK_SECRET` | Webhook signing secret (required to receive webhooks; unset: 500 `webhook_secret_not_configured`) |
| `HITECHCLOUD_STATUS_PAGE_URL` | API base URL (default `https://status-page.hitechcloud.vn`) |
| `HITECHCLOUD_STATUS_PAGE_KEY`, `HITECHCLOUD_STATUS_PAGE_SECRET` | API credentials for the shared client |
| `HITECHCLOUD_STATUS_PAGE_TIMEOUT`, `HITECHCLOUD_STATUS_PAGE_MAX_RETRIES` | Client timeout (seconds) and retries |

Reading a status page needs no key: leave `_KEY` and `_SECRET` empty.

## axum

```rust
use axum::{routing::post, Router};
use hitechcloud_status_page_web::axum::{
    client_layer, webhook_layer, VerifiedWebhook, StatusPageClient, StatusPageWebhook,
};

async fn webhook(client: StatusPageClient, VerifiedWebhook(event): StatusPageWebhook) -> &'static str {
    match event.event_type.as_str() {
        "incident.created" => { /* event.data */ }
        _ => {}
    }
    "ok"
}

let app: Router = Router::new()
    .route("/webhooks/status-page", post(webhook))
    .layer(webhook_layer())                                  // secret from HITECHCLOUD_STATUS_PAGE_WEBHOOK_SECRET
    .layer(client_layer(hitechcloud_status_page_web::client_from_env()?));
```

In axum the webhook extractor reads the body, so it must be the last handler argument.

## actix-web

```rust
use actix_web::{web, App};
use hitechcloud_status_page_web::actix::{client_data, webhook_data, VerifiedWebhook, StatusPageWebhook};

async fn webhook(VerifiedWebhook(event): StatusPageWebhook) -> &'static str {
    "ok"
}

App::new()
    .app_data(webhook_data())
    .app_data(client_data(hitechcloud_status_page_web::client_from_env()?))
    .route("/webhooks/status-page", web::post().to(webhook));
```

## Webhook verification

The extractor reads the raw body, checks the `X-HiTechCloud-Signature` header with the SDK's `verify_webhook` (`sha256_prefixed_body`) and only then runs the handler. Failures answer JSON `{"ok": false, "error": "...", "message": "..."}`:

| Status | `error` | When |
| --- | --- | --- |
| 401 | `invalid_signature` | missing header, bad signature or invalid JSON |
| 500 | `webhook_secret_not_configured` | `HITECHCLOUD_STATUS_PAGE_WEBHOOK_SECRET` is not set |

`WebhookEvent` exposes `event_type`, `id`, `data` and the full `payload`. Documented events: `incident.created`, `incident.updated`, `incident.resolved`, `maintenance.scheduled`.
Use `StatusPageVerifier::new(secret)` with `webhook_layer_with` / `webhook_data_with` to pass the secret yourself, and `.with_tolerance(seconds)` to change the timestamp window.

## Examples

```bash
HITECHCLOUD_STATUS_PAGE_WEBHOOK_SECRET=... cargo run --example axum --features axum
HITECHCLOUD_STATUS_PAGE_WEBHOOK_SECRET=... cargo run --example actix --features actix
```

## Development

```bash
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

Generated by hitechcloud-sdk-generator from the HiTechCloud Status Page manifest; do not edit by hand.

## License

MIT, see [LICENSE](LICENSE).

## Project documents

[License](LICENSE) · [Security policy](SECURITY.md) · [Contributing](CONTRIBUTING.md) · [Code of conduct](CODE_OF_CONDUCT.md) · [Support](SUPPORT.md) · [Changelog](CHANGELOG.md)
