#![cfg(feature = "actix")]

mod common;

use actix_web::http::StatusCode;
use actix_web::{test, web, App};
use common::{headers, verifier, FakeClient, BODY, SECRET, TIMESTAMP, TIMESTAMPED};
use hitechcloud_status_page_web::actix::{
    client_data, webhook_data_with, SharedClient, StatusPageWebhook, VerifiedWebhook,
};
use hitechcloud_status_page_web::StatusPageVerifier;
use serde_json::Value;

async fn handle(
    client: SharedClient<FakeClient>,
    VerifiedWebhook(event): StatusPageWebhook,
) -> String {
    format!("{}/{}", event.event_type, client.name)
}

async fn call(v: StatusPageVerifier, body: &str, with_headers: bool) -> (StatusCode, Vec<u8>) {
    let app = test::init_service(
        App::new()
            .app_data(webhook_data_with(v))
            .app_data(client_data(FakeClient { name: "fake" }))
            .route("/webhook", web::post().to(handle)),
    )
    .await;
    let mut req = test::TestRequest::post()
        .uri("/webhook")
        .insert_header(("content-type", "application/json"))
        .set_payload(body.to_string());
    if with_headers {
        for (k, v) in headers() {
            req = req.insert_header((k, v));
        }
    }
    let resp = test::call_service(&app, req.to_request()).await;
    let status = resp.status();
    (status, test::read_body(resp).await.to_vec())
}

fn error_code(body: &[u8]) -> String {
    let v: Value = serde_json::from_slice(body).unwrap();
    assert_eq!(v["ok"], Value::Bool(false));
    v["error"].as_str().unwrap().to_string()
}

#[actix_web::test]
async fn valid_delivery_reaches_the_handler() {
    let (status, body) = call(verifier(), BODY, true).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, b"test.event/fake");
}

#[actix_web::test]
async fn invalid_deliveries_answer_401_json() {
    let tampered = BODY.replace("test.event", "test.evil");
    for (body, with_headers) in [(tampered.as_str(), true), (BODY, false)] {
        let (status, resp) = call(verifier(), body, with_headers).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert_eq!(error_code(&resp), "invalid_signature");
    }
    let wrong = StatusPageVerifier::new("whsec_other").with_now(TIMESTAMP);
    let (status, _) = call(wrong, BODY, true).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[actix_web::test]
async fn stale_delivery() {
    let late = StatusPageVerifier::new(SECRET).with_now(TIMESTAMP + 3600);
    let (status, _) = call(late, BODY, true).await;
    let expected = if TIMESTAMPED {
        StatusCode::UNAUTHORIZED
    } else {
        StatusCode::OK
    };
    assert_eq!(status, expected);
}

#[actix_web::test]
async fn missing_secret_answers_500() {
    let (status, body) = call(StatusPageVerifier::new(""), BODY, true).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(error_code(&body), "webhook_secret_not_configured");
}
