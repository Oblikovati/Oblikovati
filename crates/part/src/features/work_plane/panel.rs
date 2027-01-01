// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the work planes as `workPlanes.create` arguments.
use super::direction::opposite;
use crate::{
    features::{
        panel_input::{PanelInput, PanelRequest},
        wire_helpers::{plane_ref, wire_err},
    },
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
    vec3,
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
pub(super) fn directed(
    input: &mut PanelInput<'_>,
    value: &'static str,
    other_direction: &str,
) -> Result<String, DomainError> {
    let text = input.expression(value)?;
    let is_reversed = input.choice("direction")? == other_direction;
    Ok(match is_reversed {
        true => opposite(&text),
        false => text,
    })
}

pub(super) fn offset(input: &mut PanelInput<'_>) -> Request {
    let base = base_plane(input)?;
    let mut request = create(WORK_PLANE_OFFSET.0.as_ref(), json!([base]));
    request.body["offset"] = json!(directed(input, "distance", "Flip")?);
    Ok(request)
}

/// The one axis or edge of the panel.
fn line(input: &mut PanelInput<'_>) -> Result<String, DomainError> {
    let mut lines = input.axis_links("axis")?;
    lines.extend(input.edge_links("edge")?);
    match lines.len() {
        1 => Ok(lines.remove(0)),
        count => Err(wire_err(
            format!("{count} lines"),
            "one axis or one straight edge",
        )),
    }
}

/// The one work point or vertex of the panel.
fn point(input: &mut PanelInput<'_>) -> Result<String, DomainError> {
    input.single_pick("point")?;
    Ok(input.point_links("point")?.remove(0))
}

pub(super) fn angle(input: &mut PanelInput<'_>) -> Request {
    let refs = json!([line(input)?, base_plane(input)?]);
    let mut request = create(WORK_PLANE_LINE_PLANE_ANGLE.0.as_ref(), refs);
    request.body["angle"] = json!(directed(input, "angle", "Clockwise")?);
    Ok(request)
}

pub(super) fn parallel(input: &mut PanelInput<'_>) -> Request {
    let refs = json!([base_plane(input)?, point(input)?]);
    Ok(create(WORK_PLANE_PLANE_AND_POINT.0.as_ref(), refs))
}

pub(super) fn line_point(input: &mut PanelInput<'_>) -> Request {
    let refs = json!([line(input)?, point(input)?]);
    Ok(create(WORK_PLANE_LINE_AND_POINT.0.as_ref(), refs))
}

pub(super) fn normal_axis(input: &mut PanelInput<'_>) -> Request {
    let refs = json!([line(input)?, point(input)?]);
    Ok(create(WORK_PLANE_NORMAL_TO_CURVE.0.as_ref(), refs))
}

/// The order of the last two references sets the side of the normal.
pub(super) fn ordered(
    input: &mut PanelInput<'_>,
    side: &'static str,
    mut refs: Vec<String>,
) -> Result<Value, DomainError> {
    if input.choice(side)? == "Flip" && refs.len() > 1 {
        let last = refs.len() - 1;
        refs.swap(last - 1, last);
    }
    Ok(json!(refs))
}

/// True when `c` is on the line through `a` and `b`, or when `a` and `b` are at the same place.
fn on_one_line(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> bool {
    let (along, to) = (vec3::sub(b, a), vec3::sub(c, a));
    let normal = vec3::cross(along, to);
    let limit = GEOMETRIC_COINCIDENCE_TOL;
    vec3::dot(normal, normal) <= limit * limit * vec3::dot(along, along).max(limit * limit)
}

pub(super) fn three_points(input: &mut PanelInput<'_>) -> Request {
    let places = input.points("points")?;
    if let [a, b, c] = places[..]
        && on_one_line(a, b, c)
    {
        return Err(wire_err(
            "points are collinear",
            "three points of a triangle",
        ));
    }
    let points = input.point_links("points")?;
    let refs = ordered(input, "normal", points)?;
    Ok(create(WORK_PLANE_THREE_POINTS.0.as_ref(), refs))
}

pub(super) fn two_axes(input: &mut PanelInput<'_>) -> Request {
    let axes = input.axis_links("axes")?;
    let refs = ordered(input, "normal", axes)?;
    Ok(create(WORK_PLANE_TWO_LINES.0.as_ref(), refs))
}
