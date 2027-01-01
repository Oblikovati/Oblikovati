// SPDX-License-Identifier: GPL-2.0-only
//! The numbers in the text of a captured panel and in the fields of the window (#4405).

/// The number of a text such as "0.1000 mm". A text with other words has none.
///
/// # Example
/// `assert_eq!(number("0.1000 mm"), Some(0.1));`
pub(super) fn number(text: &str) -> Option<f64> {
    let mut words = text.split_whitespace();
    let value = words.next()?.parse().ok()?;
    let has_unit = words
        .next()
        .is_none_or(|unit| ["mm", "deg", "cm", "%"].contains(&unit));
    (has_unit && words.next().is_none()).then_some(value)
}

/// The number of a field. The captured lengths are in mm, but a field can show another unit.
///
/// # Example
/// `assert_eq!(in_panel_units("2 cm"), Some(20.0));`
pub(super) fn in_panel_units(text: &str) -> Option<f64> {
    let mut words = text.split_whitespace();
    let value: f64 = words.next()?.parse().ok()?;
    let scale = match words.next() {
        Some("cm") => 10.0,
        Some("m") => 1000.0,
        _ => 1.0,
    };
    Some(value * scale)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_can_have_one_unit() {
        assert_eq!(number("0.1000 mm"), Some(0.1));
        assert_eq!(number("5 of 8"), None);
        assert_eq!(in_panel_units("2 cm"), Some(20.0));
        assert_eq!(in_panel_units("1 %"), Some(1.0));
    }
}
