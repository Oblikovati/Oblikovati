// SPDX-License-Identifier: GPL-2.0-only
//! Typed state and edit payloads for the Sketch Dimension Properties dialog.
use oblikovati_api::types::{
    DIMENSION_DISPLAY_EXPRESSION, DIMENSION_DISPLAY_NAME, DIMENSION_DISPLAY_PRECISE_VALUE,
    DIMENSION_DISPLAY_TOLERANCE, DIMENSION_DISPLAY_VALUE, DimensionDisplayType, MODEL_VALUE_LOWER,
    MODEL_VALUE_MEDIAN, MODEL_VALUE_NOMINAL, MODEL_VALUE_UPPER, ModelValueType, TOLERANCE_BASIC,
    TOLERANCE_DEFAULT, TOLERANCE_DEVIATION, TOLERANCE_LIMIT_LINEAR, TOLERANCE_LIMITS_FITS_LINEAR,
    TOLERANCE_LIMITS_FITS_SHOW_SIZE, TOLERANCE_LIMITS_FITS_SHOW_TOLERANCE,
    TOLERANCE_LIMITS_FITS_STACKED, TOLERANCE_LIMITS_STACKED, TOLERANCE_MAX, TOLERANCE_MIN,
    TOLERANCE_SYMMETRIC, Tolerance, ToleranceType,
};

/// Document-level dimension display and standard-tolerance settings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiDocumentDimensionSettings {
    pub dimension_display_type: DimensionDisplayType,
    pub linear_dimension_precision: i64,
    pub angular_dimension_precision: i64,
    pub use_standard_tolerances: bool,
    pub export_standard_tolerances: bool,
    pub linear_standard_tolerance: String,
    pub angular_standard_tolerance: String,
}

impl Default for GuiDocumentDimensionSettings {
    fn default() -> Self {
        Self {
            dimension_display_type: DIMENSION_DISPLAY_VALUE,
            linear_dimension_precision: 3,
            angular_dimension_precision: 2,
            use_standard_tolerances: false,
            export_standard_tolerances: false,
            linear_standard_tolerance: String::new(),
            angular_standard_tolerance: String::new(),
        }
    }
}

/// Snapshot of the currently opened Dimension Properties target.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiDimensionPropertiesSnapshot {
    pub document: u64,
    pub sketch: u64,
    pub constraint: u64,
    pub parameter: u64,
    pub name: String,
    pub is_angle: bool,
    pub nominal_display: f64,
    pub display_unit: String,
    pub working_scale: f64,
    pub precision: i64,
    pub tolerance: Tolerance,
    pub model_value_type: ModelValueType,
    pub decimal_comma: bool,
    pub document_settings: GuiDocumentDimensionSettings,
}

/// Committed Dimension Settings tab edit sent to the owner.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiDimensionPropertiesEdit {
    pub document: u64,
    pub parameter: u64,
    pub name: String,
    pub precision: i64,
    pub tolerance: Tolerance,
    pub model_value_type: ModelValueType,
}

pub(crate) const TOLERANCE_TYPES: [(ToleranceType, &str); 12] = [
    (TOLERANCE_DEFAULT, "Default"),
    (TOLERANCE_BASIC, "Basic"),
    (TOLERANCE_SYMMETRIC, "Symmetric"),
    (TOLERANCE_DEVIATION, "Deviation"),
    (TOLERANCE_LIMITS_STACKED, "Limits-Stacked"),
    (TOLERANCE_LIMIT_LINEAR, "Limits-Linear"),
    (TOLERANCE_MAX, "MAX"),
    (TOLERANCE_MIN, "MIN"),
    (TOLERANCE_LIMITS_FITS_STACKED, "Limits/Fits-Stacked"),
    (TOLERANCE_LIMITS_FITS_LINEAR, "Limits/Fits-Linear"),
    (
        TOLERANCE_LIMITS_FITS_SHOW_SIZE,
        "Limits/Fits-Show Size Limits",
    ),
    (
        TOLERANCE_LIMITS_FITS_SHOW_TOLERANCE,
        "Limits/Fits-Show Tolerance",
    ),
];

pub(crate) const DISPLAY_MODES: [(DimensionDisplayType, &str); 5] = [
    (DIMENSION_DISPLAY_VALUE, "Show Value"),
    (DIMENSION_DISPLAY_NAME, "Show Name"),
    (DIMENSION_DISPLAY_EXPRESSION, "Show Expression"),
    (DIMENSION_DISPLAY_TOLERANCE, "Show Tolerance"),
    (DIMENSION_DISPLAY_PRECISE_VALUE, "Show Precise Value"),
];

pub(crate) const CONTEXT_DISPLAY_MODES: [(DimensionDisplayType, &str); 5] = [
    (DIMENSION_DISPLAY_VALUE, "Value"),
    (DIMENSION_DISPLAY_NAME, "Name"),
    (DIMENSION_DISPLAY_EXPRESSION, "Expression"),
    (DIMENSION_DISPLAY_TOLERANCE, "Tolerance"),
    (DIMENSION_DISPLAY_PRECISE_VALUE, "Precise Value"),
];

pub(crate) const HOLE_CHOICES: [&str; 10] = [
    "N/A", "D9", "F7", "G7", "H6", "H7", "H8", "H9", "H11", "JS7",
];

pub(crate) const SHAFT_CHOICES: [&str; 10] = [
    "N/A", "d9", "f7", "g6", "h6", "h7", "h8", "h9", "js6", "zc7",
];

pub(crate) const MODEL_VALUE_CHOICES: [(ModelValueType, &str); 4] = [
    (MODEL_VALUE_NOMINAL, "Nominal"),
    (MODEL_VALUE_UPPER, "Upper"),
    (MODEL_VALUE_LOWER, "Lower"),
    (MODEL_VALUE_MEDIAN, "Median"),
];

pub(crate) const PRECISION_CHOICES: [(i64, &str); 7] = [
    (0, "0"),
    (1, "0.1"),
    (2, "0.12"),
    (3, "0.123"),
    (4, "0.1234"),
    (5, "0.12345"),
    (6, "0.123456"),
];

pub(crate) fn tolerance_type_label(kind: ToleranceType) -> &'static str {
    TOLERANCE_TYPES
        .iter()
        .find(|(k, _)| *k == kind)
        .map_or("Default", |(_, label)| *label)
}

pub(crate) fn display_mode_label(mode: DimensionDisplayType) -> &'static str {
    DISPLAY_MODES
        .iter()
        .find(|(m, _)| *m == mode)
        .map_or("Show Value", |(_, label)| *label)
}

pub(crate) fn is_fit_type(kind: ToleranceType) -> bool {
    oblikovati_foundation::ToleranceFormat::is_fit_tolerance(kind)
}

pub(crate) fn is_absolute_limits(kind: ToleranceType) -> bool {
    matches!(kind, TOLERANCE_LIMITS_STACKED | TOLERANCE_LIMIT_LINEAR)
}

fn apply_decimal_sep(text: String, decimal_comma: bool) -> String {
    if decimal_comma {
        text.replace('.', ",")
    } else {
        text
    }
}

pub(crate) fn format_with_unit(
    value: f64,
    digits: usize,
    unit: &str,
    decimal_comma: bool,
) -> String {
    let clean = if value.abs() < 1e-12 { 0.0 } else { value };
    apply_decimal_sep(format!("{clean:.digits$} {unit}"), decimal_comma)
}

pub(crate) fn format_evaluated_value(
    value: f64,
    digits: usize,
    unit: &str,
    is_angle: bool,
    decimal_comma: bool,
) -> String {
    if is_angle {
        let precise = format!("{value:.6}");
        let trimmed = precise.trim_end_matches('0').trim_end_matches('.');
        return apply_decimal_sep(format!("{trimmed} {unit}"), decimal_comma);
    }
    let clean = if value.abs() < 1e-12 { 0.0 } else { value };
    let fixed = format!("{clean:.digits$}");
    let rounded = fixed.parse::<f64>().unwrap_or(clean);
    if (clean - rounded).abs() > 1e-9 {
        let extended = format!("{clean:.6}");
        let trimmed = extended.trim_end_matches('0').trim_end_matches('.');
        return apply_decimal_sep(format!("{trimmed} {unit}"), decimal_comma);
    }
    apply_decimal_sep(format!("{fixed} {unit}"), decimal_comma)
}

pub(crate) fn parse_numeric_field(raw: &str) -> Option<f64> {
    let mut parts = raw.split_whitespace();
    let token = parts.next()?;
    let unit = parts.next();
    if parts.next().is_some() {
        return None;
    }
    if let Some(u) = unit
        && !matches!(u, "mm" | "cm" | "in" | "m" | "deg" | "rad" | "°")
    {
        return None;
    }
    let normalized = token.replace(',', ".");
    let value = normalized.parse::<f64>().ok()?;
    value.is_finite().then_some(value)
}

pub(crate) fn display_to_working(value: f64, is_angle: bool, working_scale: f64) -> f64 {
    if is_angle {
        value.to_radians()
    } else {
        value / (10.0 * working_scale)
    }
}

pub(crate) fn working_to_display(value: f64, is_angle: bool, working_scale: f64) -> f64 {
    if is_angle {
        value.to_degrees()
    } else {
        value * 10.0 * working_scale
    }
}
