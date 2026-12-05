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

    pub fn display_name(value: ParameterDisplayFormat) -> Option<&'static str> {
        vocabulary::display_name(value)
    }

    pub fn selection_name(value: ModelValueType) -> Option<&'static str> {
        vocabulary::selection_name(value)
    }

    pub fn action_names(value: ActionType) -> Vec<String> {
        vocabulary::action_names(value)
    }

    pub fn kind_name(kind: ParameterKind) -> Option<&'static str> {
        kind_name(kind)
    }

    pub fn dimension_display_name(mode: DimensionDisplayType) -> Option<&'static str> {
        dimension_display_name(mode)
    }

    pub fn parse_dimension_display(name: &str) -> Option<DimensionDisplayType> {
        parse_dimension_display(name)
    }

    pub fn is_fit_tolerance(kind: ToleranceType) -> bool {
        is_fit_tolerance(kind)
    }

    pub fn resolve_fit_tolerance(
        nominal: f64,
        scale: f64,
        hole: &str,
        shaft: &str,
    ) -> Result<Tolerance, crate::FitError> {
        resolve_fit_tolerance(nominal, scale, hole, shaft)
    }

    pub fn tolerance_offset(tolerance: &Tolerance, selection: ModelValueType) -> f64 {
        tolerance_offset(tolerance, selection)
    }

    pub fn parse_precision_label(label: &str) -> Option<i64> {
        parse_precision_label(label)
    }

    pub fn precision_label(precision: i64) -> String {
        precision_label(precision)
    }

    pub fn standard_tolerance_for_precision(rows: &str, precision: i64) -> Option<String> {
        standard_tolerance_for_precision(rows, precision)
    }

    pub fn parse_standard_tolerance_rows(rows: &str) -> Vec<StandardToleranceRow> {
        parse_standard_tolerance_rows(rows)
    }

    pub fn format_standard_tolerance_rows(rows: &[StandardToleranceRow]) -> String {
        format_standard_tolerance_rows(rows)
    }
}
