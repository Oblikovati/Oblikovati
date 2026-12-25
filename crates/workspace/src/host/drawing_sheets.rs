// SPDX-License-Identifier: GPL-2.0-only
//! The `drawing.*` methods that need more than one drawing or a file of the user: copy and paste of
//! a sheet (#4427), and a custom table with the rows of a file (#4399).

use super::assembly_drawing::{active_drawing_id, request_str};
use crate::{workspace::Workspace, workspace_drawing_commit::table_source};
use oblikovati_api::{
    Error,
    wire::{
        CopySheetArgs, METHOD_DRAWING_ANNOTATIONS_ADD_CUSTOM_TABLE, METHOD_DRAWING_COPY_SHEET,
        METHOD_DRAWING_PASTE_SHEET,
    },
};
use oblikovati_drawing::DrawingCommandSlice;
use oblikovati_storage::DocumentFiles;

pub(super) const METHODS: &[&str] = &[METHOD_DRAWING_COPY_SHEET, METHOD_DRAWING_PASTE_SHEET];

type Reply = Result<Vec<u8>, Error>;

pub(super) fn try_dispatch<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    method: &str,
    request: &[u8],
) -> Option<Reply> {
    match method {
        METHOD_DRAWING_COPY_SHEET => Some(copy_sheet(ws, request)),
        METHOD_DRAWING_PASTE_SHEET => Some(paste_sheet(ws)),
        METHOD_DRAWING_ANNOTATIONS_ADD_CUSTOM_TABLE => add_linked_table(ws, request).transpose(),
        _ => None,
    }
}

fn copy_sheet<F: DocumentFiles>(ws: &mut Workspace<F>, request: &[u8]) -> Reply {
    let args: CopySheetArgs = super::decode_wire_arguments(METHOD_DRAWING_COPY_SHEET, request)?;
    let id = active_drawing_id(&ws.state)?;
    let drawing = ws.state.require_drawing(id).map_err(refusal)?.document();
    let sheet = drawing
        .named_or_active_sheet(&args.sheet)
        .map_err(refusal)?;
    let reply = DrawingCommandSlice::sheet_reply(drawing, sheet).map_err(refusal)?;
    ws.copy_drawing_sheet(id, sheet).map_err(refusal)?;
    Ok(reply.into_bytes())
}

fn paste_sheet<F: DocumentFiles>(ws: &mut Workspace<F>) -> Reply {
    let id = active_drawing_id(&ws.state)?;
    let name = ws.paste_drawing_sheet(id).map_err(refusal)?;
    let drawing = ws.state.require_drawing(id).map_err(refusal)?.document();
    let sheet = drawing.sheet_index(&name).map_err(refusal)?;
    let reply = DrawingCommandSlice::sheet_reply(drawing, sheet).map_err(refusal)?;
    Ok(reply.into_bytes())
}

/// `None` for a table with its own cells, which needs no file.
fn add_linked_table<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    request: &[u8],
) -> Result<Option<Vec<u8>>, Error> {
    let json = request_str(request)?;
    let file = DrawingCommandSlice::custom_table_file(json).map_err(refusal)?;
    let Some(file) = file else {
        return Ok(None);
    };
    let id = active_drawing_id(&ws.state)?;
    let content = table_source(ws, &file).map_err(refusal)?;
    let method = METHOD_DRAWING_ANNOTATIONS_ADD_CUSTOM_TABLE;
    let added = ws.state.edit_drawing(id, method, |drawing| {
        DrawingCommandSlice::add_linked_table(drawing, json, &content)
    });
    let (reply, _) = added.map_err(refusal)?;
    Ok(Some(reply.into_bytes()))
}

fn refusal(cause: impl std::fmt::Display) -> Error {
    Error(cause.to_string())
}
