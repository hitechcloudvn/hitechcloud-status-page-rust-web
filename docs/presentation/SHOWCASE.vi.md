<p align="center"><img src="images/banner-vi.png" alt="HiTechCloud Status Page cho Rust web"></p>

# Showcase: HiTechCloud Status Page cho Rust web

[English](SHOWCASE.md) · **Tiếng Việt** · [Về README](../../README.vi.md)

Extractor webhook HiTechCloud Status Page đã kiểm chữ ký cho axum và actix-web.

Tải về: [PowerPoint](hitechcloud-status-page-rust-web-vi.pptx) · [PDF](hitechcloud-status-page-rust-web-vi.pdf)

## Tin vào chữ ký, không tin người gọi

| Trước đây | Với dự án này |
| --- | --- |
| Đội vận hành biết sự cố qua lời khách hàng | Sự kiện sự cố đã kiểm chữ ký kích hoạt thông báo của bạn |
| Handler nào cũng phải nhớ kiểm chữ ký | Kiểu của tham số đã nói lên rằng chữ ký được kiểm |
| Client API bị tạo lại trong từng handler | Một client dùng chung, lấy ra ở nơi cần |

## Webhook sự cố trong Rust

<img src="images/features-vi.png" alt="Extractor đã kiểm; Sự kiện có kiểu; axum và actix-web; Client dùng chung; Lỗi dạng JSON; Verifier tự tạo">

## Đường đi của một webhook

<img src="images/flow-vi.png" alt="Có sự kiện → Extractor kiểm tra → Handler chạy → Yêu cầu sai bị chặn">

## Crate, feature và tệp

| Thành phần | Nhiệm vụ |
| --- | --- |
| hitechcloud-status-page-web | Crate này, bản 0.1 trên crates.io |
| feature axum | Layer và extractor cho axum 0.8 |
| feature actix | App data và extractor cho actix-web 4 |
| hitechcloud-core | Nền chung: cấu hình, trait verifier và phản hồi lỗi |
| hitechcloud-status-page | Crate SDK có client API và verify_webhook |
| examples/ | axum.rs và actix.rs, đều chạy được |

## Nhận sự kiện đầu tiên

1. Thêm crate kèm feature axum hoặc actix
2. Đặt HITECHCLOUD_STATUS_PAGE_WEBHOOK_SECRET
3. Thêm layer webhook và một route
4. Gửi thử một webhook từ cổng quản lý

```bash
# in your project
cargo add hitechcloud-status-page-web --features axum
#   use --features actix for actix-web

# run the example from a clone of this repository
export HITECHCLOUD_STATUS_PAGE_WEBHOOK_SECRET=...
cargo run --example axum --features axum
```

## Trước khi chạy thật

- **Chữ ký không có timestamp.** Chỉ phần thân được ký, hãy lưu mã sự kiện và bỏ qua lần gửi đã nhận
- **Tham số cuối với axum.** Extractor đọc thân yêu cầu nên phải là tham số cuối cùng của handler
- **Phiên bản 0.1.** API còn có thể thay đổi: giữ yêu cầu phiên bản ở 0.1 và đọc nhật ký thay đổi

## Xem trước bài giới thiệu

[<img src="images/deck-vi.png" alt="Xem trước bài giới thiệu">](hitechcloud-status-page-rust-web-vi.pdf)
