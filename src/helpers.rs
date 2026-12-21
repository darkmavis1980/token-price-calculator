pub fn convert_float_to_string(val: f64, precision: usize) -> String {
    format!("{:.prec$}", val, prec = precision)
}

/// USD amount with 2 decimals, or 6 when a non-zero amount would otherwise print as 0.00.
pub fn format_usd(val: f64) -> String {
    if val != 0.0 && val.abs() < 0.01 {
        convert_float_to_string(val, 6)
    } else {
        convert_float_to_string(val, 2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_convert_float_to_string() {
        assert_eq!(convert_float_to_string(3.14159, 2), "3.14");
        assert_eq!(convert_float_to_string(3.14159, 4), "3.1416");
        assert_eq!(convert_float_to_string(3.0, 2), "3.00");
        assert_eq!(convert_float_to_string(0.123456, 3), "0.123");
        assert_eq!(convert_float_to_string(1.0, 0), "1");
    }

    #[test]
    fn test_convert_float_to_string_zero() {
        assert_eq!(convert_float_to_string(0.0, 2), "0.00");
    }

    #[test]
    fn test_convert_float_to_string_negative() {
        assert_eq!(convert_float_to_string(-3.14159, 2), "-3.14");
    }

    #[test]
    fn test_format_usd() {
        assert_eq!(format_usd(14.0), "14.00");
        assert_eq!(format_usd(0.0), "0.00");
        assert_eq!(format_usd(0.0005), "0.000500");
        assert_eq!(format_usd(0.01), "0.01");
    }
}
