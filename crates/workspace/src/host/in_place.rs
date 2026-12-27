// SPDX-License-Identifier: GPL-2.0-only
//! Edit in place through the wire: enter a component, return, and read the levels (#4438).

use super::{decode_wire_arguments, encode_wire_reply};
use crate::{
    in_place_session::{InPlaceLevel, InPlaceReturnTarget},
    types::WorkspaceError,
    workspace_state::WorkspaceState,
};
use oblikovati_api::{Error, wire::*};

pub(super) const METHODS: &[&str] = &[
    METHOD_ASSEMBLY_EDIT_IN_PLACE,
    METHOD_ASSEMBLY_IN_PLACE_STATE,
    METHOD_ASSEMBLY_RETURN_TO_PARENT,
    METHOD_ASSEMBLY_RETURN_TO_TOP,
];

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    let changed = match method {
        METHOD_ASSEMBLY_EDIT_IN_PLACE => enter(ws, request),
        METHOD_ASSEMBLY_IN_PLACE_STATE => Ok(()),
        METHOD_ASSEMBLY_RETURN_TO_PARENT => go_back(ws, InPlaceReturnTarget::Parent),
        METHOD_ASSEMBLY_RETURN_TO_TOP => go_back(ws, InPlaceReturnTarget::Top),
        _ => return None,
    };
    Some(changed.and_then(|()| encode_wire_reply(&state(ws))))
}

fn enter(ws: &mut WorkspaceState, request: &[u8]) -> Result<(), Error> {
    let args: EditInPlaceArgs = decode_wire_arguments(METHOD_ASSEMBLY_EDIT_IN_PLACE, request)?;
    let path = args.path.unwrap_or_default();
    ws.edit_in_place(&path).map_err(refused)
}

fn go_back(ws: &mut WorkspaceState, target: InPlaceReturnTarget) -> Result<(), Error> {
    ws.return_in_place(target).map_err(refused)
}

fn refused(cause: WorkspaceError) -> Error {
    Error(cause.to_string())
}

fn state(ws: &WorkspaceState) -> InPlaceEditState {
    let session = ws.awake_in_place();
    let levels = session.map_or(&[][..], |session| &session.levels);
    InPlaceEditState {
        levels: Some(levels.iter().map(|level| row(ws, level)).collect()),
    }
}

/// The component can have a new name since the edit started.
fn row(ws: &WorkspaceState, level: &InPlaceLevel) -> InPlaceEditLevel {
    let placed = ws.placed_component(level.owner, level.occurrence);
    let name = placed.map_or(&level.name, |placed| &placed.name);
    InPlaceEditLevel {
        assembly: level.owner.raw(),
        occurrence: level.occurrence,
        name: name.clone(),
        document: level.component.raw(),
    }
}
