use std::time::{Duration, SystemTime, UNIX_EPOCH};

use asher::webhook::{construct_event, DEFAULT_TOLERANCE};
use asher::SignatureVerificationError;
use hmac::{Hmac, Mac};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64
}

fn sign(secret: &str, timestamp: i64, body: &[u8]) -> String {
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).unwrap();
    mac.update(timestamp.to_string().as_bytes());
    mac.update(b".");
    mac.update(body);
    hex::encode(mac.finalize().into_bytes())
}

#[test]
fn verifies_a_valid_signature() {
    let secret = "whsec_test";
    let body = br#"{"id":"evt_1","type":"ping","created":1699999999,"data":{"message":"This is a test event from Asher."}}"#;
    let ts = now();
    let sig = sign(secret, ts, body);
    let header = format!("t={ts},v1={sig}");

    let event = construct_event(body, &header, secret, DEFAULT_TOLERANCE).expect("should verify");
    assert_eq!(event.id, "evt_1");
    assert_eq!(event.event_type, "ping");
    assert_eq!(event.created, 1699999999);
    assert_eq!(
        event.data.get("message").and_then(|v| v.as_str()),
        Some("This is a test event from Asher.")
    );
}

#[test]
fn parses_payment_event_data() {
    let secret = "whsec_test";
    let body = br#"{"id":"evt_2","type":"payment.succeeded","created":1699999999,"data":{"transaction_id":123,"status":"COMPLETED","amount":25.0,"amount_usd":25.0,"local_amount":null,"local_currency":"NGN","asset_symbol":"USDC","network":"SOL","tx_hash":"abc","customer_email":"buyer@example.com","payment_link_id":5,"invoice_id":null,"invoice_number":null,"created_at":"2026-07-12T10:00:00Z"}}"#;
    let ts = now();
    let sig = sign(secret, ts, body);
    let header = format!("t={ts},v1={sig}");

    let event = construct_event(body, &header, secret, DEFAULT_TOLERANCE).expect("should verify");
    let data = event.payment_data().expect("should deserialize");
    assert_eq!(data.transaction_id, 123);
    assert_eq!(data.status, "COMPLETED");
    assert_eq!(data.amount, 25.0);
    assert_eq!(data.local_amount, None);
    assert_eq!(data.local_currency.as_deref(), Some("NGN"));
    assert_eq!(data.payment_link_id, Some(5));
    assert_eq!(data.invoice_id, None);
}

#[test]
fn rejects_mismatched_signature() {
    let body = br#"{"id":"evt_1","type":"ping","created":1,"data":{}}"#;
    let ts = now();
    let sig = sign("whsec_correct", ts, body);
    let header = format!("t={ts},v1={sig}");

    let err = construct_event(body, &header, "whsec_wrong", DEFAULT_TOLERANCE).unwrap_err();
    assert!(matches!(err, SignatureVerificationError::SignatureMismatch));
}

#[test]
fn rejects_tampered_body() {
    let secret = "whsec_test";
    let body = br#"{"id":"evt_1","type":"ping","created":1,"data":{}}"#;
    let ts = now();
    let sig = sign(secret, ts, body);
    let header = format!("t={ts},v1={sig}");

    let tampered = br#"{"id":"evt_1","type":"ping","created":1,"data":{"x":1}}"#;
    let err = construct_event(tampered, &header, secret, DEFAULT_TOLERANCE).unwrap_err();
    assert!(matches!(err, SignatureVerificationError::SignatureMismatch));
}

#[test]
fn rejects_malformed_header_missing_t() {
    let err = construct_event(b"{}", "v1=deadbeef", "secret", DEFAULT_TOLERANCE).unwrap_err();
    assert!(matches!(
        err,
        SignatureVerificationError::MalformedHeader(_)
    ));
}

#[test]
fn rejects_malformed_header_missing_v1() {
    let err = construct_event(b"{}", "t=123", "secret", DEFAULT_TOLERANCE).unwrap_err();
    assert!(matches!(
        err,
        SignatureVerificationError::MalformedHeader(_)
    ));
}

#[test]
fn rejects_non_numeric_timestamp() {
    let err =
        construct_event(b"{}", "t=notanumber,v1=deadbeef", "secret", DEFAULT_TOLERANCE)
            .unwrap_err();
    assert!(matches!(
        err,
        SignatureVerificationError::MalformedHeader(_)
    ));
}

#[test]
fn rejects_non_hex_signature() {
    let ts = now();
    let header = format!("t={ts},v1=not-hex-zz");
    let err = construct_event(b"{}", &header, "secret", DEFAULT_TOLERANCE).unwrap_err();
    assert!(matches!(
        err,
        SignatureVerificationError::MalformedHeader(_)
    ));
}

#[test]
fn rejects_expired_timestamp() {
    let secret = "whsec_test";
    let body = br#"{"id":"evt_1","type":"ping","created":1,"data":{}}"#;
    let old_ts = now() - 3600; // 1 hour ago, outside the default 300s tolerance
    let sig = sign(secret, old_ts, body);
    let header = format!("t={old_ts},v1={sig}");

    let err = construct_event(body, &header, secret, DEFAULT_TOLERANCE).unwrap_err();
    assert!(matches!(
        err,
        SignatureVerificationError::TimestampOutsideTolerance { .. }
    ));
}

#[test]
fn accepts_expired_timestamp_with_wider_tolerance() {
    let secret = "whsec_test";
    let body = br#"{"id":"evt_1","type":"ping","created":1,"data":{}}"#;
    let old_ts = now() - 3600;
    let sig = sign(secret, old_ts, body);
    let header = format!("t={old_ts},v1={sig}");

    let event = construct_event(body, &header, secret, Duration::from_secs(7200))
        .expect("should verify within widened tolerance");
    assert_eq!(event.id, "evt_1");
}
