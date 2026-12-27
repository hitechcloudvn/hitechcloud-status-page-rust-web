# Changelog

All notable changes to this project are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org/).

## [0.1.0] - 2026-12-27

### Added
- `StatusPageVerifier` implementing `hitechcloud_core::WebhookVerifier` with the HiTechCloud Status Page SDK (`sha256_prefixed_body` signatures), secret from `HITECHCLOUD_STATUS_PAGE_WEBHOOK_SECRET`.
- `WebhookEvent` with event type, id, data and the full payload.
- Configuration helpers (`config_loader`, `load_config`, `client_options`, `client_from_env`).
- Feature `axum`: `StatusPageWebhook` extractor, `webhook_layer`, `StatusPageClient`.
- Feature `actix`: `StatusPageWebhook` extractor, `webhook_data`, `StatusPageClient`.
