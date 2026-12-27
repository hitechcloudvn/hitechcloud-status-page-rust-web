//! axum 0.8 integration (feature `axum`).
//!
//! ```no_run
//! use axum::{routing::post, Router};
//! use hitechcloud_status_page_web::axum::{webhook_layer, VerifiedWebhook, StatusPageWebhook};
//!
//! async fn handle(VerifiedWebhook(event): StatusPageWebhook) -> &'static str {
//!     println!("{} {}", event.event_type, event.data);
//!     "ok"
//! }
//!
//! let app: Router = Router::new()
//!     .route("/webhooks/status-page", post(handle))
//!     .layer(webhook_layer());
//! ```

use std::sync::Arc;

use axum::Extension;

pub use hitechcloud_core::axum::{client_layer, header_pairs, SharedClient, VerifiedWebhook};

use crate::{sdk, StatusPageVerifier};

/// Extractor yielding a verified [`crate::WebhookEvent`]; 401 JSON `invalid_signature` on failure.
pub type StatusPageWebhook = VerifiedWebhook<StatusPageVerifier>;

/// Extractor for the shared SDK client registered with [`client_layer`].
pub type StatusPageClient = SharedClient<sdk::Client>;

/// Layer registering a verifier that reads `HITECHCLOUD_STATUS_PAGE_WEBHOOK_SECRET`.
pub fn webhook_layer() -> Extension<Arc<StatusPageVerifier>> {
    webhook_layer_with(StatusPageVerifier::from_env())
}

/// Layer registering a given verifier.
pub fn webhook_layer_with(verifier: StatusPageVerifier) -> Extension<Arc<StatusPageVerifier>> {
    hitechcloud_core::axum::webhook_layer(verifier)
}
