use asher::resources::{UpdateCustomerParams, UpdatePaymentLinkParams};
use serde_json::{json, Value};
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

/// Answers every request with `body`.
async fn api(body: Value) -> (MockServer, asher::Client) {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .mount(&server)
        .await;
    let client = asher::Client::builder()
        .api_key("sk_test_x")
        .base_url(server.uri())
        .build()
        .unwrap();
    (server, client)
}

async fn only_request(server: &MockServer) -> Request {
    let mut requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1);
    requests.remove(0)
}

#[tokio::test]
async fn customer_update_sends_only_given_fields() {
    let (server, client) = api(json!({
        "status": true, "message": "ok",
        "customer": {
            "id": 7, "email": "ada@example.com", "total_spent": 0, "transaction_count": 0,
            "created_at": "2026-01-01T00:00:00Z"
        }
    }))
    .await;

    let params = UpdateCustomerParams::new("ada@example.com").phone("+2348012345678");
    let customer = client.customers().update(7, params).await.unwrap();

    assert_eq!(customer.id, 7);
    let request = only_request(&server).await;
    assert_eq!(request.method.as_str(), "PUT");
    assert_eq!(request.url.path(), "/v1/customers/7");
    assert!(!request.headers.contains_key("idempotency-key"));
    assert_eq!(
        request.body_json::<Value>().unwrap(),
        json!({"email": "ada@example.com", "phone": "+2348012345678"})
    );
}

#[tokio::test]
async fn payment_link_update_sends_only_given_fields() {
    let (server, client) = api(json!({
        "status": true, "message": "ok",
        "payment_link": {
            "id": 9, "title": "Hoodie", "slug": "s", "currency": "NGN", "payment_count": 0,
            "is_active": true, "is_fixed_amount": true, "is_single_use": false,
            "is_recurring": false, "source": "dashboard", "total_collected": 0,
            "created_at": "2026-01-01T00:00:00Z"
        }
    }))
    .await;

    let params = UpdatePaymentLinkParams::new("Hoodie").product_id(0);
    let link = client.payment_links().update(9, params).await.unwrap();

    assert_eq!(link.id, 9);
    let request = only_request(&server).await;
    assert_eq!(request.method.as_str(), "PUT");
    assert_eq!(request.url.path(), "/v1/payment-links/9");
    assert!(!request.headers.contains_key("idempotency-key"));
    assert_eq!(
        request.body_json::<Value>().unwrap(),
        json!({"title": "Hoodie", "product_id": 0})
    );
}
