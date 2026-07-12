use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use asher::resources::ListCustomersParams;
use asher::Error;
use serde_json::json;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

/// Responds with `first_status` on the first call, then 200 OK with an
/// empty customer list on every subsequent call.
struct FlakyThenOk {
    calls: AtomicUsize,
    first_status: u16,
    first_body: serde_json::Value,
}

impl Respond for FlakyThenOk {
    fn respond(&self, _request: &Request) -> ResponseTemplate {
        let n = self.calls.fetch_add(1, Ordering::SeqCst);
        if n == 0 {
            ResponseTemplate::new(self.first_status).set_body_json(&self.first_body)
        } else {
            ResponseTemplate::new(200).set_body_json(json!({
                "status": true,
                "message": "ok",
                "total": 0,
                "customers": []
            }))
        }
    }
}

/// Always responds with the given status/body.
struct AlwaysFail {
    calls: AtomicUsize,
    status: u16,
    body: serde_json::Value,
}

impl Respond for AlwaysFail {
    fn respond(&self, _request: &Request) -> ResponseTemplate {
        self.calls.fetch_add(1, Ordering::SeqCst);
        ResponseTemplate::new(self.status).set_body_json(&self.body)
    }
}

#[tokio::test]
async fn retries_on_500_and_then_succeeds() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/customers"))
        .respond_with(FlakyThenOk {
            calls: AtomicUsize::new(0),
            first_status: 500,
            first_body: json!({"status": false, "message": "internal error"}),
        })
        .expect(2)
        .mount(&server)
        .await;

    let client = asher::Client::builder()
        .api_key("sk_test_123")
        .base_url(server.uri())
        .max_retries(2)
        .build()
        .unwrap();

    let result = client.customers().list(ListCustomersParams::new()).await;
    assert!(result.is_ok(), "expected success after retry, got {result:?}");
    assert_eq!(result.unwrap().total, 0);
}

#[tokio::test]
async fn retries_on_429_and_then_succeeds() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/customers"))
        .respond_with(FlakyThenOk {
            calls: AtomicUsize::new(0),
            first_status: 429,
            first_body: json!({
                "rule": "test",
                "error": "RATE_LIMIT_EXCEEDED",
                "retry_after": 0.05,
                "message": "Too many requests. Please retry later."
            }),
        })
        .expect(2)
        .mount(&server)
        .await;

    let client = asher::Client::builder()
        .api_key("sk_test_123")
        .base_url(server.uri())
        .max_retries(2)
        .build()
        .unwrap();

    let start = std::time::Instant::now();
    let result = client.customers().list(ListCustomersParams::new()).await;
    assert!(result.is_ok(), "expected success after retry, got {result:?}");
    // The mock's retry_after (0.05s) should have been honored -- a loose
    // lower bound so this isn't flaky under CI scheduling jitter.
    assert!(start.elapsed() >= Duration::from_millis(20));
}

#[tokio::test]
async fn does_not_retry_4xx_other_than_429() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/customers"))
        .respond_with(AlwaysFail {
            calls: AtomicUsize::new(0),
            status: 400,
            body: json!({"status": false, "message": "Bad request."}),
        })
        .expect(1)
        .mount(&server)
        .await;

    let client = asher::Client::builder()
        .api_key("sk_test_123")
        .base_url(server.uri())
        .max_retries(3)
        .build()
        .unwrap();

    let err = client
        .customers()
        .list(ListCustomersParams::new())
        .await
        .unwrap_err();
    assert!(matches!(err, Error::InvalidRequest { status: 400, .. }));
}

#[tokio::test]
async fn exhausts_retries_and_returns_api_error() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/customers"))
        .respond_with(AlwaysFail {
            calls: AtomicUsize::new(0),
            status: 503,
            body: json!({"status": false, "message": "Service unavailable."}),
        })
        // max_retries(1) => 2 attempts total.
        .expect(2)
        .mount(&server)
        .await;

    let client = asher::Client::builder()
        .api_key("sk_test_123")
        .base_url(server.uri())
        .max_retries(1)
        .build()
        .unwrap();

    let err = client
        .customers()
        .list(ListCustomersParams::new())
        .await
        .unwrap_err();
    assert!(matches!(err, Error::Api { status: 503, .. }));
}

#[tokio::test]
async fn auto_generates_idempotency_key_on_post() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/v1/customers"))
        .respond_with(move |req: &Request| {
            let has_key = req.headers.get("Idempotency-Key").is_some();
            if has_key {
                ResponseTemplate::new(200).set_body_json(json!({
                    "status": true,
                    "message": "ok",
                    "customer": {
                        "id": 1,
                        "email": "a@example.com",
                        "name": null,
                        "phone": null,
                        "notes": null,
                        "total_spent": 0.0,
                        "transaction_count": 0,
                        "last_transaction_at": null,
                        "created_at": "2026-07-12T10:00:00Z"
                    }
                }))
            } else {
                ResponseTemplate::new(400)
                    .set_body_json(json!({"status": false, "message": "missing idempotency key"}))
            }
        })
        .expect(1)
        .mount(&server)
        .await;

    let client = asher::Client::builder()
        .api_key("sk_test_123")
        .base_url(server.uri())
        .build()
        .unwrap();

    let customer = client
        .customers()
        .create(asher::resources::CreateCustomerParams::new("a@example.com"))
        .await
        .expect("should auto-generate an idempotency key");
    assert_eq!(customer.email, "a@example.com");
}
