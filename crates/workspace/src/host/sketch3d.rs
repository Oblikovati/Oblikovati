// SPDX-License-Identifier: GPL-2.0-only
//! 3D Sketch (`sketch3d.*`) wire routing for [`crate::WorkspaceHost`].

use super::sketch::{active_part, active_part_id};
use crate::workspace_state::WorkspaceState;
use oblikovati_api::{Error, wire::*};
use oblikovati_foundation::DomainError;
use oblikovati_sketch::Sketch3D;

pub(super) const METHODS: &[&str] = &Sketch3D::WIRE_METHODS;

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    if Sketch3D::WIRE_QUERY_METHODS.contains(&method) {
        return Some(dispatch_query(ws, method, request));
    }
    if Sketch3D::WIRE_COMMAND_METHODS.contains(&method) {
        return Some(dispatch_command(ws, method, request));
    }
    None
}

fn dispatch_query(ws: &WorkspaceState, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
    let doc = active_part(ws)?;
    let guid = doc.guid().to_string();
    Sketch3D::dispatch_wire_query(doc.sketches(), &guid, method, request)
}

fn dispatch_command(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let id = active_part_id(ws)?;
    let label = command_label(method);
    let (reply, _) = ws
        .edit_part(id, label, |doc| {
            doc.edit_spatial_sketches(|sketches, params, ids| {
                Sketch3D::dispatch_wire_command(sketches, params, ids, method, request).map_err(
                    |e| DomainError::Validation {
                        subject: method.to_owned(),
                        expected: e.0,
                    },
                )
            })
        })
        .map_err(|e| Error(e.to_string()))?;
    Ok(reply)
}

fn command_label(method: &str) -> &'static str {
    match method {
        METHOD_SKETCH3_D_CREATE => "Create 3D Sketch",
        METHOD_SKETCH3_D_DELETE => "Delete 3D Sketch",
        METHOD_SKETCH3_D_SET_PROPERTY => "Edit 3D Sketch Property",
        METHOD_SKETCH3_D_ADD_ENTITY => "Add 3D Sketch Geometry",
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE => "Add 3D Surface Curve",
        METHOD_SKETCH3_D_EDIT_HELIX => "Edit 3D Helix",
        METHOD_SKETCH3_D_INCLUDE => "Include 3D Geometry",
        METHOD_SKETCH3_D_INCLUDE_SKETCH => "Include 2D Sketch Geometry",
        METHOD_SKETCH3_D_ADD_CONSTRAINT => "Add 3D Sketch Constraint",
        METHOD_SKETCH3_D_DELETE_CONSTRAINT => "Delete 3D Sketch Constraint",
        METHOD_SKETCH3_D_ADD_DIMENSION => "Add 3D Sketch Dimension",
        METHOD_SKETCH3_D_DRIVE_DIMENSION => "Drive 3D Sketch Dimension",
        METHOD_SKETCH3_D_TRANSFORM => "Transform 3D Sketch Geometry",
        _ => "3D Sketch Command",
    }
}
