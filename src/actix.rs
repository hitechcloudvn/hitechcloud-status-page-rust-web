//! actix-web 4 integration (feature `actix`).
//!
//! ```no_run
//! use actix_web::{web, App};
//! use hitechcloud_status_page_web::actix::{webhook_data, VerifiedWebhook, StatusPageWebhook};
//!
//! async fn handle(VerifiedWebhook(event): StatusPageWebhook) -> &'static str {
//!     println!("{} {}", event.event_type, event.data);
//!     "ok"
//! }
//!
//! let _app = App::new()
//!     .app_data(webhook_data())
//!     .route("/webhooks/status-page", web::post().to(handle));
//! ```

use actix_web::web;

pub use hitechcloud_core::actix::{client_data, header_pairs, SharedClient, VerifiedWebhook};

use crate::{sdk, StatusPageVerifier};

/// Extractor yielding a verified [`crate::WebhookEvent`]; 401 JSON `invalid_signature` on failure.
pub type StatusPageWebhook = VerifiedWebhook<StatusPageVerifier>;

/// Extractor for the shared SDK client registered with [`client_data`].
pub type StatusPageClient = SharedClient<sdk::Client>;

/// App data registering a verifier that reads `HITECHCLOUD_STATUS_PAGE_WEBHOOK_SECRET`.
pub fn webhook_data() -> web::Data<StatusPageVerifier> {
    webhook_data_with(StatusPageVerifier::from_env())
}

/// App data registering a given verifier.
pub fn webhook_data_with(verifier: StatusPageVerifier) -> web::Data<StatusPageVerifier> {
    hitechcloud_core::actix::webhook_data(verifier)
}
