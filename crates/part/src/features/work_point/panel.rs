// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the work points as `workPoints.create` arguments.
use super::START_FIELD;
use crate::{
    feature::work_point::cloud_anchor::cloud_of_item,
    features::{
        panel_input::{PanelInput, PanelRequest},
        wire_helpers::wire_err,
    },
};
use oblikovati_api::{
    types::{
        WORK_POINT_CENTROID, WORK_POINT_CLOUD, WORK_POINT_FACE_CENTER, WORK_POINT_MIDPOINT_OF_EDGE,
        WORK_POINT_ON_POINT, WORK_POINT_POSITION, WorkPointKind,
    },
    wire::METHOD_WORK_POINTS_CREATE,
};
use oblikovati_foundation::DomainError;
use serde_json::json;

const ONE_REFERENCE: &str = "one point, one vertex, one edge or more, or one face";

pub(super) fn coordinates(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let step = [
        input.expression("x")?,
        input.expression("y")?,
        input.expression("z")?,
    ];
    let at = match input.points(START_FIELD)?.pop() {
        Some(start) => std::array::from_fn(|i| format!("{} cm + ({})", start[i], step[i])),
        None => step,
    };
    let body = json!({ "kind": WORK_POINT_POSITION.0, "at": at });
    Ok(PanelRequest::call(METHOD_WORK_POINTS_CREATE, body))
}

pub(super) fn at_reference(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    if let [item] = &input.picks("reference")?[..]
        && let Some((cloud, _)) = cloud_of_item(item)
    {
        return cloud_point(input, item, cloud);
    }
    let points = input.point_links("reference")?;
    let (edges, faces) = (input.edge_links("edge")?, input.face_links("face")?);
    let (kind, refs) = selected_point(input, [points, edges, faces])?;
    let body = json!({ "kind": kind.0, "refs": refs });
    Ok(PanelRequest::call(METHOD_WORK_POINTS_CREATE, body))
}

/// The point that the selected points, edges, or faces make.
fn selected_point(
    input: &PanelInput<'_>,
    [points, edges, faces]: [Vec<String>; 3],
) -> Result<(WorkPointKind, Vec<String>), DomainError> {
    Ok(match [&points[..], &edges[..], &faces[..]] {
        [[_], [], []] => (WORK_POINT_ON_POINT, points),
        // The point of a round edge is its center, and the point of a straight edge its middle.
        [[], [edge], []] if input.is_straight("edge", edge)? => {
            (WORK_POINT_MIDPOINT_OF_EDGE, edges)
        }
        [[], [_], []] => (WORK_POINT_ON_POINT, edges),
        [[], [_, ..], []] => (WORK_POINT_CENTROID, edges),
        // A round face can have its center far from its area.
        [[], [], [face]] if input.has_center("face", face)? => (WORK_POINT_FACE_CENTER, faces),
        [[], [], [_]] => (WORK_POINT_CENTROID, faces),
        sel => return Err(not_one_reference(&sel)),
    })
}

fn not_one_reference(selected: &impl std::fmt::Debug) -> DomainError {
    wire_err(format!("WorkPoint.AtReference {selected:?}"), ONE_REFERENCE)
}

fn cloud_point(
    input: &mut PanelInput<'_>,
    item: &str,
    cloud: &str,
) -> Result<PanelRequest, DomainError> {
    let others = [input.picks("edge")?, input.picks("face")?].concat();
    if !others.is_empty() {
        return Err(not_one_reference(&(item, others)));
    }
    let at = input.points("reference")?;
    let body = json!({ "kind": WORK_POINT_CLOUD.0, "refs": [cloud], "at": at[0] });
    Ok(PanelRequest::call(METHOD_WORK_POINTS_CREATE, body))
}
