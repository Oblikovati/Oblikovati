// SPDX-License-Identifier: GPL-2.0-only

use super::*;
use oblikovati_api::types::{
    DIMENSION_DISPLAY_EXPRESSION, DIMENSION_DISPLAY_NAME, DIMENSION_DISPLAY_PRECISE_VALUE,
    DIMENSION_DISPLAY_TOLERANCE, DIMENSION_DISPLAY_VALUE, DimensionDisplayType,
};

/// Document presentation/defaulting preferences; this is not a wire or storage encoding.
#[derive(Clone, Debug, PartialEq)]
pub struct CollectionSettings {
    pub linear_standard_tolerance: String,
    pub angular_standard_tolerance: String,
    pub use_standard_tolerances: bool,
    pub export_standard_tolerances: bool,
    pub linear_dimension_precision: i64,
    pub angular_dimension_precision: i64,
    pub dimension_display_type: DimensionDisplayType,
    pub display_parameter_as_expression: bool,
}

impl Default for CollectionSettings {
    fn default() -> Self {
        Self {
            linear_standard_tolerance: String::new(),
            angular_standard_tolerance: String::new(),
            use_standard_tolerances: false,
            export_standard_tolerances: false,
            linear_dimension_precision: 3,
            angular_dimension_precision: 2,
            dimension_display_type: DIMENSION_DISPLAY_VALUE,
            display_parameter_as_expression: false,
        }
    }
}

impl<Id: Copy + Ord + Debug> ParameterCollection<Id> {
    /// Read document settings; for example `parameters.settings().linear_dimension_precision`.
    pub fn settings(&self) -> &CollectionSettings {
        &self.settings
    }

    /// Replace validated settings atomically; for example `parameters.set_settings(settings)`.
    /// Standard-tolerance strings remain metadata; this edit does not apply tolerance bands.
    pub fn set_settings(&mut self, settings: CollectionSettings) -> Result<(), ParameterError<Id>> {
        validate_precision(settings.linear_dimension_precision)?;
        validate_precision(settings.angular_dimension_precision)?;
        validate_display_mode(settings.dimension_display_type)?;
        self.settings = settings;
        Ok(())
    }
}

fn validate_precision<Id>(precision: i64) -> Result<(), ParameterError<Id>> {
    // #3582: move the Go router's 0–8 rule to the collection so every caller shares it.
    if !(0..=8).contains(&precision) {
        return Err(ParameterError::Settings {
            found: precision.to_string(),
            expected: "linear and angular precision in 0..=8",
        });
    }
    Ok(())
}

/// One row in a document's Linear or Angular standard-tolerance table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StandardToleranceRow {
    pub precision: i64,
    pub tolerance: String,
}

/// Format precision digits as a standard-tolerance label (e.g. `3 -> "0.123"`).
pub fn precision_label(precision: i64) -> String {
    match precision {
        0 => "0".into(),
        1..=8 => {
            let frac: String = (1..=precision as u8)
                .map(|d| char::from(b'0' + d))
                .collect();
            format!("0.{frac}")
        }
        _ => "0.123".into(),
    }
}

/// Parse a precision label (`"0"`, `"0.1"`, `"0.12"`, `"0.123"`, ...) into digits `0..=8`.
pub fn parse_precision_label(label: &str) -> Option<i64> {
    let trimmed = label.trim();
    if trimmed == "0" {
        return Some(0);
    }
    if let Some(frac) = trimmed.strip_prefix("0.")
        && (1..=8).contains(&frac.len())
        && frac.bytes().all(|b| b.is_ascii_digit())
    {
        return Some(frac.len() as i64);
    }
    trimmed.parse::<i64>().ok().filter(|p| (0..=8).contains(p))
}

/// Parse semicolon-delimited `precision=tolerance` rows from a standard-tolerance string.
pub fn parse_standard_tolerance_rows(raw: &str) -> Vec<StandardToleranceRow> {
    raw.split(';')
        .filter_map(|entry| {
            let (left, right) = entry.trim().split_once('=')?;
            let precision = parse_precision_label(left)?;
            let tolerance = right.trim();
            if tolerance.is_empty() {
                return None;
            }
            Some(StandardToleranceRow {
                precision,
                tolerance: tolerance.to_owned(),
            })
        })
        .collect()
}

/// Serialize standard-tolerance rows back into the persisted settings string.
pub fn format_standard_tolerance_rows(rows: &[StandardToleranceRow]) -> String {
    rows.iter()
        .filter(|row| (0..=8).contains(&row.precision) && !row.tolerance.trim().is_empty())
        .map(|row| {
            format!(
                "{}={}",
                precision_label(row.precision),
                row.tolerance.trim()
            )
        })
        .collect::<Vec<_>>()
        .join(";")
}

/// Look up the standard tolerance string matching `precision` digits.
pub fn standard_tolerance_for_precision(raw: &str, precision: i64) -> Option<String> {
    parse_standard_tolerance_rows(raw)
        .into_iter()
        .find(|row| row.precision == precision)
        .map(|row| row.tolerance)
}

fn validate_display_mode<Id>(mode: DimensionDisplayType) -> Result<(), ParameterError<Id>> {
    if !matches!(
        mode,
        DIMENSION_DISPLAY_VALUE
            | DIMENSION_DISPLAY_NAME
            | DIMENSION_DISPLAY_EXPRESSION
            | DIMENSION_DISPLAY_TOLERANCE
            | DIMENSION_DISPLAY_PRECISE_VALUE
    ) {
        return Err(ParameterError::Settings {
            found: format!("{:?}", mode),
            expected: "Value, Name, Expression, Tolerance, or PreciseValue dimension display",
        });
    }
    Ok(())
}
