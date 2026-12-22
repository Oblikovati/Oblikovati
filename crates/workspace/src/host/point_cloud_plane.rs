// SPDX-License-Identifier: GPL-2.0-only
//! `pointClouds.fitPlane`: a fixed work plane through the displayed points of a cloud.

use super::{decode_wire_arguments, encode_wire_reply};
use crate::{wire_extensions::WorkspaceWireDocAccess, workspace_state::WorkspaceState};
use oblikovati_api::{Error, types::Point, wire::*};
use oblikovati_foundation::{DocumentId, DomainError};
use oblikovati_part::{PartDocument, PartFeatureDefinition};
use oblikovati_sketch::SketchPlane;

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    (method == METHOD_POINT_CLOUDS_FIT_PLANE).then(|| fit_plane(ws, request))
}

fn fit_plane(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: FitPointCloudPlaneArgs =
        decode_wire_arguments(METHOD_POINT_CLOUDS_FIT_PLANE, request)?;
    let part = super::document_view(ws).active_part_document()?;
    let (origin, normal) = ws.wire_extensions.fitted_cloud_plane(part, &args.cloud)?;
    let plane = plane_from(&origin, &normal)?;
    let id = DocumentId::new(part).map_err(|e| Error(e.to_string()))?;
    let (work_plane, _) = ws
        .edit_part(id, "Fit Plane to Point Cloud", |doc| add_plane(doc, plane))
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&FitPointCloudPlaneResult {
        work_plane,
        origin,
        normal,
    })
}

fn add_plane(doc: &mut PartDocument, plane: SketchPlane) -> Result<String, DomainError> {
    let name = format!("Work Plane {}", doc.features().features().len() + 1);
    doc.append_feature(&name, PartFeatureDefinition::work_plane_fixed(plane))?;
    Ok(name)
}

/// Build a right-handed frame. The X axis starts from the world axis that is most
/// perpendicular to the normal, so the frame is stable for every direction.
fn plane_from(origin: &Point, normal: &Point) -> Result<SketchPlane, Error> {
    let n = [normal.x, normal.y, normal.z];
    let least = (0..3)
        .min_by(|&a, &b| n[a].abs().total_cmp(&n[b].abs()))
        .unwrap_or(0);
    let mut seed = [0.0; 3];
    seed[least] = 1.0;
    let y_axis = cross(n, seed);
    let x_axis = cross(y_axis, n);
    SketchPlane::from_directions(
        [origin.x, origin.y, origin.z],
        x_axis,
        y_axis,
        Default::default(),
    )
    .map_err(|cause| Error(format!("pointClouds.fitPlane normal {n:?}: {cause}")))
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
