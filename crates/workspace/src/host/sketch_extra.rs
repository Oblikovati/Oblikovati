// SPDX-License-Identifier: GPL-2.0-only
//! Routing of all 54 extended 2D sketch `METHOD_SKETCH_*` wire endpoints on `WorkspaceHost`.

use super::sketch::active_part_id;
use crate::workspace_state::WorkspaceState;
use oblikovati_api::Error;
use oblikovati_foundation::DomainError;
use oblikovati_sketch::SketchToolSlice;

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    if !SketchToolSlice::EXTRA_WIRE_METHODS.contains(&method) {
        return None;
    }
    Some(dispatch_extra(ws, method, request))
}

fn dispatch_extra(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let doc_id = active_part_id(ws)?;
    let mut session = ws
        .sketch_wire_sessions
        .get(&doc_id)
        .cloned()
        .unwrap_or(serde_json::Value::Null);
    let (reply, _) = ws
        .edit_part(doc_id, method, |doc| {
            let units = doc.parameters().units().clone();
            doc.edit_sketches(|sketches, alloc, guid| {
                run_slice_dispatch(sketches, alloc, guid, units, &mut session, method, request)
            })
        })
        .map_err(|e| Error(e.to_string()))?;
    ws.sketch_wire_sessions.insert(doc_id, session);
    Ok(reply)
}

fn run_slice_dispatch(
    sketches: &mut oblikovati_sketch::DocumentSketches,
    alloc: &mut oblikovati_foundation::RecipeIdAllocator,
    guid: oblikovati_foundation::DocumentGuid,
    units: oblikovati_foundation::UnitsOfMeasure,
    session: &mut serde_json::Value,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, DomainError> {
    let result = SketchToolSlice::dispatch_extra_wire(
        sketches, alloc, guid, units, session, method, request,
    )
    .ok_or_else(|| DomainError::Validation {
        subject: method.into(),
        expected: "supported sketch wire method".into(),
    })?;
    result.map_err(|e| DomainError::Validation {
        subject: method.into(),
        expected: e.0,
    })
}
