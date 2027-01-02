// SPDX-License-Identifier: GPL-2.0-only

use super::units::document_units;
use crate::parameter::ParameterCollection;
use oblikovati_api::{Error, types::*, wire::*};
use oblikovati_foundation::{Dimension, UnitsOfMeasure};

pub(super) fn apply(
    parameters: &mut ParameterCollection<u64>,
    request: SetDocumentUnitsArgs,
) -> Result<DocumentUnitsInfo, Error> {
    let mut units = parameters.units().clone();
    apply_names(&mut units, &request)?;
    apply_display(&mut units, &request)?;
    parameters
        .set_unit_preferences(units)
        .map_err(|error| Error(error.to_string()))?;
    Ok(document_units(parameters.units()))
}

fn apply_names(units: &mut UnitsOfMeasure, request: &SetDocumentUnitsArgs) -> Result<(), Error> {
    for (dimension, name) in [
        (Dimension::Length, &request.length_unit),
        (Dimension::Angle, &request.angle_unit),
        (Dimension::Mass, &request.mass_unit),
        (Dimension::Time, &request.time_unit),
    ] {
        if let Some(name) = name {
            units
                .set_preferred(dimension, name)
                .map_err(|error| Error(error.to_string()))?;
        }
    }
    Ok(())
}

fn apply_display(units: &mut UnitsOfMeasure, request: &SetDocumentUnitsArgs) -> Result<(), Error> {
    let mut display = units.display_options();
    display.length_precision = precision(
        request.length_display_precision.as_deref(),
        display.length_precision,
    )?;
    display.angle_precision = precision(
        request.angle_display_precision.as_deref(),
        display.angle_precision,
    )?;
    if let Some(name) = &request.length_display_format {
        display.length_format = parse_length_format(name)?;
    }
    units
        .set_display_options(display)
        .map_err(|error| Error(error.to_string()))
}

fn parse_length_format(name: &str) -> Result<ParameterDisplayFormat, Error> {
    match name {
        "decimal" => Ok(DISPLAY_FORMAT_DECIMAL),
        "fractional" => Ok(DISPLAY_FORMAT_FRACTIONAL),
        "architectural" => Ok(DISPLAY_FORMAT_ARCHITECTURAL),
        _ => Err(Error(format!(
            "length display format {name:?}: expected decimal, fractional, or architectural"
        ))),
    }
}

fn precision(requested: Option<&i64>, current: i64) -> Result<i64, Error> {
    let value = requested.copied().unwrap_or(current);
    if value < 0 {
        return Err(Error(format!(
            "display precision {value}: expected a nonnegative signed 64-bit integer"
        )));
    }
    Ok(value)
}
