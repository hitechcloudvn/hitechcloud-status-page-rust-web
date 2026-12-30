<p align="center"><img src="images/banner-en.png" alt="HiTechCloud Status Page for Rust web"></p>

# HiTechCloud Status Page for Rust web: showcase

**English** · [Tiếng Việt](SHOWCASE.vi.md) · [Back to README](../../README.md)

Verified HiTechCloud Status Page webhook extractors for axum and actix-web.

Download: [PowerPoint](hitechcloud-status-page-rust-web-en.pptx) · [PDF](hitechcloud-status-page-rust-web-en.pdf)

## Trust the event, not the caller

| Before | With this project |
| --- | --- |
| The team hears about an incident from customers | A verified incident event triggers your own notification |
| Every handler has to remember to verify the signature | The type of the argument proves that it was verified |
| The API client is created again in each handler | One client is shared as state and extracted where needed |

## Incident webhooks in Rust

<img src="images/features-en.png" alt="Verified extractor; Typed event; axum and actix-web; Shared client; JSON failures; Your own verifier">

## The path of one delivery

<img src="images/flow-en.png" alt="Event happens → The extractor checks it → Handler runs → Bad requests stop">

## Crates, features and files

| Part | What it does |
| --- | --- |
| hitechcloud-status-page-web | This crate, version 0.1 on crates.io |
| feature axum | Layers and extractors for axum 0.8 |
| feature actix | App data and extractors for actix-web 4 |
| hitechcloud-core | Shared base: configuration, verifier trait and error answers |
| hitechcloud-status-page | SDK crate with the API client and verify_webhook |
| examples/ | axum.rs and actix.rs, both runnable |

## Receive the first event

1. Add the crate with the axum or actix feature
2. Set HITECHCLOUD_STATUS_PAGE_WEBHOOK_SECRET
3. Add the webhook layer and a route
4. Send a test delivery from the portal

```bash
# in your project
cargo add hitechcloud-status-page-web --features axum
#   use --features actix for actix-web

# run the example from a clone of this repository
export HITECHCLOUD_STATUS_PAGE_WEBHOOK_SECRET=...
cargo run --example axum --features axum
```

## Before production

- **No timestamp in the signature.** Only the body is signed, so store the event ID and ignore deliveries you have already seen
- **Last argument in axum.** The extractor reads the body, so it has to be the last argument of the handler
- **Version 0.1.** The API may still change: keep the version requirement at 0.1 and read the changelog

## Deck preview

[<img src="images/deck-en.png" alt="Deck preview">](hitechcloud-status-page-rust-web-en.pdf)
