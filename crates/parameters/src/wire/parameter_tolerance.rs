// SPDX-License-Identifier: GPL-2.0-only

use super::{detail, parameters};
use crate::parameter::ParameterCollection;
use oblikovati_api::{Error, types::*, wire::*};
use oblikovati_foundation::Dimension;

pub(super) fn apply(
    parameters: &mut ParameterCollection<u64>,
    request: ParameterToleranceArgs,
) -> Result<ParameterDetail, Error> {
    let id = parameters::resolve(parameters, &request.name)?;
    match request.mode.as_str() {
        "symmetric" | "deviation" | "limits" => apply_band(parameters, id, &request)?,
        _ => apply_annotation(parameters, id, &request)?,
    }
    detail::read(parameters, ParameterNameArgs { name: request.name })
}

fn apply_band(
    parameters: &mut ParameterCollection<u64>,
    id: u64,
    request: &ParameterToleranceArgs,
) -> Result<(), Error> {
    let dim = parameters
        .model_value(id)
        .map_err(|e| Error(e.to_string()))?
        .dimension;
    let upper = operand(parameters, dim, &request.upper, "upper")?;
    let res = if request.mode == "symmetric" {
        parameters.set_symmetric(id, upper)
    } else {
        let lower = operand(parameters, dim, &request.lower, "lower")?;
        apply_two_sided_band(parameters, id, &request.mode, upper, lower)
    };
    res.map_err(|e| Error(e.to_string()))
}

fn apply_two_sided_band(
    parameters: &mut ParameterCollection<u64>,
    id: u64,
    mode: &str,
    upper: f64,
    lower: f64,
) -> Result<(), crate::parameter::ParameterError<u64>> {
    if mode == "limits" {
        parameters.set_limits(id, upper, lower)
    } else {
        parameters.set_deviation(id, upper, lower)
    }
}

fn apply_annotation(
    parameters: &mut ParameterCollection<u64>,
    id: u64,
    request: &ParameterToleranceArgs,
) -> Result<(), Error> {
    let result = match request.mode.as_str() {
        "default" => parameters.set_tolerance_default(id),
        "min" => parameters.set_bandless(id, TOLERANCE_MIN),
        "max" => parameters.set_bandless(id, TOLERANCE_MAX),
        "basic" => parameters.set_bandless(id, TOLERANCE_BASIC),
        "reference" => parameters.set_bandless(id, TOLERANCE_REFERENCE),
        "fits" => parameters.set_fits(id, &request.hole, &request.shaft),
        mode => {
            return Err(Error(format!(
                "tolerance mode {mode:?}: expected default, deviation, symmetric, limits, min, max, fits, basic, or reference"
            )));
        }
    };
    result.map_err(|error| Error(error.to_string()))
}

fn operand(
    parameters: &ParameterCollection<u64>,
    dimension: Dimension,
    source: &str,
    field: &str,
) -> Result<f64, Error> {
    // Match the Go resolver: only a same-dimension expression bypasses literal parsing.
    if let Ok(q) = parameters.evaluate_expression(source)
        && q.dimension == dimension
    {
        return Ok(q.value);
    }
    parse_tolerance_literal(parameters, dimension, source, field)
}

fn parse_tolerance_literal(
    parameters: &ParameterCollection<u64>,
    dimension: Dimension,
    source: &str,
    field: &str,
) -> Result<f64, Error> {
    let q = parameters.units().parse(source, dimension).map_err(|err| {
        Error(format!(
            "tolerance {field} {source:?}: expected a {dimension:?} quantity: {err}"
        ))
    })?;
    if q.dimension != dimension {
        return Err(Error(format!(
            "tolerance {field} {source:?}: expected {dimension:?}, found {:?}",
            q.dimension
        )));
    }
    Ok(q.value)
}
