// SPDX-License-Identifier: GPL-2.0-only
//! Count and spacing expression parsing, validation, and formatting for Rectangular Pattern.

/// Parsed count input (supports integers, fractions like `2.5` or `2,5`, and `ul` suffix).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ParsedCount {
    pub value: f64,
    pub integer: u32,
    pub is_fractional: bool,
}

/// Parse a count expression; returns `None` if unparseable or `<= 0` (out of range).
pub(crate) fn parse_count(text: &str) -> Option<ParsedCount> {
    let trimmed = text.trim();
    let stripped = trimmed
        .strip_suffix("ul")
        .or_else(|| trimmed.strip_suffix("UL"))
        .unwrap_or(trimmed)
        .trim();
    if stripped.is_empty() {
        return None;
    }
    let normalized = stripped.replace(',', ".");
    let value: f64 = normalized.parse().ok()?;
    if !value.is_finite() || value <= 0.0 {
        return None;
    }
    let rounded = value.round().max(1.0);
    if rounded > u32::MAX as f64 {
        return None;
    }
    let integer = rounded as u32;
    let is_fractional = (value - value.round()).abs() > 1e-9;
    Some(ParsedCount {
        value,
        integer,
        is_fractional,
    })
}

/// Check whether a spacing text is visibly out of range (empty, zero, or negative numeric literal).
/// Named parameter expressions like `"width"` are treated as potentially valid for model evaluation.
pub(crate) fn spacing_is_valid(text: &str) -> bool {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return false;
    }
    if let Some(value) = parse_numeric_length_prefix(trimmed) {
        return value.is_finite() && value > 0.0;
    }
    true
}

/// Parse a numeric length literal (e.g. `"10"`, `"10 mm"`, `"-10"`, `"0"`, `"10,000 mm"`).
/// Returns `None` if it is a symbolic expression like `"width"`.
pub(crate) fn parse_numeric_length_prefix(text: &str) -> Option<f64> {
    let trimmed = text.trim();
    let num_part = trimmed
        .strip_suffix("mm")
        .or_else(|| trimmed.strip_suffix("cm"))
        .or_else(|| trimmed.strip_suffix("in"))
        .or_else(|| trimmed.strip_suffix('m'))
        .unwrap_or(trimmed)
        .trim();
    if num_part.is_empty() {
        return None;
    }
    let normalized = num_part.replace(',', ".");
    normalized.parse::<f64>().ok()
}

/// Normalize spacing input for model evaluation (adds `" mm"` when a bare positive number is typed).
pub(crate) fn normalize_spacing_expression(text: &str) -> String {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let normalized = trimmed.replace(',', ".");
    if normalized.parse::<f64>().is_ok() {
        format!("{normalized} mm")
    } else {
        normalized
    }
}

/// Format a saved count for editor display (`"4 ul"` or `"2,5 ul"`).
pub(crate) fn format_count(count: u32, fractional: Option<f64>) -> String {
    if let Some(value) = fractional
        && (value - value.round()).abs() > 1e-9
    {
        let raw = format!("{value}");
        return format!("{} ul", raw.replace('.', ","));
    }
    format!("{count} ul")
}

/// Format a saved spacing expression for editor display (`"10.000 mm"` when plain mm).
pub(crate) fn format_spacing(source: &str) -> String {
    let trimmed = source.trim();
    if let Some(num) = trimmed.strip_suffix("mm").map(str::trim)
        && let Ok(val) = num.replace(',', ".").parse::<f64>()
    {
        return format!("{val:.3} mm");
    }
    trimmed.to_owned()
}
