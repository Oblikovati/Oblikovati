// SPDX-License-Identifier: GPL-2.0-only
//! Assembly and Drawing wire routing for [`crate::WorkspaceHost`].

use crate::{session::OpenDocument, workspace_state::WorkspaceState};
use oblikovati_api::{Error, wire::*};
use oblikovati_assembly::{ASSEMBLY_COMMAND_METHODS, AssemblyCommandSlice};
use oblikovati_drawing::{DRAWING_COMMAND_METHODS, DrawingCommandSlice};
use oblikovati_foundation::DocumentId;
use oblikovati_part::EvaluatedPart;
use std::sync::Arc;

pub(super) const EXTRA_METHODS: &[&str] = &[
    METHOD_ASSEMBLY_OCCURRENCES,
    METHOD_DRAWING_LIST_SHEETS,
    METHOD_DRAWING_ADD_SHEET,
    METHOD_DRAWING_REMOVE_SHEET,
    METHOD_DRAWING_SET_ACTIVE_SHEET,
    METHOD_DRAWING_SET_TITLE_BLOCK,
    METHOD_DRAWING_SET_SHEET_REVISION,
    METHOD_DRAWING_ADD_DEFAULT_BORDER,
    METHOD_DRAWING_VIEWS_LIST,
    METHOD_DRAWING_SET_MODEL_REFERENCE,
    METHOD_DRAWING_STYLES_LIST_STANDARDS,
    METHOD_DRAWING_STYLES_GET_ACTIVE_STYLE,
    METHOD_DRAWING_STYLES_SET_STANDARD,
    METHOD_DRAWING_ANNOTATIONS_ADD_NOTE,
    METHOD_DRAWING_ANNOTATIONS_ADD_CENTERLINES,
    METHOD_DRAWING_ANNOTATIONS_LIST,
    METHOD_DRAWING_ANNOTATIONS_DELETE,
];

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    if method == METHOD_ASSEMBLY_OCCURRENCES || ASSEMBLY_COMMAND_METHODS.contains(&method) {
        return Some(dispatch_assembly(ws, method, request));
    }
    if DRAWING_COMMAND_METHODS.contains(&method) || is_drawing_extra(method) {
        return Some(dispatch_drawing(ws, method, request));
    }
    None
}

fn is_drawing_extra(method: &str) -> bool {
    matches!(
        method,
        METHOD_DRAWING_LIST_SHEETS
            | METHOD_DRAWING_ADD_SHEET
            | METHOD_DRAWING_REMOVE_SHEET
            | METHOD_DRAWING_SET_ACTIVE_SHEET
            | METHOD_DRAWING_SET_TITLE_BLOCK
            | METHOD_DRAWING_SET_SHEET_REVISION
            | METHOD_DRAWING_ADD_DEFAULT_BORDER
            | METHOD_DRAWING_VIEWS_LIST
            | METHOD_DRAWING_SET_MODEL_REFERENCE
            | METHOD_DRAWING_STYLES_LIST_STANDARDS
            | METHOD_DRAWING_STYLES_GET_ACTIVE_STYLE
            | METHOD_DRAWING_STYLES_SET_STANDARD
            | METHOD_DRAWING_ANNOTATIONS_ADD_NOTE
            | METHOD_DRAWING_ANNOTATIONS_ADD_CENTERLINES
            | METHOD_DRAWING_ANNOTATIONS_LIST
            | METHOD_DRAWING_ANNOTATIONS_DELETE
    )
}

fn is_drawing_read_only(method: &str) -> bool {
    matches!(
        method,
        METHOD_DRAWING_LIST_SHEETS
            | METHOD_DRAWING_VIEWS_LIST
            | METHOD_DRAWING_ANNOTATIONS_LIST
            | METHOD_DRAWING_STYLES_LIST_STANDARDS
            | METHOD_DRAWING_STYLES_GET_ACTIVE_STYLE
    )
}

fn assembly_mutates_references(method: &str) -> bool {
    matches!(
        method,
        METHOD_ASSEMBLY_PLACE
            | METHOD_ASSEMBLY_PLACE_BY_DEFINITION
            | METHOD_ASSEMBLY_PLACE_BY_DEFINITION_BATCH
            | METHOD_ASSEMBLY_REPLACE
            | METHOD_ASSEMBLY_REMOVE
    )
}

fn dispatch_assembly(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let id = active_assembly_id(ws)?;
    let json = request_str(request)?;
    if method == METHOD_ASSEMBLY_OCCURRENCES {
        let doc = ws
            .document(id)
            .and_then(OpenDocument::as_assembly)
            .expect("checked assembly")
            .document();
        let reply = AssemblyCommandSlice::dispatch_query(doc, method, json)
            .map_err(|e| Error(e.to_string()))?;
        return Ok(reply.into_bytes());
    }
    let (reply, _) = ws
        .edit_assembly(id, method, |doc| {
            AssemblyCommandSlice::dispatch_wire(doc, method, json)
        })
        .map_err(|e| Error(e.to_string()))?;
    if assembly_mutates_references(method) {
        ws.relink_document_references(id);
    }
    Ok(reply.into_bytes())
}

fn dispatch_drawing(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let id = active_drawing_id(ws)?;
    let json = request_str(request)?;
    let source_part = resolve_drawing_source_part(ws, id)?;
    if is_drawing_read_only(method) {
        let doc = ws
            .document(id)
            .and_then(OpenDocument::as_drawing)
            .expect("checked drawing")
            .document();
        let reply = DrawingCommandSlice::dispatch_query(doc, source_part.as_deref(), method, json)
            .map_err(|e| Error(e.to_string()))?;
        return Ok(reply.into_bytes());
    }
    let (reply, _) = ws
        .edit_drawing(id, method, |doc| {
            DrawingCommandSlice::dispatch_wire(doc, source_part.as_deref(), method, json)
        })
        .map_err(|e| Error(e.to_string()))?;
    if method == METHOD_DRAWING_SET_MODEL_REFERENCE {
        ws.relink_document_references(id);
    }
    Ok(reply.into_bytes())
}

fn resolve_drawing_source_part(
    ws: &mut WorkspaceState,
    drawing_id: DocumentId,
) -> Result<Option<Arc<EvaluatedPart>>, Error> {
    let Some(src) = ws.dependencies().primary_source_of(drawing_id) else {
        return Ok(None);
    };
    let needs_eval = ws
        .document(src)
        .and_then(OpenDocument::as_part)
        .is_some_and(|session| {
            ws.dependencies().part_snapshot(src).is_none() || session.requires_update()
        });
    if needs_eval {
        let _ = ws.evaluate_part(src).map_err(|e| Error(e.to_string()))?;
    }
    Ok(ws.dependencies().part_snapshot(src).cloned())
}

fn active_assembly_id(ws: &WorkspaceState) -> Result<DocumentId, Error> {
    let id = ws
        .active_document_id()
        .ok_or_else(|| Error("assembly: no active document".into()))?;
    if ws
        .document(id)
        .and_then(OpenDocument::as_assembly)
        .is_none()
    {
        return Err(Error(
            "assembly: active document must be an Assembly".into(),
        ));
    }
    Ok(id)
}

fn active_drawing_id(ws: &WorkspaceState) -> Result<DocumentId, Error> {
    let id = ws
        .active_document_id()
        .ok_or_else(|| Error("drawing: no active document".into()))?;
    if ws.document(id).and_then(OpenDocument::as_drawing).is_none() {
        return Err(Error("drawing: active document must be a Drawing".into()));
    }
    Ok(id)
}

fn request_str(request: &[u8]) -> Result<&str, Error> {
    if request.is_empty() {
        return Ok("{}");
    }
    std::str::from_utf8(request).map_err(|e| Error(format!("invalid UTF-8 wire JSON: {e}")))
}
