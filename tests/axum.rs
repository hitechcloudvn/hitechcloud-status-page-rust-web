#![cfg(feature = "axum")]

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::routing::post;
use axum::Router;
use common::{headers, verifier, FakeClient, BODY, SECRET, TIMESTAMP, TIMESTAMPED};
use hitechcloud_status_page_web::axum::{
    client_layer, webhook_layer_with, SharedClient, StatusPageWebhook, VerifiedWebhook,
};
use hitechcloud_status_page_web::StatusPageVerifier;
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;

async fn handle(
    client: SharedClient<FakeClient>,
    VerifiedWebhook(event): StatusPageWebhook,
) -> String {
    format!("{}/{}", event.event_type, client.name)
}

fn app(v: StatusPageVerifier) -> Router {
    Router::new()
        .route("/webhook", post(handle))
        .layer(webhook_layer_with(v))
        .layer(client_layer(FakeClient { name: "fake" }))
}

fn request(body: &str, with_headers: bool) -> Request<Body> {
    let mut builder = Request::post("/webhook").header("content-type", "application/json");
    if with_headers {
        for (k, v) in headers() {
            builder = builder.header(k, v);
        }
    }
    builder.body(Body::from(body.to_string())).unwrap()
}

async fn send(app: Router, req: Request<Body>) -> (StatusCode, String) {
    let resp = app.oneshot(req).await.unwrap();
    let status = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

fn error_code(body: &str) -> String {
    let v: Value = serde_json::from_str(body).unwrap();
    assert_eq!(v["ok"], Value::Bool(false));
    v["error"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn valid_delivery_reaches_the_handler() {
    let (status, body) = send(app(verifier()), request(BODY, true)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, "test.event/fake");
}

#[tokio::test]
async fn invalid_deliveries_answer_401_json() {
    let tampered = BODY.replace("test.event", "test.evil");
    for req in [request(&tampered, true), request(BODY, false)] {
        let (status, body) = send(app(verifier()), req).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert_eq!(error_code(&body), "invalid_signature");
    }
    let wrong = StatusPageVerifier::new("whsec_other").with_now(TIMESTAMP);
    let (status, _) = send(app(wrong), request(BODY, true)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn stale_delivery() {
    let late = StatusPageVerifier::new(SECRET).with_now(TIMESTAMP + 3600);
    let (status, _) = send(app(late), request(BODY, true)).await;
    let expected = if TIMESTAMPED {
        StatusCode::UNAUTHORIZED
    } else {
        StatusCode::OK
    };
    assert_eq!(status, expected);
}

#[tokio::test]
async fn missing_secret_answers_500() {
    let (status, body) = send(app(StatusPageVerifier::new("")), request(BODY, true)).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(error_code(&body), "webhook_secret_not_configured");
}
