// SPDX-License-Identifier: GPL-2.0-only
//! The notes, the symbols, and the tables of a sheet.

use super::{
    SheetPen, TEXT_HEIGHT_MM, centred_text, circle, general_table, lines, text_at,
    text_notes::{leader_text, text_note},
};
use crate::model::{
    DrawingAnnotationDefinition, DrawingCenterlines, DrawingDocument, DrawingMarkupAnnotation,
    DrawingMarkupKind, DrawingOrdinateAxis, DrawingOrdinateDimension, DrawingOrdinateOrigin,
    DrawingSheetRecipe, DrawingTablePresentation,
};
use crate::slices::DrawingSheetModel;
use oblikovati_foundation::SheetInk;
use std::collections::BTreeMap;

const INK: SheetInk = SheetInk::Annotation;
const BALLOON_RADIUS_MM: f64 = 5.0;
const MARK_MM: f64 = 2.0;
/// The scallops of a revision cloud are much larger than this step.
const CLOUD_STEP_MM: f64 = 0.1;
const RUNNING_ARROW_MM: f64 = 3.0;
/// The space between two lines of text, in text heights.
pub(super) const LINE_PITCH: f64 = 1.5;

/// The corners of the curves of each view.
pub(super) type ViewBounds = BTreeMap<String, [[f64; 2]; 2]>;

/// Draw all the annotations of a sheet. The general dimensions follow the model, thus their
/// caller draws them.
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
            A::OrdinateDimension(ordinate) => ordinate_dimension(pen, (doc, sheet), ordinate),
            A::OrdinateOrigin(origin) => ordinate_origin(pen, origin),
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
    if let Some(symbol) = annotation.surface_texture_presentation() {
        lines(pen, INK, &symbol.segments_mm);
        centred(pen, symbol.text_center_mm, symbol.roughness);
    }
    if let Some(datum) = annotation.datum_feature_presentation() {
        lines(pen, INK, &datum.frame_and_stem_mm);
        closed(pen, &datum.triangle_mm);
        centred(pen, datum.text_center_mm, datum.letter);
    }
    revision_symbol(pen, doc, sheet, annotation);
}

fn revision_symbol(
    pen: &mut dyn SheetPen,
    doc: &DrawingDocument,
    sheet: usize,
    annotation: &DrawingAnnotationDefinition,
) {
    let cloud = annotation.revision_cloud_presentation();
    // The callers refuse a sheet without a size before they draw it.
    if let (Some(cloud), Ok(size)) = (cloud, doc.sheets()[sheet].dimensions_mm()) {
        lines(pen, INK, &cloud.visible_segments(size, CLOUD_STEP_MM));
        centred(pen, cloud.label_center_mm(), cloud.tag);
    }
    if let DrawingAnnotationDefinition::RevisionTag {
        x_mm: x,
        y_mm: y,
        revision,
        ..
    } = annotation
    {
        let r = BALLOON_RADIUS_MM;
        closed(
            pen,
            &[[x - r, y - 0.5 * r], [x + r, y - 0.5 * r], [*x, y + r]],
        );
        centred(pen, [*x, *y], revision);
    }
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

fn ordinate_dimension(
    pen: &mut dyn SheetPen,
    (doc, sheet): (&DrawingDocument, usize),
    ordinate: &DrawingOrdinateDimension,
) {
    let style = doc.resolve_dimension_style(ordinate.style_name.as_deref());
    let ink = SheetInk::Dimension;
    pen.line(ink, ordinate.target_mm, ordinate.text_position_mm);
    if ordinate.set_options.continuous_running {
        let mut origins = doc.ordinate_origins_on_sheet(sheet).into_iter();
        let origin = origins.find(|origin| origin.name == ordinate.origin_name);
        origin
            .into_iter()
            .for_each(|origin| running_line(pen, ordinate, origin.origin_mm));
    }
    pen.text(text_at(
        ink,
        ordinate.text_position_mm,
        ordinate.format(&style),
    ));
}

/// The line from the origin to a member, with an arrowhead at the member. The member at the origin
/// has a small circle in place of the line.
fn running_line(pen: &mut dyn SheetPen, ordinate: &DrawingOrdinateDimension, origin_mm: [f64; 2]) {
    let along = usize::from(ordinate.axis == DrawingOrdinateAxis::Vertical);
    let tip = ordinate.text_position_mm;
    let mut start = tip;
    start[along] = origin_mm[along];
    let length = tip[along] - start[along];
    if length.abs() <= RUNNING_ARROW_MM {
        pen.arc(SheetInk::Dimension, circle(start, 0.5 * RUNNING_ARROW_MM));
        return;
    }
    pen.line(SheetInk::Dimension, start, tip);
    let corner = |side: f64| {
        let mut corner = tip;
        corner[along] -= length.signum() * RUNNING_ARROW_MM;
        corner[1 - along] += side * 0.25 * RUNNING_ARROW_MM;
        corner
    };
    closed(pen, &[tip, corner(1.0), corner(-1.0)]);
}

fn ordinate_origin(pen: &mut dyn SheetPen, origin: &DrawingOrdinateOrigin) {
    if origin.indicator_visible {
        pen.arc(SheetInk::Dimension, circle(origin.origin_mm, MARK_MM));
        cross(pen, SheetInk::Dimension, origin.origin_mm);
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

fn cross(pen: &mut dyn SheetPen, ink: SheetInk, [x, y]: [f64; 2]) {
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
