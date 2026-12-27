mod common;

use common::{headers, verifier, BODY, SECRET, SIGNATURE_HEADER, TIMESTAMP, TIMESTAMPED};
use hitechcloud_core::{WebhookError, WebhookVerifier};
use hitechcloud_status_page_web::{
    client_from_config, client_options, config_loader, sdk, StatusPageVerifier, WebhookEvent,
    ENV_PREFIX, ENV_WEBHOOK_SECRET, WEBHOOK_EVENTS,
};

fn pairs<'a>(h: &'a [(&'static str, String)]) -> Vec<(&'static str, &'a str)> {
    h.iter().map(|(k, v)| (*k, v.as_str())).collect()
}

#[test]
fn accepts_signed_delivery() {
    let h = headers();
    let event = verifier().verify(BODY.as_bytes(), &pairs(&h)).unwrap();
    assert_eq!(event.event_type, "test.event");
    assert_eq!(event.data["id"], 1);
    assert!(event.is("test.event"));
    assert!(!event.is_documented());
}

#[test]
fn header_names_are_case_insensitive() {
    let h: Vec<(String, String)> = headers()
        .into_iter()
        .map(|(k, v)| (k.to_ascii_lowercase(), v))
        .collect();
    let p: Vec<(&str, &str)> = h.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    assert!(verifier().verify(BODY.as_bytes(), &p).is_ok());
}

#[test]
fn rejects_tampered_body_wrong_secret_and_missing_header() {
    let h = headers();
    let tampered = BODY.replace("test.event", "test.evil");
    assert!(matches!(
        verifier().verify(tampered.as_bytes(), &pairs(&h)),
        Err(WebhookError::Invalid(_))
    ));
    let other = StatusPageVerifier::new("whsec_other").with_now(TIMESTAMP);
    assert!(matches!(
        other.verify(BODY.as_bytes(), &pairs(&h)),
        Err(WebhookError::Invalid(_))
    ));
    let without: Vec<(&str, &str)> = pairs(&h)
        .into_iter()
        .filter(|(k, _)| !k.eq_ignore_ascii_case(SIGNATURE_HEADER))
        .collect();
    assert!(matches!(
        verifier().verify(BODY.as_bytes(), &without),
        Err(WebhookError::Invalid(_))
    ));
}

#[test]
fn rejects_stale_timestamp() {
    let h = headers();
    let late = StatusPageVerifier::new(SECRET).with_now(TIMESTAMP + 3600);
    let result = late.verify(BODY.as_bytes(), &pairs(&h));
    if TIMESTAMPED {
        assert!(matches!(result, Err(WebhookError::Invalid(_))));
        let relaxed = StatusPageVerifier::new(SECRET)
            .with_now(TIMESTAMP + 3600)
            .with_tolerance(0);
        assert!(relaxed.verify(BODY.as_bytes(), &pairs(&h)).is_ok());
    } else {
        assert!(result.is_ok(), "scheme without timestamp");
    }
}

#[test]
fn empty_secret_is_not_configured() {
    let h = headers();
    let v = StatusPageVerifier::new("");
    assert!(!v.is_configured());
    assert_eq!(
        v.verify(BODY.as_bytes(), &pairs(&h)).unwrap_err(),
        WebhookError::NotConfigured
    );
    assert!(!format!("{:?}", verifier()).contains(SECRET));
}

#[test]
fn event_from_payload() {
    let e =
        WebhookEvent::from_payload(serde_json::json!({"type": "incident.created", "id": "evt_1"}));
    assert_eq!(e.event_type, "incident.created");
    assert_eq!(e.id.as_deref(), Some("evt_1"));
    assert!(e.data.is_null());
    assert!(e.is_documented());
    assert!(WEBHOOK_EVENTS.contains(&"incident.created"));
}

#[test]
fn configuration_from_environment() {
    assert_eq!(ENV_PREFIX, "HITECHCLOUD_STATUS_PAGE");
    assert_eq!(ENV_WEBHOOK_SECRET, "HITECHCLOUD_STATUS_PAGE_WEBHOOK_SECRET");
    let config = config_loader()
        .lookup(|name| match name {
            "HITECHCLOUD_STATUS_PAGE_WEBHOOK_SECRET" => Some("whsec_from_env".to_string()),
            "HITECHCLOUD_STATUS_PAGE_KEY" => Some("key".to_string()),
            _ => None,
        })
        .load()
        .unwrap();
    assert_eq!(config.base_url, sdk::DEFAULT_BASE_URL);
    assert_eq!(config.require_webhook_secret(), Ok("whsec_from_env"));
    assert!(StatusPageVerifier::from_config(&config).is_configured());
    let options = client_options(&config);
    assert_eq!(options.api_key.as_deref(), Some("key"));
    assert_eq!(options.base_url.as_deref(), Some(sdk::DEFAULT_BASE_URL));
    assert!(client_from_config(&config).is_ok());
}
