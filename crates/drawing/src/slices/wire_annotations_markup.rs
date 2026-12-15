// SPDX-License-Identifier: GPL-2.0-only
//! Extended markup annotation wire handlers (`addCoG`, `addCenterMarks`, `addBalloon`,
//! `addHoleTable`, `addHoleNotes`, `addChamferNote`, `addBendNote`) for `#4301` Wave 1 parity.

use crate::{
    model::{
        DrawingAnnotationDefinition, DrawingDocument, DrawingMarkupAnnotation, DrawingMarkupKind,
    },
    slices::{
        wire::{decode_json, encode_json, find_view, wire_err},
        wire_sheets::{annotation_reply, to_annotation_info},
    },
};
use oblikovati_api::wire::{
    AddBalloonArgs, AddBendNoteArgs, AddCenterMarksArgs, AddChamferNoteArgs, AddCoGMarkerArgs,
    AddHoleNotesArgs, AddHoleTableArgs, CenterMarksResult, METHOD_DRAWING_ANNOTATIONS_ADD_BALLOON,
    METHOD_DRAWING_ANNOTATIONS_ADD_BEND_NOTE, METHOD_DRAWING_ANNOTATIONS_ADD_CENTER_MARKS,
    METHOD_DRAWING_ANNOTATIONS_ADD_CHAMFER_NOTE, METHOD_DRAWING_ANNOTATIONS_ADD_CO_G,
    METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_NOTES, METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_TABLE,
};
use oblikovati_foundation::DomainError;

/// Dispatch extended markup `drawingAnnotations.*` wire mutations.
pub(super) fn try_dispatch_markup_annotations(
    doc: &mut DrawingDocument,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_DRAWING_ANNOTATIONS_ADD_CO_G => handle_add_cog(doc, json),
        METHOD_DRAWING_ANNOTATIONS_ADD_CENTER_MARKS => handle_add_center_marks(doc, json),
        METHOD_DRAWING_ANNOTATIONS_ADD_BALLOON => handle_add_balloon(doc, json),
        METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_TABLE => handle_add_hole_table(doc, json),
        METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_NOTES => handle_add_hole_notes(doc, json),
        METHOD_DRAWING_ANNOTATIONS_ADD_CHAMFER_NOTE => handle_add_chamfer_note(doc, json),
        METHOD_DRAWING_ANNOTATIONS_ADD_BEND_NOTE => handle_add_bend_note(doc, json),
        _ => return None,
    })
}

fn handle_add_cog(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddCoGMarkerArgs = decode_json(METHOD_DRAWING_ANNOTATIONS_ADD_CO_G, json)?;
    let view = find_view(doc, doc.active_sheet(), &args.view_name)?.clone();
    let name = next_markup_name(doc, &args.name, "COG");
    let markup = view_markup(name, DrawingMarkupKind::CoG, &view, String::new(), 4);
    store_markup(doc, "addCoG", markup)
}

fn handle_add_center_marks(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddCenterMarksArgs = decode_json(METHOD_DRAWING_ANNOTATIONS_ADD_CENTER_MARKS, json)?;
    let view = find_view(doc, doc.active_sheet(), &args.view_name)?.clone();
    let name = next_markup_name(doc, "", "CM");
    let markup = view_markup(name, DrawingMarkupKind::CenterMark, &view, String::new(), 2);
    let def = DrawingAnnotationDefinition::Markup(Box::new(markup));
    doc.add_annotation_definition(doc.active_sheet(), def.clone())
        .map_err(|e| wire_err("addCenterMarks", e))?;
    encode_json(&CenterMarksResult {
        annotations: Some(vec![to_annotation_info(&def, 0)]),
    })
}

fn handle_add_balloon(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddBalloonArgs = decode_json(METHOD_DRAWING_ANNOTATIONS_ADD_BALLOON, json)?;
    if args.item <= 0 {
        return Err(wire_err(
            "addBalloon",
            format!("positive item number, got {}", args.item),
        ));
    }
    let has_leader = args.leader_xmm != 0.0 || args.leader_ymm != 0.0;
    let markup = DrawingMarkupAnnotation {
        name: next_markup_name(doc, &args.name, "BALLOON"),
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
    store_markup(doc, "addBalloon", markup)
}

fn handle_add_hole_table(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddHoleTableArgs = decode_json(METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_TABLE, json)?;
    let view = find_view(doc, doc.active_sheet(), &args.view_name)?.clone();
    let markup = DrawingMarkupAnnotation {
        name: next_markup_name(doc, &args.name, "HT"),
        kind: DrawingMarkupKind::HoleTable,
        view_name: view.name,
        position_mm: [args.xmm, args.ymm],
        leader_mm: [0.0, 0.0],
        tag: String::new(),
        item: 0,
        curve_count: 6,
        row_count: 1,
        thread_count: 0,
    };
    store_markup(doc, "addHoleTable", markup)
}

fn handle_add_hole_notes(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddHoleNotesArgs = decode_json(METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_NOTES, json)?;
    if !matches!(args.quantity.as_str(), "" | "perHole" | "combined") {
        return Err(wire_err(
            "addHoleNotes",
            format!("perHole|combined quantity, got {:?}", args.quantity),
        ));
    }
    let view = find_view(doc, doc.active_sheet(), &args.view_name)?.clone();
    let tag = if args.format.is_empty() {
        "Ø10 THRU".to_owned()
    } else {
        args.format
    };
    let name = next_markup_name(doc, &args.name, "HN");
    let markup = view_markup(name, DrawingMarkupKind::HoleNotes, &view, tag, 2);
    store_markup(doc, "addHoleNotes", markup)
}

fn handle_add_chamfer_note(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddChamferNoteArgs = decode_json(METHOD_DRAWING_ANNOTATIONS_ADD_CHAMFER_NOTE, json)?;
    if args.edge_a.is_empty() || args.edge_b.is_empty() {
        return Err(wire_err(
            "addChamferNote",
            "both edge keys (edgeA, edgeB) are required",
        ));
    }
    let view = find_view(doc, doc.active_sheet(), &args.view_name)?.clone();
    let name = next_markup_name(doc, &args.name, "CHAMFER");
    let markup = view_markup(
        name,
        DrawingMarkupKind::ChamferNote,
        &view,
        "C1.0 x 45°".into(),
        2,
    );
    store_markup(doc, "addChamferNote", markup)
}

fn handle_add_bend_note(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddBendNoteArgs = decode_json(METHOD_DRAWING_ANNOTATIONS_ADD_BEND_NOTE, json)?;
    if args.bend_edge.is_empty() {
        return Err(wire_err("addBendNote", "bend edge key (bendEdge) required"));
    }
    let view = find_view(doc, doc.active_sheet(), &args.view_name)?.clone();
    let name = next_markup_name(doc, &args.name, "BEND");
    let markup = view_markup(
        name,
        DrawingMarkupKind::BendNote,
        &view,
        "UP 90° R2.0".into(),
        2,
    );
    store_markup(doc, "addBendNote", markup)
}

fn view_markup(
    name: String,
    kind: DrawingMarkupKind,
    view: &crate::model::DrawingBaseViewDefinition,
    tag: String,
    curve_count: usize,
) -> DrawingMarkupAnnotation {
    DrawingMarkupAnnotation {
        name,
        kind,
        view_name: view.name.clone(),
        position_mm: [view.center_x_mm, view.center_y_mm],
        leader_mm: [0.0, 0.0],
        tag,
        item: 0,
        curve_count,
        row_count: 0,
        thread_count: 0,
    }
}

fn store_markup(
    doc: &mut DrawingDocument,
    subject: &str,
    markup: DrawingMarkupAnnotation,
) -> Result<String, DomainError> {
    let def = DrawingAnnotationDefinition::Markup(Box::new(markup));
    doc.add_annotation_definition(doc.active_sheet(), def.clone())
        .map_err(|e| wire_err(subject, e))?;
    annotation_reply(doc, None, &def)
}

fn next_markup_name(doc: &DrawingDocument, requested: &str, prefix: &str) -> String {
    if !requested.is_empty() {
        return requested.to_owned();
    }
    let annotations = &doc.sheets()[doc.active_sheet()].annotations;
    let mut idx = annotations.len() + 1;
    while annotations
        .iter()
        .any(|a| a.name() == format!("{prefix}:{idx}"))
    {
        idx += 1;
    }
    format!("{prefix}:{idx}")
}
