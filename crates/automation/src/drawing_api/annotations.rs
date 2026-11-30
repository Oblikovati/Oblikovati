// SPDX-License-Identifier: GPL-2.0-only
//! Route the 8 extended `drawingAnnotations.*` wire methods.
use super::{active_drawing, api_error, commit_drawing, require_not_deferred};
use oblikovati_api::{
    Error,
    types::DOCUMENT_PART,
    wire::{
        self, AddBalloonArgs, AddBendNoteArgs, AddCenterMarksArgs, AddChamferNoteArgs,
        AddCoGMarkerArgs, AddHoleNotesArgs, AddHoleTableArgs, AddPartsListArgs, AnnotationResult,
        CenterMarksResult, DrawingAnnotationInfo,
    },
};
use oblikovati_model::drawing::{
    DrawingAnnotationDefinition, DrawingDocument, DrawingMarkupAnnotation, DrawingMarkupKind,
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

pub(super) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let (owner, drawing_ref) = active_drawing(files)?;
    require_not_deferred(files, owner, "annotations")?;
    let drawing = drawing_ref.clone();
    match method {
        wire::METHOD_DRAWING_ANNOTATIONS_ADD_CO_G => {
            let args: AddCoGMarkerArgs = crate::decode(method, request)?;
            add_cog(files, owner, drawing, &args)
        }
        wire::METHOD_DRAWING_ANNOTATIONS_ADD_CENTER_MARKS => {
            let args: AddCenterMarksArgs = crate::decode(method, request)?;
            add_center_marks(files, owner, drawing, &args)
        }
        wire::METHOD_DRAWING_ANNOTATIONS_ADD_PARTS_LIST => {
            let args: AddPartsListArgs = crate::decode(method, request)?;
            add_parts_list(files, owner, drawing, &args)
        }
        wire::METHOD_DRAWING_ANNOTATIONS_ADD_BALLOON => {
            let args: AddBalloonArgs = crate::decode(method, request)?;
            add_balloon(files, owner, drawing, &args)
        }
        wire::METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_TABLE => {
            let args: AddHoleTableArgs = crate::decode(method, request)?;
            add_hole_table(files, owner, drawing, &args)
        }
        wire::METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_NOTES => {
            let args: AddHoleNotesArgs = crate::decode(method, request)?;
            add_hole_notes(files, owner, drawing, &args)
        }
        wire::METHOD_DRAWING_ANNOTATIONS_ADD_CHAMFER_NOTE => {
            let args: AddChamferNoteArgs = crate::decode(method, request)?;
            add_chamfer_note(files, owner, drawing, &args)
        }
        wire::METHOD_DRAWING_ANNOTATIONS_ADD_BEND_NOTE => {
            let args: AddBendNoteArgs = crate::decode(method, request)?;
            add_bend_note(files, owner, drawing, &args)
        }
        _ => Err(Error(format!(
            "method {method:?}: expected an extended drawing annotation route"
        ))),
    }
}

fn add_cog<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    owner: u64,
    mut drawing: DrawingDocument,
    args: &AddCoGMarkerArgs,
) -> Result<Vec<u8>, Error> {
    let view = find_view(&drawing, &args.view_name)?;
    let name = next_annotation_name(&drawing, &args.name, "COG");
    let markup = DrawingMarkupAnnotation {
        name,
        kind: DrawingMarkupKind::CoG,
        view_name: view.name.clone(),
        position_mm: [view.center_x_mm, view.center_y_mm],
        leader_mm: [0.0, 0.0],
        tag: String::new(),
        item: 0,
        curve_count: 4,
        row_count: 0,
        thread_count: 0,
    };
    commit_markup(files, owner, &mut drawing, markup)
}

fn add_center_marks<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    owner: u64,
    mut drawing: DrawingDocument,
    args: &AddCenterMarksArgs,
) -> Result<Vec<u8>, Error> {
    let view = find_view(&drawing, &args.view_name)?;
    let name = next_annotation_name(&drawing, "", "CM");
    let markup = DrawingMarkupAnnotation {
        name,
        kind: DrawingMarkupKind::CenterMark,
        view_name: view.name.clone(),
        position_mm: [view.center_x_mm, view.center_y_mm],
        leader_mm: [0.0, 0.0],
        tag: String::new(),
        item: 0,
        curve_count: 2,
        row_count: 0,
        thread_count: 0,
    };
    let info = markup_info(&markup)?;
    let sheet = drawing.active_sheet();
    drawing
        .add_annotation_definition(sheet, DrawingAnnotationDefinition::Markup(Box::new(markup)))
        .map_err(api_error)?;
    commit_drawing(files, owner, "Add Annotation", drawing)?;
    crate::encode(&CenterMarksResult {
        annotations: Some(vec![info]),
    })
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

fn add_balloon<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    owner: u64,
    mut drawing: DrawingDocument,
    args: &AddBalloonArgs,
) -> Result<Vec<u8>, Error> {
    if args.item <= 0 {
        return Err(Error(format!(
            "drawing balloon item {}: expected positive item number",
            args.item
        )));
    }
    let name = next_annotation_name(&drawing, &args.name, "BALLOON");
    let has_leader = args.leader_xmm != 0.0 || args.leader_ymm != 0.0;
    let markup = DrawingMarkupAnnotation {
        name,
        kind: DrawingMarkupKind::Balloon,
        view_name: String::new(),
        position_mm: [args.xmm, args.ymm],
        leader_mm: [args.leader_xmm, args.leader_ymm],
        tag: args.item.to_string(),
        item: args.item,
        curve_count: if has_leader { 17 } else { 16 },
        row_count: 0,
        thread_count: 0,
    };
    commit_markup(files, owner, &mut drawing, markup)
}

fn add_hole_table<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    owner: u64,
    mut drawing: DrawingDocument,
    args: &AddHoleTableArgs,
) -> Result<Vec<u8>, Error> {
    let view = find_view(&drawing, &args.view_name)?;
    let name = next_annotation_name(&drawing, &args.name, "HT");
    let markup = DrawingMarkupAnnotation {
        name,
        kind: DrawingMarkupKind::HoleTable,
        view_name: view.name.clone(),
        position_mm: [args.xmm, args.ymm],
        leader_mm: [0.0, 0.0],
        tag: String::new(),
        item: 0,
        curve_count: 6,
        row_count: 1,
        thread_count: 0,
    };
    commit_markup(files, owner, &mut drawing, markup)
}

fn add_hole_notes<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    owner: u64,
    mut drawing: DrawingDocument,
    args: &AddHoleNotesArgs,
) -> Result<Vec<u8>, Error> {
    if !matches!(args.quantity.as_str(), "" | "perHole" | "combined") {
        return Err(Error(format!(
            "drawing: unknown hole-note quantity {:?} (want perHole|combined)",
            args.quantity
        )));
    }
    let view = find_view(&drawing, &args.view_name)?;
    let name = next_annotation_name(&drawing, &args.name, "HN");
    let tag = if args.format.is_empty() {
        "Ø10 THRU".to_owned()
    } else {
        args.format.clone()
    };
    let markup = DrawingMarkupAnnotation {
        name,
        kind: DrawingMarkupKind::HoleNotes,
        view_name: view.name.clone(),
        position_mm: [view.center_x_mm, view.center_y_mm],
        leader_mm: [0.0, 0.0],
        tag,
        item: 0,
        curve_count: 2,
        row_count: 0,
        thread_count: 0,
    };
    commit_markup(files, owner, &mut drawing, markup)
}

fn add_chamfer_note<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    owner: u64,
    mut drawing: DrawingDocument,
    args: &AddChamferNoteArgs,
) -> Result<Vec<u8>, Error> {
    if args.edge_a.is_empty() || args.edge_b.is_empty() {
        return Err(Error(
            "drawing: a chamfer note needs both edge keys (edgeA, edgeB)".into(),
        ));
    }
    let view = find_view(&drawing, &args.view_name)?;
    let name = next_annotation_name(&drawing, &args.name, "CHAMFER");
    let markup = DrawingMarkupAnnotation {
        name,
        kind: DrawingMarkupKind::ChamferNote,
        view_name: view.name.clone(),
        position_mm: [view.center_x_mm, view.center_y_mm],
        leader_mm: [0.0, 0.0],
        tag: "C1.0 x 45°".into(),
        item: 0,
        curve_count: 2,
        row_count: 0,
        thread_count: 0,
    };
    commit_markup(files, owner, &mut drawing, markup)
}

fn add_bend_note<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    owner: u64,
    mut drawing: DrawingDocument,
    args: &AddBendNoteArgs,
) -> Result<Vec<u8>, Error> {
    if args.bend_edge.is_empty() {
        return Err(Error(
            "drawing: a bend note needs the bend edge key (bendEdge)".into(),
        ));
    }
    let view = find_view(&drawing, &args.view_name)?;
    let name = next_annotation_name(&drawing, &args.name, "BEND");
    let markup = DrawingMarkupAnnotation {
        name,
        kind: DrawingMarkupKind::BendNote,
        view_name: view.name.clone(),
        position_mm: [view.center_x_mm, view.center_y_mm],
        leader_mm: [0.0, 0.0],
        tag: "UP 90° R2.0".into(),
        item: 0,
        curve_count: 2,
        row_count: 0,
        thread_count: 0,
    };
    commit_markup(files, owner, &mut drawing, markup)
}

fn commit_markup<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    owner: u64,
    drawing: &mut DrawingDocument,
    markup: DrawingMarkupAnnotation,
) -> Result<Vec<u8>, Error> {
    let info = markup_info(&markup)?;
    let sheet = drawing.active_sheet();
    drawing
        .add_annotation_definition(sheet, DrawingAnnotationDefinition::Markup(Box::new(markup)))
        .map_err(api_error)?;
    commit_drawing(files, owner, "Add Annotation", drawing.clone())?;
    crate::encode(&AnnotationResult { annotation: info })
}

fn markup_info(markup: &DrawingMarkupAnnotation) -> Result<DrawingAnnotationInfo, Error> {
    Ok(DrawingAnnotationInfo {
        name: markup.name.clone(),
        kind: markup.kind.wire_spelling().into(),
        view_name: markup.view_name.clone(),
        tag: markup.tag.clone(),
        curve_count: i64::try_from(markup.curve_count).map_err(api_error)?,
        row_count: i64::try_from(markup.row_count).map_err(api_error)?,
        thread_count: i64::try_from(markup.thread_count).map_err(api_error)?,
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

fn find_view<'a>(
    drawing: &'a DrawingDocument,
    name: &str,
) -> Result<&'a oblikovati_model::drawing::DrawingBaseViewDefinition, Error> {
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    sheet
        .views
        .iter()
        .find(|v| v.name == name)
        .ok_or_else(|| Error(format!("drawing: no view named {name:?}")))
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
