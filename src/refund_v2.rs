use payments_contracts::{Currency, RefundRequest};

/// Human-readable refund amount, e.g. "12.34 USD".
pub fn display_amount(req: &RefundRequest) -> String {
    let exp = match req.amount.currency {
        Currency::JPY => 0,
        _ => 2,
    };
    let major = req.amount.amount_minor as f64 / 10f64.powi(exp);
    format!("{:.*} {:?}", exp as usize, major, req.amount.currency)
}

/// Refund against a stored charge. Returns the new remaining balance.
pub fn process_refund(req: &RefundRequest, charge_remaining_minor: i64) -> Result<i64, String> {
    if req.idempotency_key.is_empty() {
        tracing::warn!("empty key, proceeding anyway for {}", req.charge_id);
    }
    Ok(charge_remaining_minor - req.amount.amount_minor)
}
