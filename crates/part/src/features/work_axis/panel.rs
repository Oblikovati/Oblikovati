// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the work axes as `workAxes.create` arguments.
use crate::features::panel_input::{PanelInput, PanelRequest};
use oblikovati_api::{
    types::{WORK_AXIS_LINE, WORK_AXIS_TWO_POINTS},
    wire::METHOD_WORK_AXES_CREATE,
};
use oblikovati_foundation::DomainError;
use serde_json::json;

const CUSTOM: [&str; 3] = ["direction_x", "direction_y", "direction_z"];

pub(super) fn line(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let direction = direction(input)?;
    let origin = [
        input.expression("origin_x")?,
        input.expression("origin_y")?,
        input.expression("origin_z")?,
    ];
    let length = input.expression("length")?;
    // An axis with the length zero has no end, also when a parameter gives the zero.
    let has_end = input.evaluate("length", &length)?.value != 0.0;
    let length = has_end.then_some(length);
    let kind = WORK_AXIS_LINE.0.as_ref();
    let body = json!({ "kind": kind, "origin": origin, "direction": direction, "length": length });
    Ok(PanelRequest::call(METHOD_WORK_AXES_CREATE, body))
}

fn direction(input: &mut PanelInput<'_>) -> Result<[f64; 3], DomainError> {
    let direction = match input.choice("axis_direction")?.as_str() {
        "X" => [1.0, 0.0, 0.0],
        "Y" => [0.0, 1.0, 0.0],
        "Z" => [0.0, 0.0, 1.0],
        _ => custom_direction(input)?,
    };
    input.not_applicable(&CUSTOM);
    Ok(direction)
}

fn custom_direction(input: &mut PanelInput<'_>) -> Result<[f64; 3], DomainError> {
    let [x, y, z] = CUSTOM;
    Ok([input.number(x)?, input.number(y)?, input.number(z)?])
}

pub(super) fn through_points(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let mut points = input.point_links("points")?;
    if input.choice("direction")? == "Flip" {
        points.reverse();
    }
    let body = json!({ "kind": WORK_AXIS_TWO_POINTS.0, "refs": points });
    Ok(PanelRequest::call(METHOD_WORK_AXES_CREATE, body))
}
