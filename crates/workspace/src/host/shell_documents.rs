// SPDX-License-Identifier: GPL-2.0-only
//! Document-level shell extensions: batch-save, save-copy-as, properties,
//! and display settings wire handlers for [`crate::WorkspaceHost`].

use super::{decode_wire_arguments, encode_wire_reply};
use crate::{workspace::Workspace, workspace_state::WorkspaceState};
use oblikovati_api::{Error, wire::*};
use oblikovati_foundation::{DocumentId, GuidSource};
use oblikovati_storage::DocumentFiles;

pub(super) const METHODS: &[&str] = &[
    METHOD_DOCUMENT_GET_DISPLAY_SETTINGS,
    METHOD_DOCUMENT_SET_DISPLAY_SETTINGS,
];

pub(super) fn try_dispatch<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    _guids: &mut dyn GuidSource,
    _version: &str,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    match method {
        _ => try_dispatch_state(&mut ws.state, method, request),
    }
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
    let settings = ws
        .shell
        .stores
        .document_display_settings
        .get(&id)
        .cloned()
        .unwrap_or_default();
    encode_wire_reply(&settings)
}

fn set_display_settings(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetDisplaySettingsArgs =
        decode_wire_arguments(METHOD_DOCUMENT_SET_DISPLAY_SETTINGS, request)?;
    let id = resolve_display_doc(ws, &args.document, METHOD_DOCUMENT_SET_DISPLAY_SETTINGS)?;
    ws.shell
        .stores
        .document_display_settings
        .insert(id, args.settings.clone());
    encode_wire_reply(&args.settings)
}
