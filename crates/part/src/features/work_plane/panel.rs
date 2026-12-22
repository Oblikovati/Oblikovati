// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the work planes as `workPlanes.create` arguments.
use crate::features::{
    panel_input::{PanelInput, PanelRequest},
    wire_helpers::plane_ref,
};
use oblikovati_api::{
    types::{
        WORK_PLANE_LINE_AND_POINT, WORK_PLANE_LINE_PLANE_ANGLE, WORK_PLANE_NORMAL_TO_CURVE,
        WORK_PLANE_OFFSET, WORK_PLANE_PLANE_AND_POINT, WORK_PLANE_THREE_POINTS,
        WORK_PLANE_TWO_LINES,
    },
    wire::METHOD_WORK_PLANES_CREATE,
};
use oblikovati_foundation::DomainError;
use serde_json::{Value, json};

type Request = Result<PanelRequest, DomainError>;

fn create(kind: &str, refs: Value) -> PanelRequest {
    let body = json!({ "kind": kind, "refs": refs });
    PanelRequest::call(METHOD_WORK_PLANES_CREATE, body)
}

/// A planar face has a prefix in a datum reference, and a panel key has none.
fn base_plane(input: &mut PanelInput<'_>) -> Result<String, DomainError> {
    let plane = input.plane_ref("base_plane")?;
    match plane_ref(&plane) {
        Ok(_) => Ok(plane),
        Err(_) => Ok(format!("face:{plane}")),
    }
}

/// The other direction is the negative value. Its number does not follow a parameter later.
fn directed(
    input: &mut PanelInput<'_>,
    value: &'static str,
    other_direction: &str,
) -> Result<String, DomainError> {
    let text = input.expression(value)?;
    let is_reversed = input.choice("direction")? == other_direction;
    Ok(match is_reversed {
        true => format!("-({text})"),
        false => text,
    })
}

pub(super) fn offset(input: &mut PanelInput<'_>) -> Request {
    let base = base_plane(input)?;
    let mut request = create(WORK_PLANE_OFFSET.0.as_ref(), json!([base]));
    request.body["offset"] = json!(directed(input, "distance", "Flip")?);
    Ok(request)
}

pub(super) fn angle(input: &mut PanelInput<'_>) -> Request {
    let refs = json!([input.single_pick("axis")?, base_plane(input)?]);
    let mut request = create(WORK_PLANE_LINE_PLANE_ANGLE.0.as_ref(), refs);
    request.body["angle"] = json!(directed(input, "angle", "Clockwise")?);
    Ok(request)
}

pub(super) fn parallel(input: &mut PanelInput<'_>) -> Request {
    let refs = json!([base_plane(input)?, input.single_pick("point")?]);
    Ok(create(WORK_PLANE_PLANE_AND_POINT.0.as_ref(), refs))
}

pub(super) fn line_point(input: &mut PanelInput<'_>) -> Request {
    let refs = json!([input.single_pick("axis")?, input.single_pick("point")?]);
    Ok(create(WORK_PLANE_LINE_AND_POINT.0.as_ref(), refs))
}

pub(super) fn normal_axis(input: &mut PanelInput<'_>) -> Request {
    let refs = json!([input.single_pick("axis")?, input.single_pick("point")?]);
    Ok(create(WORK_PLANE_NORMAL_TO_CURVE.0.as_ref(), refs))
}

/// The order of the last two references sets the side of the normal.
fn ordered(input: &mut PanelInput<'_>, id: &'static str) -> Result<Value, DomainError> {
    let mut refs = input.picks(id)?;
    if input.choice("normal")? == "Flip" && refs.len() > 1 {
        let last = refs.len() - 1;
        refs.swap(last - 1, last);
    }
    Ok(json!(refs))
}

pub(super) fn three_points(input: &mut PanelInput<'_>) -> Request {
    let refs = ordered(input, "points")?;
    Ok(create(WORK_PLANE_THREE_POINTS.0.as_ref(), refs))
}

pub(super) fn two_axes(input: &mut PanelInput<'_>) -> Request {
    let refs = ordered(input, "axes")?;
    Ok(create(WORK_PLANE_TWO_LINES.0.as_ref(), refs))
}
