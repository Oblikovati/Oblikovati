// SPDX-License-Identifier: GPL-2.0-only
//! Transitional strangler re-export; canonical home is `oblikovati-parameters`.
use oblikovati_api::types::{
    DimensionDisplayType, ModelValueType, ParameterKind, Tolerance, ToleranceType,
};
pub use oblikovati_parameters::{
    CollectionSettings, CustomPropertyFormat, DerivedTable, DerivedTableHealth,
    DimensionExpressionContext, FitError, ParameterAnnotations, ParameterBatchError,
    ParameterCollection, ParameterError, ParameterFailure, ParameterGroup, ParameterHealth,
    ParameterReads, ParameterState, ParameterValue, ParameterVocabulary, StandardToleranceRow,
};

pub mod vocabulary {
    use oblikovati_api::types::{
        ActionType, CustomPropertyPrecision, ModelValueType, ParameterDisplayFormat, ToleranceType,
    };
    use oblikovati_parameters::ParameterVocabulary;

    pub const PRECISION_NAMES: &[(&str, CustomPropertyPrecision)] =
        ParameterVocabulary::PRECISION_NAMES;
    pub const TOLERANCE_NAMES: [(&str, ToleranceType); 14] = ParameterVocabulary::TOLERANCE_NAMES;

    pub fn display_name(value: ParameterDisplayFormat) -> Option<&'static str> {
        ParameterVocabulary::display_name(value)
    }
    pub fn selection_name(value: ModelValueType) -> Option<&'static str> {
        ParameterVocabulary::selection_name(value)
    }
    pub fn action_names(value: ActionType) -> Vec<String> {
        ParameterVocabulary::action_names(value)
    }
}

pub fn kind_name(kind: ParameterKind) -> Option<&'static str> {
    ParameterVocabulary::kind_name(kind)
}
pub fn dimension_display_name(mode: DimensionDisplayType) -> Option<&'static str> {
    ParameterVocabulary::dimension_display_name(mode)
}
pub fn parse_dimension_display(name: &str) -> Option<DimensionDisplayType> {
    ParameterVocabulary::parse_dimension_display(name)
}
pub fn is_fit_tolerance(kind: ToleranceType) -> bool {
    ParameterVocabulary::is_fit_tolerance(kind)
}
pub fn resolve_fit_tolerance(
    nominal: f64,
    scale: f64,
    hole: &str,
    shaft: &str,
) -> Result<Tolerance, FitError> {
    ParameterVocabulary::resolve_fit_tolerance(nominal, scale, hole, shaft)
}
pub fn tolerance_offset(tolerance: &Tolerance, selection: ModelValueType) -> f64 {
    ParameterVocabulary::tolerance_offset(tolerance, selection)
}
pub fn parse_precision_label(label: &str) -> Option<i64> {
    ParameterVocabulary::parse_precision_label(label)
}
pub fn precision_label(precision: i64) -> String {
    ParameterVocabulary::precision_label(precision)
}
pub fn standard_tolerance_for_precision(rows: &str, precision: i64) -> Option<String> {
    ParameterVocabulary::standard_tolerance_for_precision(rows, precision)
}
pub fn parse_standard_tolerance_rows(rows: &str) -> Vec<StandardToleranceRow> {
    ParameterVocabulary::parse_standard_tolerance_rows(rows)
}
pub fn format_standard_tolerance_rows(rows: &[StandardToleranceRow]) -> String {
    ParameterVocabulary::format_standard_tolerance_rows(rows)
}
