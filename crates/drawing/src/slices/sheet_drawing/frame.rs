// SPDX-License-Identifier: GPL-2.0-only
//! The border, its zones, and the title block of a sheet.

use super::{SheetPen, centred_text, rectangle, text_at};
use crate::model::{DrawingDocument, DrawingSheetRecipe, format_scale};
use oblikovati_api::types::{
    BOTTOM_LEFT_TITLE_BLOCK, BorderLabelMode, DRAWING_VIEW_BASE, NO_BORDER_LABEL,
    NUMERIC_BORDER_LABEL, TOP_LEFT_TITLE_BLOCK, TOP_RIGHT_TITLE_BLOCK,
};
use oblikovati_foundation::SheetInk;

const INK: SheetInk = SheetInk::Border;
const TITLE_BLOCK_MM: [f64; 2] = [110.0, 24.0];
const TEXT_INSET_MM: f64 = 3.0;

/// The lower left and the upper right corner.
type Corners = [[f64; 2]; 2];

pub(in crate::slices) fn draw_frame(
    pen: &mut dyn SheetPen,
    doc: &DrawingDocument,
    index: usize,
    size: [f64; 2],
) {
    let sheet = &doc.sheets()[index];
    let inner = inner_corners(sheet, size);
    if sheet.border {
        draw_border_and_zones(pen, sheet, size, inner);
    }
    if !sheet.title_block.is_empty() {
        title_block(pen, doc, index, inner);
    }
}

fn draw_border_and_zones(
    pen: &mut dyn SheetPen,
    sheet: &DrawingSheetRecipe,
    size: [f64; 2],
    inner: Corners,
) {
    let outer = [[0.0; 2], size];
    rectangle(pen, INK, inner[0], inner[1]);
    let specs = [
        (0, (sheet.border_h_zones, sheet.border_h_label)),
        (1, (sheet.border_v_zones, sheet.border_v_label)),
    ];
    for (axis, spec) in specs {
        zones(pen, axis, spec, outer, inner);
    }
}

fn inner_corners(sheet: &DrawingSheetRecipe, [width, height]: [f64; 2]) -> Corners {
    let margins = sheet.border_margins_mm().unwrap_or_default();
    let [left, right, top, bottom] = margins;
    [[left, bottom], [width - right, height - top]]
}

/// Marks in the margin divide the border along `axis`, with a label in the middle of each zone.
fn zones(
    pen: &mut dyn SheetPen,
    axis: usize,
    (count, mode): (i64, BorderLabelMode),
    outer: Corners,
    inner: Corners,
) {
    let step = (inner[1][axis] - inner[0][axis]) / count as f64;
    for zone in 0..count {
        for side in 0..2 {
            let [out, border] = [outer, inner].map(|c| c[side][1 - axis]);
            draw_zone_cell(pen, axis, (zone, mode), inner[0][axis], step, [out, border]);
        }
    }
}

fn draw_zone_cell(
    pen: &mut dyn SheetPen,
    axis: usize,
    (zone, mode): (i64, BorderLabelMode),
    start: f64,
    step: f64,
    [out, border]: [f64; 2],
) {
    if zone > 0 {
        let place = start + zone as f64 * step;
        let a = zone_point(axis, place, out);
        let b = zone_point(axis, place, border);
        pen.line(INK, a, b);
    }
    if mode != NO_BORDER_LABEL {
        let pos = start + (zone as f64 + 0.5) * step;
        let middle = zone_point(axis, pos, 0.5 * (out + border));
        pen.text(centred_text(INK, middle, zone_label(zone, mode)));
    }
}

fn zone_point(axis: usize, place: f64, across: f64) -> [f64; 2] {
    let mut p = [across; 2];
    p[axis] = place;
    p
}

/// `1, 2, 3` or `A, B, … Z, AA`.
fn zone_label(zone: i64, mode: BorderLabelMode) -> String {
    if mode == NUMERIC_BORDER_LABEL {
        return (zone + 1).to_string();
    }
    let mut rest = zone + 1;
    let mut letters = Vec::new();
    while rest > 0 {
        let letter = (rest - 1).rem_euclid(26) as u8;
        letters.push(char::from(b'A' + letter));
        rest = (rest - 1) / 26;
    }
    letters.iter().rev().collect()
}

fn title_block(pen: &mut dyn SheetPen, doc: &DrawingDocument, index: usize, inner: Corners) {
    let sheet = &doc.sheets()[index];
    let [low, high] = title_corners(sheet, inner);
    let middle = 0.5 * (low[1] + high[1]);
    rectangle(pen, INK, low, high);
    pen.line(INK, [low[0], middle], [high[0], middle]);
    let (left, upper) = (low[0] + TEXT_INSET_MM, middle + TEXT_INSET_MM);
    let base = sheet.views.iter().rfind(|v| v.kind == DRAWING_VIEW_BASE);
    let scale = format_scale(base.map_or(1.0, |v| v.scale));
    let lower = format!("Scale {scale}   {}", doc.sheet_count_label(index));
    let size = format!("Size {}", sheet.display_size_label());
    let right_x = low[0] + 0.7 * (high[0] - low[0]);
    pen.text(text_at(INK, [left, upper], sheet.name.as_str()));
    pen.text(text_at(INK, [right_x, upper], size));
    pen.text(text_at(INK, [left, low[1] + TEXT_INSET_MM], lower));
}

fn title_corners(sheet: &DrawingSheetRecipe, [low, high]: Corners) -> Corners {
    let corner = sheet.title_block_at;
    let size = [0, 1].map(|k| TITLE_BLOCK_MM[k].min(high[k] - low[k]));
    let is_left = [BOTTOM_LEFT_TITLE_BLOCK, TOP_LEFT_TITLE_BLOCK].contains(&corner);
    let is_top = [TOP_LEFT_TITLE_BLOCK, TOP_RIGHT_TITLE_BLOCK].contains(&corner);
    let x = if is_left { low[0] } else { high[0] - size[0] };
    let y = if is_top { high[1] - size[1] } else { low[1] };
    [[x, y], [x + size[0], y + size[1]]]
}
