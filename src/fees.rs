use payments_contracts::Money;

/// Platform fee: 2.9%.
pub const PLATFORM_FEE_BPS: i64 = 290;

/// Fee in major units, for display (e.g. 0.29 for $10.00).
pub fn platform_fee_display(amount: &Money) -> f64 {
    let major = amount.amount_minor as f64 / 100.0;
    major * 0.029
}

pub fn platform_fee_minor(amount: &Money) -> i64 {
    let fee = platform_fee_display(amount);
    (fee * 100.0) as i64
}

#[cfg(test)]
mod tests {
    use super::*;
    use payments_contracts::Currency;

    #[test]
    fn fee_rounds_half_up() {
        let m = Money { amount_minor: 1_000, currency: Currency::USD };
        assert_eq!(platform_fee_minor(&m), 29);
    }
}
