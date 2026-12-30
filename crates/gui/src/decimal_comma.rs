// SPDX-License-Identifier: GPL-2.0-only
//! Numbers of dimensions with a decimal comma, for a user who chose it in the options (#4430).
//!
//! The document and the API always have a decimal point. Only the texts in the window change.

/// The text for the window: `max(1.5, 2)` becomes `max(1,5; 2)`.
///
/// # Example
/// ```
/// assert_eq!(oblikovati_gui::with_decimal_comma("12.000 mm"), "12,000 mm");
/// ```
pub fn with_decimal_comma(text: &str) -> String {
    swapped(&text.replace(',', ";"), '.', ',')
}

/// The text for the document. A comma without a digit after it stays, thus the parser refuses it.
pub(crate) fn with_decimal_point(text: &str) -> String {
    swapped(text, ',', '.').replace(';', ",")
}

/// Change `from` to `to` before each digit; a point before a name belongs to the name.
fn swapped(text: &str, from: char, to: char) -> String {
    let next = text.chars().skip(1).map(Some).chain([None]);
    let pairs = text.chars().zip(next);
    let is_decimal = |next: Option<char>| next.is_some_and(|c| c.is_ascii_digit());
    let changed = pairs.map(|(c, next)| if c == from && is_decimal(next) { to } else { c });
    changed.collect()
}

#[cfg(test)]
mod tests {
    use super::{with_decimal_comma, with_decimal_point};

    #[test]
    fn the_window_text_goes_back_to_the_text_of_the_document() {
        let texts = [
            ("12.000 mm", "12,000 mm"),
            ("d17 = 127.910725 deg", "d17 = 127,910725 deg"),
            ("max(1.5 mm, 2 mm) + .5 mm", "max(1,5 mm; 2 mm) + ,5 mm"),
            ("Part1.width / 2", "Part1.width / 2"),
            ("30 +0.2 / -0.1", "30 +0,2 / -0,1"),
        ];
        for (document, window) in texts {
            assert_eq!(with_decimal_comma(document), window);
            assert_eq!(with_decimal_point(window), document);
        }
    }

    #[test]
    fn a_point_that_the_user_types_is_still_a_decimal_point() {
        assert_eq!(with_decimal_point("7.5 mm"), "7.5 mm");
        assert_eq!(with_decimal_point("7, mm"), "7, mm");
    }
}
