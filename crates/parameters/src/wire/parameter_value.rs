// SPDX-License-Identifier: GPL-2.0-only

use super::parameters;
use crate::parameter::ParameterCollection;
use oblikovati_api::{
    Error,
    types::{MODEL_PARAM, USER_PARAM},
    wire::*,
};

pub(super) fn add(
    parameters: &mut ParameterCollection<u64>,
    allocate: &mut impl FnMut() -> Result<u64, Error>,
    request: ParameterSetArgs,
) -> Result<ParameterInfo, Error> {
    let id = allocate()?;
    // The reference refuses an equation with an unknown name, a cycle, or a wrong unit (#4430).
    parameters
        .edit_healthy(|sheet| insert_typed(sheet, id, &request).map_err(|cause| cause.0))
        .map_err(Error)?;
    parameters::information(parameters, id)
}

fn insert_typed(
    parameters: &mut ParameterCollection<u64>,
    id: u64,
    request: &ParameterSetArgs,
) -> Result<(), Error> {
    let res = match request.value_type.trim().to_lowercase().as_str() {
        "" | "numeric" => return insert_numeric(parameters, id, request),
        "text" => parameters.insert_text(id, &request.name, &request.expression),
        "boolean" | "bool" => {
            parameters.insert_boolean(id, &request.name, boolean_literal(&request.expression)?)
        }
        _ => {
            return Err(Error(format!(
                "valueType {:?}: expected numeric, text, or boolean",
                request.value_type
            )));
        }
    };
    res.map_err(|error| Error(error.to_string()))
}

fn insert_numeric(
    parameters: &mut ParameterCollection<u64>,
    id: u64,
    request: &ParameterSetArgs,
) -> Result<(), Error> {
    require_expression(request)?;
    let kind = if request.kind.trim().eq_ignore_ascii_case("model") {
        MODEL_PARAM
    } else {
        USER_PARAM
    };
    parameters
        .insert_expression(id, &request.name, kind, &request.expression)
        .map_err(|error| Error(error.to_string()))
}

pub(super) fn set(
    parameters: &mut ParameterCollection<u64>,
    request: ParameterSetArgs,
) -> Result<ParameterInfo, Error> {
    let id = parameters::resolve(parameters, &request.name)?;
    let stored = match &parameters::state(parameters, id)?.last_good_value {
        Some(crate::parameter::ParameterValue::Boolean(_)) => parameters
            .set_boolean(id, boolean_literal(&request.expression)?)
            .map_err(|cause| cause.to_string()),
        Some(crate::parameter::ParameterValue::Text(_)) => {
            parameters.edit_source(id, &request.expression)
        }
        _ => {
            require_expression(&request)?;
            parameters.edit_source(id, &request.expression)
        }
    };
    stored.map_err(Error)?;
    parameters::information(parameters, id)
}

fn require_expression(request: &ParameterSetArgs) -> Result<(), Error> {
    if request.expression.is_empty() {
        return Err(Error(format!(
            "parameter {:?} expression {:?}: expected a nonempty numeric expression",
            request.name, request.expression
        )));
    }
    Ok(())
}

/// Parse the parameter codec's Go boolean forms with optional whitespace.
/// Example: `boolean_literal(" false ")?`; strict wire properties reject whitespace first.
pub(crate) fn boolean_literal(source: &str) -> Result<bool, Error> {
    // Preserve strconv.ParseBool spellings, including its numeric and single-letter forms.
    match source.trim() {
        "1" | "t" | "T" | "TRUE" | "true" | "True" => Ok(true),
        "0" | "f" | "F" | "FALSE" | "false" | "False" => Ok(false),
        _ => Err(Error(format!(
            "boolean expression {source:?}: expected a Go-compatible true or false literal"
        ))),
    }
}
