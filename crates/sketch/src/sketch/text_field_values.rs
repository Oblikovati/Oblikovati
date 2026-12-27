// SPDX-License-Identifier: GPL-2.0-only
//! Bind authored field names to document identities before evaluating their values.
use super::{SketchError, resolve_sketch_text_display};
use crate::parameter::ParameterCollection;
use oblikovati_api::types::{SKETCH_TEXT_FIELD_FILE_NAME, SketchTextField, SketchTextStyle};
use std::borrow::Cow;

const STANDARD_FIELD_DECIMALS: u8 = 3;

/// A document-local parameter identity and its authored field offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct SketchTextParameterBinding {
    pub at: u32,
    pub parameter_id: u64,
}

/// Derive text for the current document state, for example with file name `"Part6.opd"`.
/// Document code supplies existing bindings so a reused parameter name cannot redirect a field.
pub fn resolve_document_sketch_text<'a>(
    authored: &'a SketchTextStyle,
    bindings: &[SketchTextParameterBinding],
    parameters: &ParameterCollection<u64>,
    file_name: &str,
) -> Result<Cow<'a, SketchTextStyle>, SketchError> {
    resolve_sketch_text_display(authored, |field| {
        if field.kind == SKETCH_TEXT_FIELD_FILE_NAME {
            return Ok(file_name.into());
        }
        evaluate_bound_text_parameter(field, bindings, parameters)
    })
}

fn evaluate_bound_text_parameter(
    field: &SketchTextField,
    bindings: &[SketchTextParameterBinding],
    parameters: &ParameterCollection<u64>,
) -> Result<String, SketchError> {
    let parameter_id = find_bound_parameter(field, bindings)?;
    let amount = parameters
        .model_value(parameter_id)
        .map_err(field_value_error)?;
    let digits = field
        .precision
        .as_deref()
        .copied()
        .unwrap_or(STANDARD_FIELD_DECIMALS);
    parameters
        .units()
        .format_fixed_value(amount, digits)
        .map_err(field_value_error)
}

fn find_bound_parameter(
    field: &SketchTextField,
    bindings: &[SketchTextParameterBinding],
) -> Result<u64, SketchError> {
    let index = bindings
        .binary_search_by_key(&field.at, |binding| binding.at)
        .map_err(|_| {
            SketchError::Definition(format!(
                "text field at {} parameter {:?}: expected an authored parameter identity",
                field.at, field.parameter
            ))
        })?;
    Ok(bindings[index].parameter_id)
}

fn field_value_error(error: impl std::fmt::Display) -> SketchError {
    SketchError::Definition(format!("linked sketch text: {error}"))
}

#[cfg(test)]
#[path = "text_field_values_tests.rs"]
mod tests;
