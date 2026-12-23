// SPDX-License-Identifier: GPL-2.0-only
//! Bind authored field names to document identities before evaluating their values.
use super::{SketchError, SketchText2D, resolve_sketch_text_display};
use crate::parameter::ParameterCollection;
use oblikovati_api::types::{
    SKETCH_TEXT_FIELD_FILE_NAME, SKETCH_TEXT_FIELD_MODEL_PARAMETER, SketchTextField,
    SketchTextStyle,
};
use std::borrow::Cow;

const STANDARD_FIELD_DECIMALS: u8 = 3;

/// A document-local parameter identity and its authored field offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct SketchTextParameterBinding {
    pub at: u32,
    pub parameter_id: u64,
}

impl SketchText2D {
    /// Read the editable wire style using the current names of bound parameters.
    /// For example, a field authored as `d0` reads as `width` after a rename.
    pub fn current_text_style(&self, parameters: &ParameterCollection<u64>) -> SketchTextStyle {
        let mut style = self.style.clone();
        let fields = style
            .linked_fields
            .iter_mut()
            .flatten()
            .filter(|field| field.kind == SKETCH_TEXT_FIELD_MODEL_PARAMETER);
        for (field, link) in fields.zip(&self.parameter_bindings) {
            if let Some(parameter) = parameters.get(link.parameter_id) {
                field.parameter.clone_from(&parameter.name);
            }
        }
        style
    }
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
    let index = bindings
        .binary_search_by_key(&field.at, |binding| binding.at)
        .map_err(|_| {
            SketchError::Definition(format!(
                "text field at {} parameter {:?}: expected an authored parameter identity",
                field.at, field.parameter
            ))
        })?;
    let amount = parameters
        .model_value(bindings[index].parameter_id)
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

fn field_value_error(error: impl std::fmt::Display) -> SketchError {
    SketchError::Definition(format!("linked sketch text: {error}"))
}

#[cfg(test)]
#[path = "text_field_values_tests.rs"]
mod tests;
