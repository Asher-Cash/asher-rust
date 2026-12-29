# asher

Official Rust SDK for the [Asher](https://asher.cash) API — a crypto-to-fiat
payment processor for African businesses. Merchants get paid in stablecoins
and settle to local currency; Asher's public API lets you create payment
links and invoices, look up transactions and customers, and verify webhook
deliveries, all from your own backend.

This crate is async-first, built on [`reqwest`](https://docs.rs/reqwest)
(with `rustls-tls`, so no system OpenSSL dependency) and
[`tokio`](https://docs.rs/tokio) — the same stack most `axum`/`actix`
Rust servers already run.

## Install

Install from GitHub. In `Cargo.toml`:

```toml
[dependencies]
asher = { git = "https://github.com/Asher-Cash/asher-rust.git" }
tokio = { version = "1", features = ["full"] }
```

## Quickstart

```rust,no_run
use asher::resources::CreatePaymentLinkParams;

#[tokio::main]
async fn main() -> Result<(), asher::Error> {
    let client = asher::Client::new("sk_test_123");

    let link = client
        .payment_links()
        .create(
            CreatePaymentLinkParams::new("Consulting invoice")
                .amount(150.0)
                .currency("USD")
                .description("1hr consulting call"),
        )
        .await?;

    println!("share this with your customer: https://pay.asher.cash/{}", link.slug);
    Ok(())
}
```

### Custom client options

```rust,no_run
use std::time::Duration;

let client = asher::Client::builder()
    .api_key("sk_test_123")
    .base_url("https://api.asher.cash") // override for staging/local testing
    .max_retries(2)                     // default: 2 (3 attempts total)
    .timeout(Duration::from_secs(30))   // default: 30s
    .build()
    .expect("valid client configuration");
```

`Client` is cheap to clone (it's an `Arc` internally), so you can store it in
your app state (e.g. an `axum` `Extension`/`State`) and share it across
request handlers without wrapping it in another `Arc`.

## Resources

Every resource is reached off `Client`. All methods are `async fn` returning
`Result<T, asher::Error>`.

| Resource | Method | HTTP | Scope required |
|---|---|---|---|
| `client.payment_links()` | `.list(params)` | `GET /v1/payment-links` | `payment_links:read` |
| | `.create(params)` | `POST /v1/payment-links` | `payment_links:write` |
| | `.update(id, params)` | `PUT /v1/payment-links/{id}` | `payment_links:write` |
| | `.deactivate(id)` | `PUT /v1/payment-links/{id}/deactivate` | `payment_links:write` |
| | `.list_auto_paging(params)` | (paginated `GET`) | `payment_links:read` |
| `client.invoices()` | `.list(params)` | `GET /v1/invoices` | `invoices:read` |
| | `.create(params)` | `POST /v1/invoices` | `invoices:write` |
| | `.update(id, params)` | `PUT /v1/invoices/{id}` | `invoices:write` |
| | `.send(id, idempotency_key)` | `POST /v1/invoices/{id}/send` | `invoices:write` |
| | `.list_auto_paging(params)` | (paginated `GET`) | `invoices:read` |
| `client.transactions()` | `.list(params)` | `GET /v1/transactions` | `transactions:read` |
| | `.export(filters)` | `GET /v1/transactions/export` (raw CSV `Vec<u8>`) | `transactions:read` |
| | `.list_auto_paging(params)` | (paginated `GET`) | `transactions:read` |
| `client.customers()` | `.list(params)` | `GET /v1/customers` | `customers:read` |
| | `.create(params)` | `POST /v1/customers` | `customers:write` |
| | `.update(id, params)` | `PUT /v1/customers/{id}` | `customers:write` |
| | `.list_auto_paging(params)` | (paginated `GET`) | `customers:read` |

`payment_links().update` and `customers().update` replace the record: any field you leave out is
cleared, so pass the current value of everything you want to keep. The one exception
is a payment link's `product_id`, which stays as it is when you leave it out (`0` goes
back to your default product). A link's amount, asset and currency can't be changed
after it is created.

```rust,ignore
let mut params = UpdateCustomerParams::new(customer.email).phone("+2348012345678");
params.name = customer.name;
params.notes = customer.notes;
client.customers().update(customer.id, params).await?;
```

`list()` returns `asher::ListResponse<T> { data: Vec<T>, total: u64 }` for
one page. Scopes are granted per API key in the Asher dashboard — a request
to a route the key isn't scoped for returns `Error::Permission`.

### Auto-pagination

Every `list()` has a `list_auto_paging()` counterpart that returns an
`impl Stream<Item = Result<T, asher::Error>>`, transparently walking pages
until an empty page comes back. Pull items off it with
[`futures::StreamExt`](https://docs.rs/futures)/`futures-util`:

```rust,no_run
use asher::resources::ListInvoicesParams;
use futures_util::StreamExt;

# async fn example(client: asher::Client) -> Result<(), asher::Error> {
let stream = client.invoices().list_auto_paging(ListInvoicesParams::new().status("SENT"));
let mut stream = std::pin::pin!(stream);

while let Some(invoice) = stream.next().await {
    let invoice = invoice?;
    println!("{}: {}", invoice.invoice_number, invoice.amount);
}
# Ok(())
# }
```

(Add `futures-util = "0.3"` to your own `Cargo.toml` for `StreamExt`.)

## Idempotency

Every mutating (`POST`) method — `payment_links().create()`,
`invoices().create()`, `invoices().send()`, `customers().create()` — sends
an `Idempotency-Key` header. The SDK auto-generates a UUID v4 for you on
every call; Asher caches the first response for a given key for 24h and
replays it verbatim on retry, so it's always safe to let the SDK retry a
POST automatically.

To supply your own key (e.g. one derived from your own order ID, so retries
across process restarts stay idempotent too), set it on the params:

```rust,no_run
use asher::resources::CreateCustomerParams;

# async fn example(client: asher::Client, order_id: &str) -> Result<(), asher::Error> {
let params = CreateCustomerParams::new("buyer@example.com")
    .idempotency_key(format!("customer-for-order-{order_id}"));
client.customers().create(params).await?;
# Ok(())
# }
```

## Retries

The client automatically retries:

- network/connection errors (no response received),
- `429` (rate limited),
- `500` / `502` / `503` / `504`.

Other non-2xx responses (e.g. `400`, `401`, `403`, `404`, `422`) are never
retried — they're returned immediately as the corresponding `Error` variant.

Backoff is exponential with full jitter: starting around 0.5s, doubling each
attempt, capped around 8s, using `tokio::time::sleep` for the delay. On
`429`, the server's `retry_after` value (from the response body) is
preferred over the computed backoff when present. `max_retries` defaults to
`2` (3 attempts total) and is configurable via `Client::builder().max_retries(n)`.

## Errors

```rust,no_run
# async fn example(client: asher::Client) {
match client.payment_links().deactivate(123).await {
    Ok(()) => {}
    Err(asher::Error::Authentication { message, .. }) => eprintln!("bad api key: {message}"),
    Err(asher::Error::Permission { message, .. }) => eprintln!("missing scope: {message}"),
    Err(asher::Error::NotFound { .. }) => eprintln!("no such payment link"),
    Err(asher::Error::InvalidRequest { message, .. }) => eprintln!("bad request: {message}"),
    Err(asher::Error::RateLimit { retry_after, .. }) => eprintln!("rate limited, retry_after={retry_after:?}"),
    Err(asher::Error::Api { status, message, .. }) => eprintln!("api error {status}: {message}"),
    Err(asher::Error::Connection(e)) => eprintln!("network error: {e}"),
}
# }
```

Every HTTP-level variant carries `status: u16`, `message: String` (the
server's message), and `body: Option<serde_json::Value>` (the full parsed
response body, in case you need a field the SDK doesn't model yet).

## Webhook verification

`asher::webhook::construct_event` is a standalone function — it doesn't need
a `Client`. Use it to verify that an inbound webhook POST really came from
Asher before trusting its contents, and to get back a typed `Event`.

**Important**: verification needs the *raw* request body bytes, computed
before any JSON deserialization — re-serializing and re-signing would
produce a different signature than the one Asher sent. In `axum`, that means
your webhook handler must take `body: axum::body::Bytes` (or read the body
manually with `axum::body::to_bytes`), **not** an auto-deserializing
`Json<T>` extractor.

```rust,no_run
use axum::{
    body::Bytes,
    extract::State,
    http::{HeaderMap, StatusCode},
    routing::post,
    Router,
};
use std::time::Duration;

#[derive(Clone)]
struct AppState {
    webhook_secret: String,
}

async fn asher_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes, // <-- raw bytes, not Json<T>
) -> StatusCode {
    let Some(sig_header) = headers.get("Asher-Signature").and_then(|v| v.to_str().ok()) else {
        return StatusCode::BAD_REQUEST;
    };

    let event = match asher::webhook::construct_event(
        &body,
        sig_header,
        &state.webhook_secret,
        Duration::from_secs(300), // or asher::webhook::DEFAULT_TOLERANCE
    ) {
        Ok(event) => event,
        Err(err) => {
            eprintln!("webhook signature verification failed: {err}");
            return StatusCode::BAD_REQUEST;
        }
    };

    match event.event_type.as_str() {
        "payment.succeeded" => {
            if let Ok(data) = event.payment_data() {
                println!("payment {} succeeded for {:.2}", data.transaction_id, data.amount);
            }
        }
        "invoice.paid" => { /* ... */ }
        "ping" => println!("received test ping"),
        other => eprintln!("unhandled event type: {other}"),
    }

    StatusCode::OK
}

fn router(state: AppState) -> Router {
    Router::new()
        .route("/webhooks/asher", post(asher_webhook))
        .with_state(state)
}
```

`SignatureVerificationError` distinguishes *why* verification failed, so you
can log/alert differently for a malformed header versus a stale/replayed
delivery:

```rust,no_run
use asher::SignatureVerificationError as SigError;
# fn handle(err: SigError) {
match err {
    SigError::MalformedHeader(reason) => { /* header wasn't `t=...,v1=...` */ }
    SigError::SignatureMismatch => { /* body doesn't match the signature */ }
    SigError::TimestampOutsideTolerance { .. } => { /* possibly replayed */ }
    SigError::InvalidPayload(reason) => { /* body wasn't valid JSON */ }
}
# }
```

## MSRV

This crate targets Rust 1.75+ (stable). No nightly features are used.

## License

MIT
