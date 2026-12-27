// SPDX-License-Identifier: GPL-2.0-only

use super::*;

/// Read the canonical category spelling; for example `kind_name(USER_PARAM) == Some("user")`.
pub fn kind_name(kind: ParameterKind) -> Option<&'static str> {
    match kind {
        USER_PARAM => Some("user"),
        MODEL_PARAM => Some("model"),
        TABLE_PARAM => Some("table"),
        REFERENCE_PARAM => Some("reference"),
        DERIVED_PARAM => Some("derived"),
        _ => None,
    }
}

impl<Id: Debug> std::fmt::Display for ParameterFailure<Id> {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unresolved(names) => write!(
                out,
                "parameter names {names:?}: expected resolved parameters"
            ),
            Self::ExternalLink {
                source_document: doc,
                source_parameter: param,
            } => {
                write!(
                    out,
                    "external parameter {doc:?}/{param:?}: expected an available source"
                )
            }
            Self::Cycle(error) => std::fmt::Display::fmt(error, out),
            Self::Evaluation(error) => std::fmt::Display::fmt(error, out),
            _ => fmt_value_failure(self, out),
        }
    }
}

fn fmt_value_failure<Id: Debug>(
    failure: &ParameterFailure<Id>,
    out: &mut std::fmt::Formatter<'_>,
) -> std::fmt::Result {
    match failure {
        ParameterFailure::BlockedBy(ids) => write!(
            out,
            "parameter dependencies {ids:?}: expected healthy values"
        ),
        ParameterFailure::NonFinite(q) => {
            write!(out, "parameter value {q:?}: expected a finite quantity")
        }
        ParameterFailure::NonNumeric(ids) => write!(
            out,
            "parameter dependencies {ids:?}: expected numeric values"
        ),
        _ => unreachable!("handled in Display::fmt"),
    }
}

/// Read a dimension display spelling; for example `dimension_display_name(DIMENSION_DISPLAY_VALUE)`.
pub fn dimension_display_name(
    mode: oblikovati_api::types::DimensionDisplayType,
) -> Option<&'static str> {
    use oblikovati_api::types::*;
    match mode {
        DIMENSION_DISPLAY_VALUE => Some("value"),
        DIMENSION_DISPLAY_NAME => Some("name"),
        DIMENSION_DISPLAY_EXPRESSION => Some("expression"),
        DIMENSION_DISPLAY_TOLERANCE => Some("tolerance"),
        DIMENSION_DISPLAY_PRECISE_VALUE => Some("preciseValue"),
        _ => None,
    }
}

/// Parse a canonical dimension display name; example: `parse_dimension_display("value")`.
pub fn parse_dimension_display(name: &str) -> Option<oblikovati_api::types::DimensionDisplayType> {
    use oblikovati_api::types::*;
    [
        DIMENSION_DISPLAY_VALUE,
        DIMENSION_DISPLAY_NAME,
        DIMENSION_DISPLAY_EXPRESSION,
        DIMENSION_DISPLAY_TOLERANCE,
        DIMENSION_DISPLAY_PRECISE_VALUE,
    ]
    .into_iter()
    .find(|mode| dimension_display_name(*mode) == Some(name))
}
