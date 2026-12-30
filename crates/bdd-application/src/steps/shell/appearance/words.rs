// SPDX-License-Identifier: GPL-2.0-only
//! The names and the values in the text of a step.

const MILLIMETERS_PER_INCH: f64 = 25.4;
/// The windows show two decimals.
const SHOWN_DECIMALS_MM: f64 = 0.0051;

/// "A, B and C" as three names.
pub(super) fn names(text: &str) -> Vec<&str> {
    let parts = text.split(", ").flat_map(|part| part.split(" and "));
    parts.map(str::trim).filter(|it| !it.is_empty()).collect()
}

/// The text between two marks; example: `between("I expand Tint", "expand ", "")`.
pub(super) fn between<'a>(text: &'a str, before: &str, after: &str) -> &'a str {
    let (_, rest) = text
        .split_once(before)
        .unwrap_or_else(|| panic!("step {text:?}: expected {before:?} in it"));
    if after.is_empty() {
        return rest;
    }
    rest.split_once(after).map_or(rest, |(found, _)| found)
}

/// The number at the start of a text, such as "30" in "30 mm".
pub(super) fn number(text: &str) -> Option<f64> {
    let part = |c: char| c.is_ascii_digit() || "+-.".contains(c);
    let end = text.find(|c| !part(c)).unwrap_or(text.len());
    text[..end].parse().ok()
}

/// True when a control that shows `shown` has the value `wanted` of the step.
pub(super) fn is_value(shown: &str, wanted: &str) -> bool {
    let (Some(now), Some(value)) = (number(shown), number(wanted)) else {
        return shown == wanted;
    };
    if wanted.contains("inch") {
        return (now - value * MILLIMETERS_PER_INCH).abs() < SHOWN_DECIMALS_MM;
    }
    let decimals = wanted.split_once('.').map_or(0, |(_, part)| part.len());
    format!("{now:.decimals$}") == format!("{value:.decimals$}")
}
