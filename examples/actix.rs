//! actix-web server receiving HiTechCloud Status Page webhooks.
//!
//! `HITECHCLOUD_STATUS_PAGE_WEBHOOK_SECRET=<secret from the portal> cargo run --example actix --features actix`
//! then point the webhook of your HiTechCloud Status Page account at `https://<your host>/webhooks/status-page`.

use actix_web::{web, App, HttpResponse, HttpServer};
use hitechcloud_status_page_web::actix::{
    client_data, webhook_data, StatusPageClient, StatusPageWebhook, VerifiedWebhook,
};

async fn webhook(
    _client: StatusPageClient,
    VerifiedWebhook(event): StatusPageWebhook,
) -> HttpResponse {
    println!("{} {}", event.event_type, event.data);
    HttpResponse::Ok().json(serde_json::json!({ "ok": true }))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let client = hitechcloud_status_page_web::client_from_env().map_err(std::io::Error::other)?;
    let client = client_data(client);
    let verifier = webhook_data();
    HttpServer::new(move || {
        App::new()
            .app_data(verifier.clone())
            .app_data(client.clone())
            .route("/webhooks/status-page", web::post().to(webhook))
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}
