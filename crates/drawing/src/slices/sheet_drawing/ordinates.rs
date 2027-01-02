// SPDX-License-Identifier: GPL-2.0-only
//! The origin indicators and the ordinate dimensions of a sheet.

use super::{
    SheetPen,
    annotations::{MARK_MM, cross},
    circle, text_at,
};
use crate::{
    model::{DrawingDocument, DrawingOrdinateDimension, DrawingOrdinateOrigin},
    slices::{
        followed_ordinates::{LostOrdinates, along},
        ordinate::leader,
    },
};
use oblikovati_foundation::SheetInk;

const RUNNING_ARROW_MM: f64 = 3.0;

/// Draw the ordinates of a document that `shown_ordinates` gave, with the names of the lost ones.
pub(in crate::slices) fn draw_ordinates(
    pen: &mut dyn SheetPen,
    doc: &DrawingDocument,
    sheet: usize,
    lost: &LostOrdinates,
) {
    let origins = doc.ordinate_origins_on_sheet(sheet);
    draw_origin_marks(pen, &origins);
    for ordinate in doc.ordinate_dimensions_on_sheet(sheet) {
        let ink = if lost.contains_key(&ordinate.name) {
            SheetInk::Lost
        } else {
            SheetInk::Dimension
        };
        let origin = origins.iter().find(|own| own.name == ordinate.origin_name);
        draw_ordinate((&mut *pen, ink), doc, ordinate, origin.copied());
    }
}

fn draw_origin_marks(pen: &mut dyn SheetPen, origins: &[&DrawingOrdinateOrigin]) {
    for origin in origins.iter().filter(|o| o.indicator_visible) {
        pen.arc(SheetInk::Dimension, circle(origin.origin_mm, MARK_MM));
        cross(pen, SheetInk::Dimension, origin.origin_mm);
    }
}

fn draw_ordinate(
    (pen, ink): (&mut dyn SheetPen, SheetInk),
    doc: &DrawingDocument,
    ordinate: &DrawingOrdinateDimension,
    origin: Option<&DrawingOrdinateOrigin>,
) {
    let style = doc.resolve_dimension_style(ordinate.style_name.as_deref());
    pen.polyline(ink, &leader(ordinate));
    if let Some(origin) = origin.filter(|_| ordinate.set_options.continuous_running) {
        running_line((&mut *pen, ink), ordinate, origin.origin_mm);
    }
    let text = ordinate.format(&style);
    pen.text(text_at(ink, ordinate.text_position_mm, text));
}

/// The line from the origin to a member, with an arrowhead at the member. The member at the origin
/// has a small circle in place of the line.
fn running_line(
    (pen, ink): (&mut dyn SheetPen, SheetInk),
    ordinate: &DrawingOrdinateDimension,
    origin_mm: [f64; 2],
) {
    let along = along(ordinate);
    let mut tip = ordinate.text_position_mm;
    tip[along] = ordinate.target_mm[along];
    let mut start = tip;
    start[along] = origin_mm[along];
    let length = tip[along] - start[along];
    if length.abs() <= RUNNING_ARROW_MM {
        pen.arc(ink, circle(start, 0.5 * RUNNING_ARROW_MM));
        return;
    }
    pen.line(ink, start, tip);
    pen.polyline(ink, &running_arrowhead(tip, along, length.signum()));
}

fn running_arrowhead(tip: [f64; 2], along: usize, dir: f64) -> [[f64; 2]; 4] {
    let corner = |side: f64| {
        let mut p = tip;
        p[along] -= dir * RUNNING_ARROW_MM;
        p[1 - along] += side * 0.25 * RUNNING_ARROW_MM;
        p
    };
    [tip, corner(1.0), corner(-1.0), tip]
}
