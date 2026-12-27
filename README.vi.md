# HiTechCloud Status Page cho axum và actix-web

[English](README.md)

Gói tích hợp framework web Rust cho [HiTechCloud Status Page](https://developers.hitechcloud.vn/sdk): extractor xác minh webhook cho axum 0.8 và actix-web 4, cùng client [SDK HiTechCloud Status Page](https://github.com/hitechcloudvn/hitechcloud-status-page-sdk) dùng chung, xây trên [`hitechcloud-core`](https://github.com/hitechcloudvn/hitechcloud-rust-core).

## Cài đặt (trong khi crate chưa lên crates.io)

```toml
[dependencies]
hitechcloud-status-page-web = { version = "0.1", features = ["axum"] }
```

Dùng `features = ["actix"]` cho actix-web.

## Cấu hình

| Biến | Công dụng |
| --- | --- |
| `HITECHCLOUD_STATUS_PAGE_WEBHOOK_SECRET` | Secret ký webhook (bắt buộc để nhận webhook; không đặt: 500 `webhook_secret_not_configured`) |
| `HITECHCLOUD_STATUS_PAGE_URL` | Địa chỉ API (mặc định `https://status-page.hitechcloud.vn`) |
| `HITECHCLOUD_STATUS_PAGE_KEY`, `HITECHCLOUD_STATUS_PAGE_SECRET` | Thông tin xác thực API cho client dùng chung |
| `HITECHCLOUD_STATUS_PAGE_TIMEOUT`, `HITECHCLOUD_STATUS_PAGE_MAX_RETRIES` | Thời gian chờ (giây) và số lần thử lại của client |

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
    .layer(webhook_layer())                                  // secret lấy từ HITECHCLOUD_STATUS_PAGE_WEBHOOK_SECRET
    .layer(client_layer(hitechcloud_status_page_web::client_from_env()?));
```

Với axum, extractor webhook đọc body nên phải là tham số cuối cùng của handler.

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

## Xác minh webhook

Extractor đọc nguyên văn body, kiểm tra header `X-HiTechCloud-Signature` bằng `verify_webhook` của SDK (`sha256_prefixed_body`) rồi mới chạy handler. Khi lỗi trả JSON `{"ok": false, "error": "...", "message": "..."}`:

| Mã | `error` | Khi nào |
| --- | --- | --- |
| 401 | `invalid_signature` | thiếu header, sai chữ ký hoặc JSON không hợp lệ |
| 500 | `webhook_secret_not_configured` | chưa đặt `HITECHCLOUD_STATUS_PAGE_WEBHOOK_SECRET` |

`WebhookEvent` có `event_type`, `id`, `data` và toàn bộ `payload`. Các sự kiện được tài liệu hoá: `incident.created`, `incident.updated`, `incident.resolved`, `maintenance.scheduled`.
Dùng `StatusPageVerifier::new(secret)` với `webhook_layer_with` / `webhook_data_with` để tự truyền secret, và `.with_tolerance(seconds)` để đổi khoảng thời gian chấp nhận.

## Ví dụ

```bash
HITECHCLOUD_STATUS_PAGE_WEBHOOK_SECRET=... cargo run --example axum --features axum
HITECHCLOUD_STATUS_PAGE_WEBHOOK_SECRET=... cargo run --example actix --features actix
```

## Phát triển

```bash
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

Sinh tự động bởi hitechcloud-sdk-generator từ manifest HiTechCloud Status Page; không sửa tay.

## Giấy phép

MIT, xem [LICENSE](LICENSE).
