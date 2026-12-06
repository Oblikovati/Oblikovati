// SPDX-License-Identifier: GPL-2.0-only
//! Assembly and Drawing wire routing for [`crate::WorkspaceHost`].

use crate::{session::OpenDocument, workspace::Workspace};
use oblikovati_api::{Error, wire::*};
use oblikovati_assembly::{ASSEMBLY_COMMAND_METHODS, AssemblyCommandSlice};
use oblikovati_drawing::{DRAWING_COMMAND_METHODS, DrawingCommandSlice};
use oblikovati_foundation::DocumentId;
use oblikovati_storage::DocumentFiles;

pub(super) const QUERY_METHODS: &[&str] = &[
    METHOD_ASSEMBLY_OCCURRENCES,
    METHOD_DRAWING_LIST_SHEETS,
    METHOD_DRAWING_VIEWS_LIST,
    METHOD_DRAWING_ANNOTATIONS_LIST,
    METHOD_DRAWING_SET_MODEL_REFERENCE,
    METHOD_DRAWING_STYLES_SET_STANDARD,
];

pub(super) fn try_dispatch<F: DocumentFiles>(
    ws: &mut Workspace<F>,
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
            | METHOD_DRAWING_VIEWS_LIST
            | METHOD_DRAWING_ANNOTATIONS_LIST
            | METHOD_DRAWING_SET_MODEL_REFERENCE
            | METHOD_DRAWING_STYLES_SET_STANDARD
    )
}

fn dispatch_assembly<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let id = active_assembly_id(ws)?;
    let json = request_str(request)?;
    let (reply, _) = ws
        .edit_assembly(id, method, |doc| {
            AssemblyCommandSlice::dispatch_wire(doc, method, json)
        })
        .map_err(|e| Error(e.to_string()))?;
    Ok(reply.into_bytes())
}

fn dispatch_drawing<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let id = active_drawing_id(ws)?;
    let json = request_str(request)?;
    let source_part = ws
        .dependencies()
        .primary_source_of(id)
        .and_then(|src| ws.dependencies().part_snapshot(src))
        .cloned();
    let (reply, _) = ws
        .edit_drawing(id, method, |doc| {
            DrawingCommandSlice::dispatch_wire(doc, source_part.as_deref(), method, json)
        })
        .map_err(|e| Error(e.to_string()))?;
    Ok(reply.into_bytes())
}

fn active_assembly_id<F: DocumentFiles>(ws: &Workspace<F>) -> Result<DocumentId, Error> {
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

fn active_drawing_id<F: DocumentFiles>(ws: &Workspace<F>) -> Result<DocumentId, Error> {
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
