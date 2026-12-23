// SPDX-License-Identifier: GPL-2.0-only
//! Document-level shell extensions: batch-save, save-copy-as, properties,
//! and display settings wire handlers for [`crate::WorkspaceHost`].

use super::{
    commands_camera::check_new_window, decode_wire_arguments, encode_wire_reply,
    option_checks::refuse_unused_changes,
};
use crate::{workspace::Workspace, workspace_state::WorkspaceState};
use oblikovati_api::{
    Error,
    types::{DEFAULT_DISPLAY_MODE_SOURCE, OVERRIDE_DISPLAY_MODE_SOURCE},
    wire::*,
};
use oblikovati_foundation::{DocumentId, GuidSource};
use oblikovati_storage::DocumentFiles;

pub(super) const METHODS: &[&str] = &[
    METHOD_DOCUMENT_GET_DISPLAY_SETTINGS,
    METHOD_DOCUMENT_SET_DISPLAY_SETTINGS,
];

/// The settings that have an effect: a new window of the document uses them.
const NEW_WINDOW_FIELDS: [&str; 3] = [
    "displayModeSource",
    "newWindowDisplayMode",
    "newWindowProjection",
];

pub(super) fn try_dispatch<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    _guids: &mut dyn GuidSource,
    _version: &str,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    try_dispatch_state(&mut ws.state, method, request)
}

fn try_dispatch_state(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_DOCUMENT_GET_DISPLAY_SETTINGS => get_display_settings(ws, request),
        METHOD_DOCUMENT_SET_DISPLAY_SETTINGS => set_display_settings(ws, request),
        _ => return None,
    })
}

/// Resolve an optional document id (`0` means active document) for shell wire methods.
pub(super) fn resolve_document_id(
    ws: &WorkspaceState,
    raw: u64,
    method: &str,
) -> Result<DocumentId, Error> {
    if raw != 0 {
        let id = DocumentId::new(raw).map_err(|e| Error(e.to_string()))?;
        if ws.documents.contains_key(&id) {
            return Ok(id);
        }
        return Err(Error(format!(
            "{method}: document id {raw}: expected an open document id"
        )));
    }
    ws.active_document_id().ok_or_else(|| {
        Error(format!(
            "{method}: document id {raw} (no active document): expected an open active document"
        ))
    })
}

fn resolve_display_doc(ws: &WorkspaceState, raw: &str, method: &str) -> Result<DocumentId, Error> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return ws.active_document_id().ok_or_else(|| {
            Error(format!(
                "{method}: document id {raw:?} (no active document): expected an open active document"
            ))
        });
    }
    let parsed: u64 = trimmed.parse().map_err(|_| {
        Error(format!(
            "{method}: document id {trimmed:?}: expected unsigned integer document id"
        ))
    })?;
    resolve_document_id(ws, parsed, method)
}

fn get_display_settings(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: GetDisplaySettingsArgs =
        decode_wire_arguments(METHOD_DOCUMENT_GET_DISPLAY_SETTINGS, request)?;
    let id = resolve_display_doc(ws, &args.document, METHOD_DOCUMENT_GET_DISPLAY_SETTINGS)?;
    encode_wire_reply(&ws.document_window_settings(id))
}

fn set_display_settings(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetDisplaySettingsArgs =
        decode_wire_arguments(METHOD_DOCUMENT_SET_DISPLAY_SETTINGS, request)?;
    let id = resolve_display_doc(ws, &args.document, METHOD_DOCUMENT_SET_DISPLAY_SETTINGS)?;
    let now = ws.document_window_settings(id);
    let method = METHOD_DOCUMENT_SET_DISPLAY_SETTINGS;
    refuse_unused_changes(method, (&now, &args.settings), &NEW_WINDOW_FIELDS)?;
    check_window_settings(method, &now, &args.settings)?;
    let own = &mut ws.shell.stores.document_display_settings;
    own.insert(id, args.settings);
    encode_wire_reply(&ws.document_window_settings(id))
}

/// Own values need the source "override"; without it, the values of the application stay.
fn check_window_settings(
    method: &str,
    now: &DisplaySettingsView,
    wanted: &DisplaySettingsView,
) -> Result<(), Error> {
    let first =
        |view: &DisplaySettingsView| (view.new_window_display_mode, view.new_window_projection);
    let source = wanted.display_mode_source;
    let unchanged = source == DEFAULT_DISPLAY_MODE_SOURCE && first(wanted) == first(now);
    if source != OVERRIDE_DISPLAY_MODE_SOURCE && !unchanged {
        return Err(Error(format!(
            "{method}: displayModeSource {}: expected {} for own values of the document, or {} \
             with the values of the application",
            source.0, OVERRIDE_DISPLAY_MODE_SOURCE.0, DEFAULT_DISPLAY_MODE_SOURCE.0
        )));
    }
    check_new_window(method, first(wanted))
}
