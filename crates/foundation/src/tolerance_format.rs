// SPDX-License-Identifier: GPL-2.0-only
//! Pure ISO 286 fit resolution, precision labels, and standard-tolerance formatting (#4308).

use crate::fits::{FitBand, FitError, fit_band};
use oblikovati_api::types::{
    MODEL_VALUE_LOWER, MODEL_VALUE_MEDIAN, MODEL_VALUE_UPPER, ModelValueType, TOLERANCE_BASIC,
    TOLERANCE_DEFAULT, TOLERANCE_DEVIATION, TOLERANCE_LIMIT_LINEAR, TOLERANCE_LIMITS_FITS_LINEAR,
    TOLERANCE_LIMITS_FITS_SHOW_SIZE, TOLERANCE_LIMITS_FITS_SHOW_TOLERANCE,
    TOLERANCE_LIMITS_FITS_STACKED, TOLERANCE_LIMITS_STACKED, TOLERANCE_MAX, TOLERANCE_MIN,
    TOLERANCE_OVERRIDE, TOLERANCE_REFERENCE, TOLERANCE_SYMMETRIC, Tolerance, ToleranceType,
};

/// One row in a document's Linear or Angular standard-tolerance table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StandardToleranceRow {
    pub precision: i64,
    pub tolerance: String,
}

/// Namespace of pure tolerance formatting, precision-label, and ISO 286 fit helpers.
pub struct ToleranceFormat;

impl ToleranceFormat {
    /// Canonical wire spelling table for `ToleranceType`.
    pub const TOLERANCE_NAMES: [(&'static str, ToleranceType); 14] = [
        ("default", TOLERANCE_DEFAULT),
        ("override", TOLERANCE_OVERRIDE),
        ("symmetric", TOLERANCE_SYMMETRIC),
        ("deviation", TOLERANCE_DEVIATION),
        ("limitsStacked", TOLERANCE_LIMITS_STACKED),
        ("limitLinear", TOLERANCE_LIMIT_LINEAR),
        ("max", TOLERANCE_MAX),
        ("min", TOLERANCE_MIN),
        ("limitsFitsStacked", TOLERANCE_LIMITS_FITS_STACKED),
        ("limitsFitsLinear", TOLERANCE_LIMITS_FITS_LINEAR),
        ("limitsFitsShowSize", TOLERANCE_LIMITS_FITS_SHOW_SIZE),
        (
            "limitsFitsShowTolerance",
            TOLERANCE_LIMITS_FITS_SHOW_TOLERANCE,
        ),
        ("basic", TOLERANCE_BASIC),
        ("reference", TOLERANCE_REFERENCE),
    ];

    /// Resolve a supported ISO 286 fit band in millimetres.
    ///
    /// Example: `ToleranceFormat::fit_band(50.0, "H7")`
    pub fn fit_band(nominal_mm: f64, class: &str) -> Result<FitBand, FitError> {
        fit_band(nominal_mm, class)
    }

    /// Identify formats whose deviations come from ISO fit classes.
    ///
    /// Example: `assert!(ToleranceFormat::is_fit_tolerance(TOLERANCE_LIMITS_FITS_STACKED));`
    pub fn is_fit_tolerance(kind: ToleranceType) -> bool {
        matches!(
            kind,
            TOLERANCE_LIMITS_FITS_STACKED
                | TOLERANCE_LIMITS_FITS_LINEAR
                | TOLERANCE_LIMITS_FITS_SHOW_SIZE
                | TOLERANCE_LIMITS_FITS_SHOW_TOLERANCE
        )
    }

    /// Resolve ISO fit bounds from a length in document working units.
    ///
    /// Example: `ToleranceFormat::resolve_fit_tolerance(0.8, 1.0, "H7", "")?`
    pub fn resolve_fit_tolerance(
        nominal: f64,
        scale: f64,
        hole: &str,
        shaft: &str,
    ) -> Result<Tolerance, FitError> {
        let nominal_mm = nominal_in_mm(nominal, scale);
        let governing = if hole.is_empty() { shaft } else { hole };
        let band = fit_band(nominal_mm, governing)?;
        if !hole.is_empty() && !shaft.is_empty() {
            fit_band(nominal_mm, shaft)?;
        }
        Ok(fit_tolerance(band, scale, hole, shaft))
    }

    /// Return the engineering offset from nominal, in document working units.
    ///
    /// Example: `ToleranceFormat::tolerance_offset(&band, MODEL_VALUE_UPPER)`
    pub fn tolerance_offset(tolerance: &Tolerance, selection: ModelValueType) -> f64 {
        match selection {
            MODEL_VALUE_UPPER => tolerance.upper,
            MODEL_VALUE_LOWER => tolerance.lower,
            // Keep the Go arithmetic order. A non-finite result is refused by model_value.
            MODEL_VALUE_MEDIAN => (tolerance.upper + tolerance.lower) / 2.0,
            _ => 0.0,
        }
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
                let precision = Self::parse_precision_label(left)?;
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
                    Self::precision_label(row.precision),
                    row.tolerance.trim()
                )
            })
            .collect::<Vec<_>>()
            .join(";")
    }

    /// Look up the standard tolerance string matching `precision` digits.
    pub fn standard_tolerance_for_precision(raw: &str, precision: i64) -> Option<String> {
        Self::parse_standard_tolerance_rows(raw)
            .into_iter()
            .find(|row| row.precision == precision)
            .map(|row| row.tolerance)
    }
}

fn nominal_in_mm(nominal: f64, scale: f64) -> f64 {
    let raw_mm = nominal * 10.0 * scale;
    let rounded_mm = raw_mm.round();
    if (raw_mm - rounded_mm).abs() <= 1e-9 {
        rounded_mm
    } else {
        raw_mm
    }
}

fn fit_tolerance(band: FitBand, scale: f64, hole: &str, shaft: &str) -> Tolerance {
    Tolerance {
        type_: TOLERANCE_LIMITS_FITS_STACKED,
        upper: band.upper_mm / 10.0 / scale,
        lower: band.lower_mm / 10.0 / scale,
        hole_tolerance: hole.into(),
        shaft_tolerance: shaft.into(),
    }
}
