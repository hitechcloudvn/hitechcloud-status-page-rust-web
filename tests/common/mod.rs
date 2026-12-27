//! Signed test delivery shared by the tests (generated from the reference implementation).
#![allow(dead_code)]

use hitechcloud_status_page_web::StatusPageVerifier;

pub const SECRET: &str = "whsec_test";
pub const TIMESTAMP: i64 = 1700000000;
pub const BODY: &str = r#"{"event":"test.event","data":{"id":1}}"#;
pub const SIGNATURE: &str =
    "sha256=5970dc6e90d336b62f6e6153dfc629dea96d752b885a64a4b96e7428880f5c5f";
pub const SIGNATURE_HEADER: &str = "X-HiTechCloud-Signature";
/// `true` when the scheme signs a timestamp (stale deliveries are rejected).
pub const TIMESTAMPED: bool = false;

/// Headers of the signed delivery.
pub fn headers() -> Vec<(&'static str, String)> {
    vec![(SIGNATURE_HEADER, SIGNATURE.to_string())]
}

/// Verifier with the test secret and a clock fixed at the signing time.
pub fn verifier() -> StatusPageVerifier {
    StatusPageVerifier::new(SECRET).with_now(TIMESTAMP)
}

/// Stand-in for a client shared with the handlers.
pub struct FakeClient {
    pub name: &'static str,
}
