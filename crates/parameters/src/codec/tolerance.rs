// SPDX-License-Identifier: GPL-2.0-only

use super::{PackageCodecError, ParameterRecipe, parameter_error};
use crate::parameter::ParameterCollection;
use crate::parameter::vocabulary::TOLERANCE_NAMES;
use oblikovati_api::types::*;
use serde::{Deserialize, Serialize};

#[derive(Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct ToleranceRecipe {
    #[serde(rename = "type")]
    kind: String,
    upper: f64,
    lower: f64,
    hole_tolerance: String,
    shaft_tolerance: String,
}

impl ToleranceRecipe {
    pub(super) fn restore(&self) -> Result<Tolerance, PackageCodecError> {
        Ok(Tolerance {
            type_: tolerance_kind(&self.kind)?,
            upper: self.upper,
            lower: self.lower,
            hole_tolerance: self.hole_tolerance.clone(),
            shaft_tolerance: self.shaft_tolerance.clone(),
        })
    }
}

pub(super) fn restore_tolerances(
    records: &[ParameterRecipe],
    parameters: &mut ParameterCollection<u64>,
    schema: u32,
) -> Result<(), PackageCodecError> {
    // Forward drivers must be resolved before numeric metadata can be validated (#3602).
    for (id, record) in parameters.ids().to_vec().into_iter().zip(records) {
        restore_parameter_tolerance(id, record, parameters, schema)?;
    }
    Ok(())
}

fn restore_parameter_tolerance(
    id: u64,
    record: &ParameterRecipe,
    parameters: &mut ParameterCollection<u64>,
    schema: u32,
) -> Result<(), PackageCodecError> {
    if super::diagnostics::restore_diagnostic(id, record, parameters, schema)? {
        return Ok(());
    }
    if let Some(tolerance) = &record.tolerance {
        parameters
            .set_tolerance(id, tolerance.restore()?)
            .map_err(parameter_error)?;
    }
    restore_model_selection(id, &record.model_value_type, parameters)
}

fn restore_model_selection(
    id: u64,
    selection: &str,
    parameters: &mut ParameterCollection<u64>,
) -> Result<(), PackageCodecError> {
    if selection.is_empty() {
        return Ok(());
    }
    let sel = model_selection(selection)?;
    parameters
        .set_model_value_type(id, sel)
        .map_err(parameter_error)?;
    parameters.model_value(id).map_err(parameter_error)?;
    Ok(())
}

fn tolerance_kind(name: &str) -> Result<ToleranceType, PackageCodecError> {
    TOLERANCE_NAMES
        .into_iter()
        .find(|(label, _)| *label == name)
        .map(|(_, kind)| kind)
        .ok_or_else(|| {
            PackageCodecError(format!(
                "tolerance type {name:?}: expected a known API tolerance name"
            ))
        })
}

pub(super) fn model_selection(name: &str) -> Result<ModelValueType, PackageCodecError> {
    match name {
        "nominal" => Ok(MODEL_VALUE_NOMINAL),
        "lower" => Ok(MODEL_VALUE_LOWER),
        "upper" => Ok(MODEL_VALUE_UPPER),
        "median" => Ok(MODEL_VALUE_MEDIAN),
        _ => Err(PackageCodecError(format!(
            "model value type {name:?}: expected nominal, lower, upper, or median"
        ))),
    }
}

impl ToleranceRecipe {
    pub(super) fn capture(tolerance: &Tolerance) -> Result<Self, PackageCodecError> {
        let kind = TOLERANCE_NAMES
            .iter()
            .find(|(_, kind)| *kind == tolerance.type_)
            .ok_or_else(|| {
                PackageCodecError(format!(
                    "tolerance {:?}: expected a known API type",
                    tolerance.type_
                ))
            })?
            .0;
        Ok(Self {
            kind: kind.into(),
            upper: tolerance.upper,
            lower: tolerance.lower,
            hole_tolerance: tolerance.hole_tolerance.clone(),
            shaft_tolerance: tolerance.shaft_tolerance.clone(),
        })
    }
}
