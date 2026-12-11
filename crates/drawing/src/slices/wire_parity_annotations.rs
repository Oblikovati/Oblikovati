// SPDX-License-Identifier: GPL-2.0-only
//! Extended drawing markup annotation parity wire handlers (#4308).

use crate::{
    model::{
        DrawingAnnotationDefinition, DrawingDocument, DrawingMarkupAnnotation, DrawingMarkupKind,
    },
    slices::wire::{decode_json, encode_json, find_view, wire_err},
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DomainError;

pub(super) fn handle_add_cog(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddCoGMarkerArgs = decode_json(METHOD_DRAWING_ANNOTATIONS_ADD_CO_G, json)?;
    let markup = view_markup(
        doc,
        &args.view_name,
        &args.name,
        "COG",
        DrawingMarkupKind::CoG,
        "",
        4,
    )?;
    commit_markup(doc, markup)
}

pub(super) fn handle_add_center_marks(
    doc: &mut DrawingDocument,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddCenterMarksArgs = decode_json(METHOD_DRAWING_ANNOTATIONS_ADD_CENTER_MARKS, json)?;
    let markup = view_markup(
        doc,
        &args.view_name,
        "",
        "CM",
        DrawingMarkupKind::CenterMark,
        "",
        2,
    )?;
    let info = markup_info(&markup);
    let sheet = doc.active_sheet();
    doc.add_annotation_definition(sheet, DrawingAnnotationDefinition::Markup(Box::new(markup)))
        .map_err(|e| wire_err("addCenterMarks", e))?;
    encode_json(&CenterMarksResult {
        annotations: Some(vec![info]),
    })
}

pub(super) fn handle_add_balloon(
    doc: &mut DrawingDocument,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddBalloonArgs = decode_json(METHOD_DRAWING_ANNOTATIONS_ADD_BALLOON, json)?;
    if args.item <= 0 {
        return Err(wire_err(
            "addBalloon",
            format!("positive item number, got {}", args.item),
        ));
    }
    let has_leader = args.leader_xmm != 0.0 || args.leader_ymm != 0.0;
    let markup = DrawingMarkupAnnotation {
        name: next_ann_name(doc, &args.name, "BALLOON"),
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
    commit_markup(doc, markup)
}

pub(super) fn handle_add_hole_table(
    doc: &mut DrawingDocument,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddHoleTableArgs = decode_json(METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_TABLE, json)?;
    let view = find_view(doc, doc.active_sheet(), &args.view_name)?.clone();
    let markup = DrawingMarkupAnnotation {
        name: next_ann_name(doc, &args.name, "HT"),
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
    commit_markup(doc, markup)
}

pub(super) fn handle_add_hole_notes(
    doc: &mut DrawingDocument,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddHoleNotesArgs = decode_json(METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_NOTES, json)?;
    if !matches!(args.quantity.as_str(), "" | "perHole" | "combined") {
        return Err(wire_err(
            "addHoleNotes",
            format!("perHole|combined quantity, got {:?}", args.quantity),
        ));
    }
    let tag = if args.format.is_empty() {
        "Ø10 THRU"
    } else {
        &args.format
    };
    let markup = view_markup(
        doc,
        &args.view_name,
        &args.name,
        "HN",
        DrawingMarkupKind::HoleNotes,
        tag,
        2,
    )?;
    commit_markup(doc, markup)
}

pub(super) fn handle_add_chamfer_note(
    doc: &mut DrawingDocument,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddChamferNoteArgs = decode_json(METHOD_DRAWING_ANNOTATIONS_ADD_CHAMFER_NOTE, json)?;
    if args.edge_a.is_empty() || args.edge_b.is_empty() {
        return Err(wire_err("addChamferNote", "non-empty edgeA and edgeB"));
    }
    let markup = view_markup(
        doc,
        &args.view_name,
        &args.name,
        "CHAMFER",
        DrawingMarkupKind::ChamferNote,
        "C1.0 x 45°",
        2,
    )?;
    commit_markup(doc, markup)
}

pub(super) fn handle_add_bend_note(
    doc: &mut DrawingDocument,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddBendNoteArgs = decode_json(METHOD_DRAWING_ANNOTATIONS_ADD_BEND_NOTE, json)?;
    if args.bend_edge.is_empty() {
        return Err(wire_err("addBendNote", "non-empty bendEdge"));
    }
    let markup = view_markup(
        doc,
        &args.view_name,
        &args.name,
        "BEND",
        DrawingMarkupKind::BendNote,
        "UP 90° R2.0",
        2,
    )?;
    commit_markup(doc, markup)
}

fn view_markup(
    doc: &DrawingDocument,
    view_name: &str,
    requested: &str,
    prefix: &str,
    kind: DrawingMarkupKind,
    tag: &str,
    curve_count: usize,
) -> Result<DrawingMarkupAnnotation, DomainError> {
    let view = find_view(doc, doc.active_sheet(), view_name)?;
    Ok(DrawingMarkupAnnotation {
        name: next_ann_name(doc, requested, prefix),
        kind,
        view_name: view.name.clone(),
        position_mm: [view.center_x_mm, view.center_y_mm],
        leader_mm: [0.0, 0.0],
        tag: tag.to_owned(),
        item: 0,
        curve_count,
        row_count: 0,
        thread_count: 0,
    })
}

fn commit_markup(
    doc: &mut DrawingDocument,
    markup: DrawingMarkupAnnotation,
) -> Result<String, DomainError> {
    let info = markup_info(&markup);
    let sheet = doc.active_sheet();
    doc.add_annotation_definition(sheet, DrawingAnnotationDefinition::Markup(Box::new(markup)))
        .map_err(|e| wire_err("addAnnotation", e))?;
    encode_json(&AnnotationResult { annotation: info })
}

fn markup_info(markup: &DrawingMarkupAnnotation) -> DrawingAnnotationInfo {
    DrawingAnnotationInfo {
        name: markup.name.clone(),
        kind: markup.kind.wire_spelling().into(),
        view_name: markup.view_name.clone(),
        tag: markup.tag.clone(),
        curve_count: markup.curve_count as i64,
        row_count: markup.row_count as i64,
        thread_count: markup.thread_count as i64,
    }
}

fn next_ann_name(doc: &DrawingDocument, requested: &str, prefix: &str) -> String {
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
