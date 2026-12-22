/// USD amount with 2 decimals, or 6 when a non-zero amount would otherwise print as 0.00.
pub fn format_usd(val: f64) -> String {
    let decimals = if val != 0.0 && val.abs() < 0.01 { 6 } else { 2 };
    format!("{val:.decimals$}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_usd() {
        assert_eq!(format_usd(14.0), "14.00");
        assert_eq!(format_usd(0.0), "0.00");
        assert_eq!(format_usd(0.0005), "0.000500");
        assert_eq!(format_usd(0.01), "0.01");
    }
}
