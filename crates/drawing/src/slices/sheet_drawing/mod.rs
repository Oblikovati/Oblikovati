// SPDX-License-Identifier: GPL-2.0-only
//! What a sheet shows, drawn with a pen. The DXF file and the display use the same drawing, thus
//! they cannot show different sheets (#4399).

mod annotations;
mod callouts;
#[cfg(test)]
mod callouts_tests;
mod dimension_graphics;
mod dimension_text;
mod frame;
mod general_table;
mod items;
mod ordinates;
mod scene;
mod table_values;
#[cfg(test)]
mod tests;
mod text_notes;
mod text_wrap;

use annotations::ViewBounds;
pub(super) use annotations::{LINE_PITCH, draw_annotations, draw_parts_lists};
pub(super) use callouts::draw_callouts;
pub(super) use dimension_graphics::draw_dimension;
pub(super) use frame::draw_frame;
pub(super) use general_table::{bounds as table_bounds, table_at};
pub(super) use ordinates::draw_ordinates;
pub(super) use scene::{sheet_scene, shown_curves};

use super::wire_view_geom::{ViewArc, ViewGeometry, append_curve};
use crate::{
    model::{
        DrawingBaseViewDefinition, DrawingOverlayLayer, DrawingOverlaySpec, DrawingSheetRecipe,
        DrawingSheetSketchEntity, drawing_view_bounds,
    },
    projection::SheetCurve,
};
use oblikovati_foundation::{SheetInk, SheetText};
use std::f64::consts::TAU;

/// The height of a text that has no style.
pub(super) const TEXT_HEIGHT_MM: f64 = 3.5;
const LABEL_GAP_MM: f64 = 6.0;

/// Puts lines and text on a sheet or in a file, in sheet millimetres.
pub(super) trait SheetPen {
    fn line(&mut self, ink: SheetInk, start: [f64; 2], end: [f64; 2]);
    /// An arc or a full circle.
    fn arc(&mut self, ink: SheetInk, arc: ViewArc);
    fn polyline(&mut self, ink: SheetInk, points: &[[f64; 2]]);
    fn text(&mut self, text: SheetText);
}

/// The curves, the symbols, and the label of one view. The result is the corners of all that it shows.
pub(super) fn draw_view(
    pen: &mut dyn SheetPen,
    view: &DrawingBaseViewDefinition,
    geometry: &ViewGeometry,
) -> Option<[[f64; 2]; 2]> {
    draw_curves(pen, geometry, SheetInk::Visible);
    let mut symbols = ViewGeometry::default();
    for curve in geometry.symbols.iter().cloned() {
        let hidden = false;
        append_curve(SheetCurve { curve, hidden }, &mut symbols);
    }
    draw_curves(pen, &symbols, SheetInk::Symbol);
    // The frame of a detail stays on the sheet without curves, thus the user can correct its fence.
    let shown = [geometry, &symbols].map(scene::points_of).concat();
    let bounds = drawing_view_bounds(shown)?;
    draw_overlays(pen, view, geometry);
    label_view(pen, view, bounds);
    Some(bounds)
}

fn draw_overlays(
    pen: &mut dyn SheetPen,
    view: &DrawingBaseViewDefinition,
    geometry: &ViewGeometry,
) {
    for (spec, curves) in view.overlays.iter().zip(&geometry.overlays) {
        let mut own = ViewGeometry::default();
        for curve in curves.iter().cloned() {
            append_curve(curve, &mut own);
        }
        let ink = match spec.layer {
            DrawingOverlayLayer::AsOverlay => SheetInk::Overlay,
            DrawingOverlayLayer::AsParts => SheetInk::Visible,
        };
        draw_curves(pen, &own, ink);
    }
}

fn label_view(pen: &mut dyn SheetPen, view: &DrawingBaseViewDefinition, [low, _]: [[f64; 2]; 2]) {
    let runs = view.styled_label();
    let own = f64::from(u8::from(!runs.is_empty()));
    let labels = view.overlays.iter().map(DrawingOverlaySpec::styled_label);
    let labels = labels.filter(|runs| !runs.is_empty());
    // The labels of the overlays go below the label of their view.
    for (line, runs) in (1_u8..).zip(labels) {
        let below = LABEL_GAP_MM * (own + f64::from(line));
        text_notes::caption(pen, [view.center_x_mm, low[1] - below], &runs);
    }
    if runs.is_empty() {
        return;
    }
    // A label that the user did not move keeps [0, 0] and goes below the view.
    let place = match view.label_position_mm() {
        [0.0, 0.0] => [view.center_x_mm, low[1] - LABEL_GAP_MM],
        moved => moved,
    };
    text_notes::caption(pen, place, &runs);
}

fn draw_curves(pen: &mut dyn SheetPen, geometry: &ViewGeometry, seen: SheetInk) {
    let ink = |hidden: bool| if hidden { SheetInk::Hidden } else { seen };
    for segment in &geometry.segments {
        pen.line(ink(segment.hidden), segment.start, segment.end);
    }
    for arc in &geometry.arcs {
        pen.arc(ink(arc.hidden), *arc);
    }
    for path in &geometry.polylines {
        pen.polyline(ink(path.hidden), &path.points);
    }
}

/// The sketches that are on the sheet and not on a view.
pub(super) fn draw_sheet_sketches(pen: &mut dyn SheetPen, sheet: &DrawingSheetRecipe) {
    for entity in sheet.sketches.iter().flat_map(|sketch| &sketch.entities) {
        draw_sketch_entity(pen, entity);
    }
}

fn draw_sketch_entity(pen: &mut dyn SheetPen, entity: &DrawingSheetSketchEntity) {
    use DrawingSheetSketchEntity as E;
    let ink = SheetInk::Sketch;
    match *entity {
        E::Line { start, end } => pen.line(ink, start, end),
        E::Circle { center, radius_mm } => pen.arc(ink, circle(center, radius_mm)),
        E::Rectangle { corner_a, corner_b } => rectangle(pen, ink, corner_a, corner_b),
        E::HatchRegion {
            x_mm: x,
            y_mm: y,
            width_mm: width,
            height_mm: height,
            ..
        } => rectangle(pen, ink, [x, y], [x + width, y + height]),
    }
}

pub(super) fn rectangle(pen: &mut dyn SheetPen, ink: SheetInk, a: [f64; 2], b: [f64; 2]) {
    let corners = [a, [b[0], a[1]], b, [a[0], b[1]]];
    for (index, corner) in corners.into_iter().enumerate() {
        pen.line(ink, corner, corners[(index + 1) % 4]);
    }
}

fn lines(pen: &mut dyn SheetPen, ink: SheetInk, segments: &[[[f64; 2]; 2]]) {
    for [start, end] in segments {
        pen.line(ink, *start, *end);
    }
}

fn circle(center_mm: [f64; 2], radius_mm: f64) -> ViewArc {
    ViewArc {
        center_mm,
        radius_mm,
        start_angle_rad: 0.0,
        sweep_rad: TAU,
        is_full_circle: true,
        ccw: true,
        hidden: false,
    }
}

fn text_at(ink: SheetInk, position_mm: [f64; 2], text: impl Into<String>) -> SheetText {
    SheetText {
        ink,
        text: text.into(),
        position_mm,
        height_mm: TEXT_HEIGHT_MM,
        centred: false,
        shift: 0.0,
        styles: Vec::new(),
        clockwise_deg: 0.0,
        item: String::new(),
    }
}

fn centred_text(ink: SheetInk, position_mm: [f64; 2], text: impl Into<String>) -> SheetText {
    SheetText {
        centred: true,
        ..text_at(ink, position_mm, text)
    }
}

/// The width of a text is not known before the display selects a font. This is the mean width of
/// the letters of a drafting font (ISO 3098), and it keeps free space for the text.
pub(super) fn estimated_width_mm(text: &str, height_mm: f64) -> f64 {
    0.6 * height_mm * text.chars().count() as f64
}
