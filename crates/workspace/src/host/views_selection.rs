// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `model.{select,selection,clearSelection,deselect}` served by
//! [`crate::WorkspaceHost`] (#4304).

use super::{decode_wire_arguments, encode_wire_reply};
use crate::{
    selection::{SelectionItem, SelectionKind},
    workspace_state::WorkspaceState,
};
use oblikovati_api::{Error, wire::*};
use oblikovati_foundation::DocumentId;

pub(super) const METHODS: &[&str] = &[
    METHOD_MODEL_SELECT,
    METHOD_MODEL_SELECTION,
    METHOD_MODEL_CLEAR_SELECTION,
    METHOD_MODEL_DESELECT,
];

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    match method {
        METHOD_MODEL_SELECT => Some(model_select(ws, request)),
        METHOD_MODEL_SELECTION => Some(encode_wire_reply(&selection_snapshot(ws))),
        METHOD_MODEL_CLEAR_SELECTION => Some(model_clear_selection(ws)),
        METHOD_MODEL_DESELECT => Some(model_deselect(ws, request)),
        _ => None,
    }
}

fn model_select(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SelectArgs = decode_wire_arguments(METHOD_MODEL_SELECT, request)?;
    let doc_id = ws.active_document_id().ok_or_else(|| {
        Error(format!(
            "model.select refs {:?}: expected an active open document to select in, got none",
            args.refs.as_deref().unwrap_or_default()
        ))
    })?;
    let is_add = args.mode.eq_ignore_ascii_case("add");
    let is_toggle = args.mode.eq_ignore_ascii_case("toggle");
    if !is_add && !is_toggle {
        ws.selection.clear();
    }
    for r in selection_items(ws, args.refs)? {
        apply_select_ref(ws, doc_id, r, is_toggle);
    }
    encode_wire_reply(&selection_snapshot(ws))
}

fn apply_select_ref(ws: &mut WorkspaceState, doc_id: DocumentId, r: String, is_toggle: bool) {
    let item = selection_item_from_ref(doc_id, r);
    if is_toggle {
        ws.selection.toggle(item);
    } else {
        let _ = ws.selection.add(item);
    }
}

fn model_clear_selection(ws: &mut WorkspaceState) -> Result<Vec<u8>, Error> {
    ws.selection.clear();
    encode_wire_reply(&selection_snapshot(ws))
}

fn model_deselect(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: DeselectArgs = decode_wire_arguments(METHOD_MODEL_DESELECT, request)?;
    let to_remove = selection_items(ws, args.refs)?;
    let kept: Vec<SelectionItem> = ws
        .selection
        .items()
        .iter()
        .filter(|it| !to_remove.contains(&it.reference_key))
        .cloned()
        .collect();
    ws.selection.clear();
    for item in kept {
        let _ = ws.selection.add(item);
    }
    encode_wire_reply(&selection_snapshot(ws))
}

/// The item texts of the window for the references of an add-in.
fn selection_items(ws: &WorkspaceState, refs: Option<Vec<String>>) -> Result<Vec<String>, Error> {
    let refs = refs.unwrap_or_default();
    let document = ws.active_document_id();
    let Some(part) = document.and_then(|document| ws.require_part(document).ok()) else {
        return Ok(refs);
    };
    let part = part.document();
    let items = part.sketches().selection_items(part.guid(), refs);
    items.map_err(|cause| Error(cause.to_string()))
}

fn selection_item_from_ref(doc_id: DocumentId, reference_key: String) -> SelectionItem {
    let kind = if reference_key.starts_with("face/") {
        SelectionKind::Face
    } else if reference_key.starts_with("edge/") {
        SelectionKind::Edge
    } else if reference_key.starts_with("vertex/") {
        SelectionKind::Vertex
    } else if reference_key.starts_with("body/") {
        SelectionKind::Body
    } else {
        SelectionKind::Any
    };
    SelectionItem {
        document: doc_id,
        kind,
        label: reference_key.clone(),
        reference_key,
    }
}

fn selection_snapshot(ws: &WorkspaceState) -> SelectionResult {
    let items = ws.selection.items();
    let kinds: Vec<i64> = items.iter().map(|i| selection_kind_code(i.kind)).collect();
    let refs: Vec<String> = items.iter().map(|i| i.reference_key.clone()).collect();
    SelectionResult {
        count: items.len() as i64,
        kinds: Some(kinds),
        refs: Some(refs),
    }
}

fn selection_kind_code(kind: SelectionKind) -> i64 {
    match kind {
        SelectionKind::Face => 1,
        SelectionKind::Edge => 2,
        SelectionKind::Vertex => 3,
        SelectionKind::Body => 4,
        _ => 0,
    }
}
