// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the work points as `workPoints.create` arguments.
use super::START_FIELD;
use crate::features::{
    panel_input::{PanelInput, PanelRequest},
    wire_helpers::wire_err,
};
use oblikovati_api::{
    types::{
        WORK_POINT_FACE_CENTER, WORK_POINT_MIDPOINT_OF_EDGE, WORK_POINT_ON_POINT,
        WORK_POINT_POSITION,
    },
    wire::METHOD_WORK_POINTS_CREATE,
};
use oblikovati_foundation::DomainError;
use serde_json::json;

const ONE_REFERENCE: &str = "one point, one vertex, one edge, or one sphere or torus";

pub(super) fn coordinates(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let step = [
        input.length_cm("x")?,
        input.length_cm("y")?,
        input.length_cm("z")?,
    ];
    let start = input.points(START_FIELD)?.pop().unwrap_or_default();
    let at: [f64; 3] = std::array::from_fn(|i| start[i] + step[i]);
    let body = json!({ "kind": WORK_POINT_POSITION.0, "at": at });
    Ok(PanelRequest::call(METHOD_WORK_POINTS_CREATE, body))
}

pub(super) fn at_reference(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let points = input.point_links("reference")?;
    let (edges, faces) = (input.edge_links("edge")?, input.face_links("face")?);
    let (kind, reference) = match [&points[..], &edges[..], &faces[..]] {
        [[point], [], []] => (WORK_POINT_ON_POINT, point),
        // The point of a round edge is its center, and the point of a straight edge its middle.
        [[], [edge], []] if input.is_straight("edge", edge)? => (WORK_POINT_MIDPOINT_OF_EDGE, edge),
        [[], [edge], []] => (WORK_POINT_ON_POINT, edge),
        [[], [], [face]] => (WORK_POINT_FACE_CENTER, face),
        sel => {
            return Err(wire_err(
                format!("WorkPoint.AtReference {sel:?}"),
                ONE_REFERENCE,
            ));
        }
    };
    let body = json!({ "kind": kind.0, "refs": [reference] });
    Ok(PanelRequest::call(METHOD_WORK_POINTS_CREATE, body))
}
