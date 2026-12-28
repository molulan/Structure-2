//! Weights as typed and shown, in kg. They are stored in grams.

/// Shown for text that `has_weight_error`.
pub const WEIGHT_ERROR: &str = "Enter a weight or leave it empty.";

/// Whether `text` is at most `max` digits.
pub fn is_digits(text: &str, max: usize) -> bool {
    text.len() <= max && text.bytes().all(|byte| byte.is_ascii_digit())
}

/// Whether `text` could be typed as a weight, also when it is not a valid
/// weight yet.
pub fn accepts_weight(text: &str) -> bool {
    match text.split_once([',', '.']) {
        Some((whole, decimals)) => is_digits(whole, 3) && is_digits(decimals, 2),
        None => is_digits(text, 3),
    }
}

/// Only a decimal sign is an error. No weight at all is not.
pub fn has_weight_error(text: &str) -> bool {
    !text.is_empty() && parse_grams(text).is_none()
}

/// `None` without digits. Only for text that `accepts_weight`.
pub fn parse_grams(text: &str) -> Option<u32> {
    let (whole, decimals) = text.split_once([',', '.']).unwrap_or((text, ""));
    if whole.is_empty() && decimals.is_empty() {
        return None;
    }
    let whole: u32 = format!("0{whole}").parse().ok()?;
    let hundredths: u32 = format!("{decimals:0<2}").parse().ok()?;
    Some(whole * 1000 + hundredths * 10)
}

/// Without trailing zeros: 22500 grams is "22.5".
pub fn kg(grams: u32) -> String {
    let (whole, rest) = (grams / 1000, grams % 1000);
    if rest == 0 {
        return whole.to_string();
    }
    let text = format!("{whole}.{rest:03}");
    text.trim_end_matches('0').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_up_to_three_digits_and_two_decimals() {
        for text in ["", "0", "999", "999.99", "22,5", ",5", ".", "5."] {
            assert!(accepts_weight(text), "{text}");
        }
        for text in [
            "1000", "1.234", "1.2.3", "1,2,3", "-1", "+1", "1e2", "a", " ",
        ] {
            assert!(!accepts_weight(text), "{text}");
        }
    }

    #[test]
    fn reads_comma_and_period_and_marks_only_a_decimal_sign() {
        let cases = [
            ("22,5", 22_500),
            (".05", 50),
            ("5.", 5_000),
            ("0", 0),
            ("999.99", 999_990),
        ];
        for (text, grams) in cases {
            assert_eq!(parse_grams(text), Some(grams));
            assert!(!has_weight_error(text));
        }
        assert!(has_weight_error(","));
        assert!(has_weight_error("."));
        assert!(!has_weight_error(""));
        assert_eq!(parse_grams(""), None);
    }

    #[test]
    fn writes_weights_without_trailing_zeros() {
        let cases = [
            (0, "0"),
            (100_000, "100"),
            (22_500, "22.5"),
            (1_050, "1.05"),
            (999_990, "999.99"),
        ];
        for (grams, text) in cases {
            assert_eq!(kg(grams), text);
        }
    }
}
