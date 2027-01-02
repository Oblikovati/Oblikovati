// SPDX-License-Identifier: GPL-2.0-only
//! Canonical parameter vocabulary, presentation, fit, and standard-tolerance facade.

use crate::parameter::{
    StandardToleranceRow, dimension_display_name, format_standard_tolerance_rows, is_fit_tolerance,
    kind_name, parse_dimension_display, parse_precision_label, parse_standard_tolerance_rows,
    precision_label, resolve_fit_tolerance, standard_tolerance_for_precision, tolerance_offset,
    vocabulary,
};
use oblikovati_api::types::{
    ActionType, CustomPropertyPrecision, DimensionDisplayType, ModelValueType,
    ParameterDisplayFormat, ParameterKind, Tolerance, ToleranceType,
};

/// Cohesive facade over parameter vocabulary tables, display formatting, and tolerance helpers.
pub struct ParameterVocabulary;

impl ParameterVocabulary {
    pub const PRECISION_NAMES: &'static [(&'static str, CustomPropertyPrecision)] =
        vocabulary::PRECISION_NAMES;
    pub const TOLERANCE_NAMES: [(&'static str, ToleranceType); 14] = vocabulary::TOLERANCE_NAMES;

    /// Map a parameter display format enum to its canonical wire name.
    pub fn display_name(value: ParameterDisplayFormat) -> Option<&'static str> {
        vocabulary::display_name(value)
    }

    /// Map a model value selection enum to its canonical wire name.
    pub fn selection_name(value: ModelValueType) -> Option<&'static str> {
        vocabulary::selection_name(value)
    }

    /// Expand a disabled-action bitmask into canonical action names.
    pub fn action_names(value: ActionType) -> Vec<String> {
        vocabulary::action_names(value)
    }

    /// Map a parameter kind enum to its canonical wire name.
    pub fn kind_name(kind: ParameterKind) -> Option<&'static str> {
        kind_name(kind)
    }

    /// Map a dimension display mode enum to its canonical wire name.
    pub fn dimension_display_name(mode: DimensionDisplayType) -> Option<&'static str> {
        dimension_display_name(mode)
    }

    /// Parse a canonical dimension display mode name into its API enum.
    pub fn parse_dimension_display(name: &str) -> Option<DimensionDisplayType> {
        parse_dimension_display(name)
    }

    /// Return whether `kind` represents an ISO limits-and-fits tolerance type.
    pub fn is_fit_tolerance(kind: ToleranceType) -> bool {
        is_fit_tolerance(kind)
    }

    /// Resolve ISO hole/shaft fit tolerances for a nominal value and working scale.
    pub fn resolve_fit_tolerance(
        nominal: f64,
        scale: f64,
        hole: &str,
        shaft: &str,
    ) -> Result<Tolerance, crate::FitError> {
        resolve_fit_tolerance(nominal, scale, hole, shaft)
    }

    /// Compute the signed offset from nominal for a tolerance band and model value selection.
    pub fn tolerance_offset(tolerance: &Tolerance, selection: ModelValueType) -> f64 {
        tolerance_offset(tolerance, selection)
    }

    /// Parse a precision label (such as `"0.00"`) into its integer precision level.
    pub fn parse_precision_label(label: &str) -> Option<i64> {
        parse_precision_label(label)
    }

    /// Format an integer precision level as its display label.
    pub fn precision_label(precision: i64) -> String {
        precision_label(precision)
    }

    /// Look up the configured standard tolerance string for a given precision level.
    pub fn standard_tolerance_for_precision(rows: &str, precision: i64) -> Option<String> {
        standard_tolerance_for_precision(rows, precision)
    }

    /// Parse serialized standard tolerance rows into structured entries.
    pub fn parse_standard_tolerance_rows(rows: &str) -> Vec<StandardToleranceRow> {
        parse_standard_tolerance_rows(rows)
    }

    /// Serialize structured standard tolerance rows back to their table string.
    pub fn format_standard_tolerance_rows(rows: &[StandardToleranceRow]) -> String {
        format_standard_tolerance_rows(rows)
    }
}
