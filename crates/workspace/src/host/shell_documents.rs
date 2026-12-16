// SPDX-License-Identifier: GPL-2.0-only
//! Document-level display settings and sketch settings wire handlers for [`crate::WorkspaceHost`].

use super::{decode_wire_arguments, encode_wire_reply};
use crate::{workspace::Workspace, workspace_state::WorkspaceState};
use oblikovati_api::{Error, types::SketchSettings, wire::*};
use oblikovati_foundation::{DocumentId, GuidSource};
use oblikovati_storage::DocumentFiles;

pub(super) const METHODS: &[&str] = &[
    METHOD_DOCUMENT_GET_DISPLAY_SETTINGS,
    METHOD_DOCUMENT_SET_DISPLAY_SETTINGS,
    METHOD_DOCUMENT_GET_SKETCH_SETTINGS,
    METHOD_DOCUMENT_SET_SKETCH_SETTINGS,
];

pub(super) fn try_dispatch<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    _guids: &mut dyn GuidSource,
    _version: &str,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_DOCUMENT_GET_DISPLAY_SETTINGS => get_display_settings(&ws.state, request),
        METHOD_DOCUMENT_SET_DISPLAY_SETTINGS => set_display_settings(&mut ws.state, request),
        METHOD_DOCUMENT_GET_SKETCH_SETTINGS => get_sketch_settings(&ws.state, request),
        METHOD_DOCUMENT_SET_SKETCH_SETTINGS => set_sketch_settings(&mut ws.state, request),
        _ => return None,
    })
}

fn resolve_doc_id(ws: &WorkspaceState, raw: u64, method: &str) -> Result<DocumentId, Error> {
    if raw != 0 {
        let id = DocumentId::new(raw).map_err(|e| Error(e.to_string()))?;
        if ws.documents.contains_key(&id) {
            return Ok(id);
        }
        return Err(Error(format!("{method}: unknown document id {raw}")));
    }
    ws.active_document_id()
        .ok_or_else(|| Error(format!("{method}: no active document")))
}

fn resolve_display_doc(ws: &WorkspaceState, raw: &str, method: &str) -> Result<DocumentId, Error> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return ws
            .active_document_id()
            .ok_or_else(|| Error(format!("{method}: no active document")));
    }
    let parsed: u64 = trimmed
        .parse()
        .map_err(|_| Error(format!("{method}: invalid document id {trimmed:?}")))?;
    resolve_doc_id(ws, parsed, method)
}

fn get_display_settings(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: GetDisplaySettingsArgs =
        decode_wire_arguments(METHOD_DOCUMENT_GET_DISPLAY_SETTINGS, request)?;
    let id = resolve_display_doc(ws, &args.document, METHOD_DOCUMENT_GET_DISPLAY_SETTINGS)?;
    let settings = ws
        .shell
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
        .document_display_settings
        .insert(id, args.settings.clone());
    encode_wire_reply(&args.settings)
}

fn get_sketch_settings(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: GetSketchSettingsArgs =
        decode_wire_arguments(METHOD_DOCUMENT_GET_SKETCH_SETTINGS, request)?;
    let id = resolve_doc_id(ws, args.document, METHOD_DOCUMENT_GET_SKETCH_SETTINGS)?;
    let settings = ws
        .shell
        .document_sketch_settings
        .get(&id)
        .cloned()
        .unwrap_or_else(SketchSettings::default);
    encode_wire_reply(&SketchSettingsResult { settings })
}

fn set_sketch_settings(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetSketchSettingsArgs =
        decode_wire_arguments(METHOD_DOCUMENT_SET_SKETCH_SETTINGS, request)?;
    let id = resolve_doc_id(ws, args.document, METHOD_DOCUMENT_SET_SKETCH_SETTINGS)?;
    ws.shell
        .document_sketch_settings
        .insert(id, args.settings.clone());
    encode_wire_reply(&SketchSettingsResult {
        settings: args.settings,
    })
}
