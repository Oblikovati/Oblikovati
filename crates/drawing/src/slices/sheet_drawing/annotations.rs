// SPDX-License-Identifier: GPL-2.0-only
//! The notes, the symbols, and the tables of a sheet.

use super::{
    SheetPen, TEXT_HEIGHT_MM, centred_text, circle, general_table, lines, text_at,
    text_notes::{leader_text, text_note},
};
use crate::model::{
    DrawingAnnotationDefinition, DrawingCenterlines, DrawingDocument, DrawingMarkupAnnotation,
    DrawingMarkupKind, DrawingSheetRecipe, DrawingTablePresentation,
};
use crate::slices::DrawingSheetModel;
use oblikovati_foundation::SheetInk;
use std::collections::BTreeMap;

const INK: SheetInk = SheetInk::Annotation;
const BALLOON_RADIUS_MM: f64 = 5.0;
pub(super) const MARK_MM: f64 = 2.0;
/// The scallops of a revision cloud are much larger than this step.
const CLOUD_STEP_MM: f64 = 0.1;
/// The space between two lines of text, in text heights.
pub(in crate::slices) const LINE_PITCH: f64 = 1.5;

/// The corners of the curves of each view.
pub(super) type ViewBounds = BTreeMap<String, [[f64; 2]; 2]>;

/// Draw all the annotations of a sheet. The dimensions follow the model, thus their caller
/// draws them.
pub(in crate::slices) fn draw_annotations(
    pen: &mut dyn SheetPen,
    doc: &DrawingDocument,
    sheet: usize,
    views: &ViewBounds,
) {
    use DrawingAnnotationDefinition as A;
    for annotation in &doc.sheets()[sheet].annotations {
        match annotation {
            A::Centerlines { view_name, .. } => centerlines(pen, views.get(view_name)),
            A::OrdinateDimension(_) | A::OrdinateOrigin(_) => {}
            A::TextNote(note) => text_note(pen, (doc, sheet), note),
            A::LeaderText(leader) => leader_text(pen, (doc, sheet), leader),
            A::Markup(markup) => draw_markup(pen, markup),
            A::GeneralTable(table) => general_table::draw(pen, table),
            other => draw_symbol(pen, doc, sheet, other),
        }
    }
}

/// The parts lists show the rows that the model has now; without rows only the headings.
pub(in crate::slices) fn draw_parts_lists(
    pen: &mut dyn SheetPen,
    sheet: &DrawingSheetRecipe,
    model: &DrawingSheetModel<'_>,
) {
    let rows = model.parts.as_deref().unwrap_or_default();
    let tables = sheet.annotations.iter();
    for table in tables.filter_map(|annotation| annotation.parts_list_presentation(rows)) {
        draw_table(pen, &table);
    }
}

fn draw_symbol(
    pen: &mut dyn SheetPen,
    doc: &DrawingDocument,
    sheet: usize,
    annotation: &DrawingAnnotationDefinition,
) {
    if let Some(note) = annotation.note_presentation() {
        lines(pen, INK, &note.leader_segments_mm);
        paragraph(pen, note.anchor_mm, note.text);
    }
    if let Some(table) = annotation.authored_table_presentation() {
        draw_table(pen, &table);
    }
    draw_feature_symbols(pen, annotation);
    revision_symbol(pen, doc, sheet, annotation);
}

fn draw_feature_symbols(pen: &mut dyn SheetPen, annotation: &DrawingAnnotationDefinition) {
    if let Some(symbol) = annotation.surface_texture_presentation() {
        lines(pen, INK, &symbol.segments_mm);
        centred(pen, symbol.text_center_mm, symbol.roughness);
    }
    if let Some(datum) = annotation.datum_feature_presentation() {
        lines(pen, INK, &datum.frame_and_stem_mm);
        closed(pen, &datum.triangle_mm);
        centred(pen, datum.text_center_mm, datum.letter);
    }
}

fn revision_symbol(
    pen: &mut dyn SheetPen,
    doc: &DrawingDocument,
    sheet: usize,
    annotation: &DrawingAnnotationDefinition,
) {
    let cloud = annotation.revision_cloud_presentation();
    if let (Some(cloud), Ok(size)) = (cloud, doc.sheets()[sheet].dimensions_mm()) {
        lines(pen, INK, &cloud.visible_segments(size, CLOUD_STEP_MM));
        centred(pen, cloud.label_center_mm(), cloud.tag);
    }
    if let Some((pos, rev)) = revision_tag_fields(annotation) {
        draw_revision_tag(pen, pos, rev);
    }
}

fn revision_tag_fields(annotation: &DrawingAnnotationDefinition) -> Option<([f64; 2], &str)> {
    match annotation {
        DrawingAnnotationDefinition::RevisionTag {
            x_mm,
            y_mm,
            revision,
            ..
        } => Some(([*x_mm, *y_mm], revision)),
        _ => None,
    }
}

fn draw_revision_tag(pen: &mut dyn SheetPen, [x, y]: [f64; 2], revision: &str) {
    let r = BALLOON_RADIUS_MM;
    closed(
        pen,
        &[[x - r, y - 0.5 * r], [x + r, y - 0.5 * r], [x, y + r]],
    );
    centred(pen, [x, y], revision);
}

pub(super) fn draw_table(pen: &mut dyn SheetPen, table: &DrawingTablePresentation) {
    for line in &table.lines {
        pen.line(INK, line.start, line.end);
    }
    for label in &table.labels {
        centred(pen, label.center, &label.text);
    }
}

fn centerlines(pen: &mut dyn SheetPen, bounds: Option<&[[f64; 2]; 2]>) {
    if let Some(bounds) = bounds {
        lines(pen, INK, &DrawingCenterlines::strokes_mm(*bounds));
    }
}

fn draw_markup(pen: &mut dyn SheetPen, markup: &DrawingMarkupAnnotation) {
    let at = markup.position_mm;
    // The recipe of a markup without a leader keeps [0, 0].
    if markup.leader_mm != [0.0, 0.0] && markup.leader_mm != at {
        pen.line(INK, markup.leader_mm, at);
    }
    if markup.kind == DrawingMarkupKind::Balloon {
        pen.arc(INK, circle(at, BALLOON_RADIUS_MM));
        centred(pen, at, &markup.tag);
    } else if markup.tag.is_empty() {
        cross(pen, INK, at);
    } else {
        paragraph(pen, at, &markup.tag);
    }
}

pub(super) fn cross(pen: &mut dyn SheetPen, ink: SheetInk, [x, y]: [f64; 2]) {
    pen.line(ink, [x - MARK_MM, y], [x + MARK_MM, y]);
    pen.line(ink, [x, y - MARK_MM], [x, y + MARK_MM]);
}

fn closed(pen: &mut dyn SheetPen, corners: &[[f64; 2]; 3]) {
    let [a, b, c] = *corners;
    pen.polyline(INK, &[a, b, c, a]);
}

fn centred(pen: &mut dyn SheetPen, at: [f64; 2], text: &str) {
    if !text.is_empty() {
        pen.text(centred_text(INK, at, text));
    }
}

/// Each line of the text goes below the line before it.
fn paragraph(pen: &mut dyn SheetPen, [x, y]: [f64; 2], text: &str) {
    for (index, line) in text.lines().enumerate() {
        let below = index as f64 * LINE_PITCH * TEXT_HEIGHT_MM;
        pen.text(text_at(INK, [x, y - below], line));
    }
}
