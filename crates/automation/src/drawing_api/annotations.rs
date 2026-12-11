// SPDX-License-Identifier: GPL-2.0-only
//! Route the 8 extended `drawingAnnotations.*` wire methods, delegating markup annotations to `oblikovati-drawing` (#4308).
use super::{active_drawing, api_error, commit_drawing, require_not_deferred};
use oblikovati_api::{
    Error,
    types::DOCUMENT_PART,
    wire::{self, AddPartsListArgs, AnnotationResult, DrawingAnnotationInfo},
};
use oblikovati_drawing::DrawingCommandSlice;
use oblikovati_model::drawing::{DrawingAnnotationDefinition, DrawingDocument};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

pub(super) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let (owner, drawing_ref) = active_drawing(files)?;
    require_not_deferred(files, owner, "annotations")?;
    let mut drawing = drawing_ref.clone();
    if method == wire::METHOD_DRAWING_ANNOTATIONS_ADD_PARTS_LIST {
        let args: AddPartsListArgs = crate::decode(method, request)?;
        return add_parts_list(files, owner, drawing, &args);
    }
    let req_str = if request.is_empty() {
        "{}"
    } else {
        std::str::from_utf8(request).map_err(|e| Error(format!("{method}: invalid UTF-8: {e}")))?
    };
    let reply = DrawingCommandSlice::dispatch_wire(&mut drawing, None, method, req_str)
        .map_err(|e| Error(e.to_string()))?;
    commit_drawing(files, owner, "Add Annotation", drawing)?;
    Ok(reply.into_bytes())
}

fn add_parts_list<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    owner: u64,
    mut drawing: DrawingDocument,
    args: &AddPartsListArgs,
) -> Result<Vec<u8>, Error> {
    let name = next_annotation_name(&drawing, &args.name, "PL");
    let def =
        DrawingAnnotationDefinition::parts_list(&name, [args.xmm, args.ymm]).map_err(api_error)?;
    let sheet = drawing.active_sheet();
    drawing
        .add_annotation_definition(sheet, def)
        .map_err(api_error)?;
    let (curves, rows) = parts_list_metrics(files, owner, &drawing, &name)?;
    commit_drawing(files, owner, "Add Annotation", drawing)?;
    crate::encode(&AnnotationResult {
        annotation: DrawingAnnotationInfo {
            name,
            kind: "partsList".into(),
            curve_count: i64::try_from(curves).map_err(api_error)?,
            row_count: i64::try_from(rows).map_err(api_error)?,
            ..Default::default()
        },
    })
}

fn parts_list_metrics<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    owner: u64,
    drawing: &DrawingDocument,
    name: &str,
) -> Result<(usize, usize), Error> {
    let reference = drawing.model_reference();
    let source = match files.drawing_reference(owner, reference) {
        Some(id) => Some(id),
        None => files
            .resolve_parameter_source(reference)
            .map_err(api_error)?,
    };
    if let Some(source) = source
        && files.document_type(source).map_err(api_error)? == DOCUMENT_PART
    {
        let tables = crate::part_drawing_parts_lists(files, source, drawing)?;
        if let Some((_, table)) = tables.iter().find(|(n, _)| n == name) {
            return Ok((table.lines.len(), table.row_count));
        }
    }
    Ok((0, 0))
}

fn next_annotation_name(drawing: &DrawingDocument, requested: &str, prefix: &str) -> String {
    if !requested.is_empty() {
        return requested.to_owned();
    }
    let annotations = &drawing.sheets()[drawing.active_sheet()].annotations;
    let mut idx = annotations.len() + 1;
    while annotations
        .iter()
        .any(|a| a.name() == format!("{prefix}:{idx}"))
    {
        idx += 1;
    }
    format!("{prefix}:{idx}")
}
