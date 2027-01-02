// SPDX-License-Identifier: GPL-2.0-only
//! The requests that need the selection or the session beside the part (#4405).

use super::{decode_wire_arguments, encode_wire_reply, requested_part::requested_part_id};
use crate::{WorkspaceError, selection::SelectionItem, workspace_state::WorkspaceState};
use oblikovati_api::{Error, wire::*};

pub(super) const METHODS: &[&str] = &[
    METHOD_CONSTRUCTION_PLANE_GET,
    METHOD_CONSTRUCTION_PLANE_SET,
    METHOD_SELECTION_SETS_SELECT,
];

fn refusal(cause: WorkspaceError) -> Error {
    Error(cause.to_string())
}

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_CONSTRUCTION_PLANE_GET => plane_state(ws, request),
        METHOD_CONSTRUCTION_PLANE_SET => set_plane(ws, request),
        METHOD_SELECTION_SETS_SELECT => select_set(ws, request),
        _ => return None,
    })
}

fn plane_state(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let id = requested_part_id(ws, request)?;
    encode_wire_reply(&ws.active_construction_plane(id).map_err(refusal)?)
}

fn set_plane(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let method = METHOD_CONSTRUCTION_PLANE_SET;
    let args: ConstructionPlaneSetArgs = decode_wire_arguments(method, request)?;
    let id = requested_part_id(ws, request)?;
    let used = ws.use_construction_plane((id, method), &args.work_plane_ref);
    used.map_err(refusal)?;
    plane_state(ws, request)
}

/// The picked bodies replace the selection, as in the window.
fn select_set(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SelectionSetNameArgs = decode_wire_arguments(METHOD_SELECTION_SETS_SELECT, request)?;
    let id = requested_part_id(ws, request)?;
    let (items, note) = ws.selection_set_items(id, &args.name).map_err(refusal)?;
    ws.replace_selection(
        items
            .iter()
            .map(|item| SelectionItem::from_text(id, item.clone())),
    );
    // The reply has no place for the bodies that stay out, thus the status bar names them.
    if let Some(note) = note {
        ws.shell.status_text = note;
    }
    encode_wire_reply(&SelectionSetsSelectResult {
        count: items.len() as i64,
    })
}
