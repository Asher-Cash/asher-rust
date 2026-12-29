use asher::{PaymentEventData, Transaction};
use serde_json::json;

fn transaction() -> serde_json::Value {
    json!({
        "id": 1, "status": "COMPLETED", "tx_hash": null, "amount": 1.5,
        "asset_id": null, "network": null, "invoice_id": null, "amount_usd": 1.5,
        "fee_amount": 0.02, "customer_id": null, "local_amount": 2000.0,
        "fee_currency": "USDT", "asset_symbol": "USDT", "asset_network": null,
        "customer_email": null, "payment_link_id": 7, "local_currency": "NGN",
        "sender_address": null, "receiver_address": null,
        "created_at": "2026-12-25T10:00:00Z"
    })
}

fn fees() -> serde_json::Value {
    json!({
        "fee_bearer": "merchant", "base_amount": 2000.0, "platform_fee": 30.0,
        "vat_amount": 2.25, "vat_percent": 7.5, "processing_fee": 0.0,
        "total_charged": 2000.0, "merchant_settlement": 1967.75
    })
}

#[test]
fn transaction_reads_fees_and_conversion() {
    let mut body = transaction();
    body["received_amount"] = json!(1.6);
    body["conversion_rate"] = json!(1460.0);
    body["conversion_ngn"] = json!(2190.0);
    body["fees"] = fees();
    let tx: Transaction = serde_json::from_value(body).unwrap();
    assert_eq!(tx.received_amount, Some(1.6));
    assert_eq!(tx.conversion_ngn, Some(2190.0));
    assert_eq!(tx.fees.unwrap().merchant_settlement, 1967.75);
}

#[test]
fn older_transaction_has_no_fees() {
    let tx: Transaction = serde_json::from_value(transaction()).unwrap();
    assert!(tx.fees.is_none());
    assert!(tx.received_amount.is_none());
}

#[test]
fn payment_event_reads_fees() {
    let data: PaymentEventData = serde_json::from_value(json!({
        "transaction_id": 1, "status": "COMPLETED", "amount": 1.5,
        "received_amount": 1.6, "surplus_amount": 0.1, "amount_usd": 1.5,
        "local_amount": 2000.0, "local_currency": "NGN", "asset_symbol": "USDT",
        "network": "TRC20", "tx_hash": null, "customer_email": null,
        "payment_link_id": 7, "invoice_id": null, "invoice_number": null,
        "created_at": "2026-12-25T10:00:00Z", "fees": fees()
    }))
    .unwrap();
    assert_eq!(data.surplus_amount, Some(0.1));
    assert_eq!(data.fees.unwrap().fee_bearer, "merchant");
}
