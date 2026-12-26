// SPDX-License-Identifier: GPL-2.0-only
//! Draw the text notes and the leader texts of a sheet with their formatting (#4434).

use super::{
    SheetPen, annotations::LINE_PITCH, dimension_graphics::leader_arrow, text_at, text_wrap::wrap,
};
use crate::model::{
    DrawingDocument, DrawingLeaderTextDefinition, DrawingTextNoteDefinition, DrawingTextStyleRun,
};
use oblikovati_foundation::{SheetInk, SheetText};

const INK: SheetInk = SheetInk::Annotation;

/// Where a text starts, which item of the sheet it is a part of, and how large it is.
struct Placed<'a> {
    item: &'a str,
    at: [f64; 2],
    height_mm: f64,
    clockwise_deg: f64,
    /// The lines of a text in a box are not longer than this.
    width_mm: Option<f64>,
}

pub(super) fn text_note(
    pen: &mut dyn SheetPen,
    (doc, sheet): (&DrawingDocument, usize),
    note: &DrawingTextNoteDefinition,
) {
    let placed = Placed {
        item: &note.name,
        at: note.position_mm,
        height_mm: note.text_height_mm(),
        clockwise_deg: f64::from(note.rotation_deg),
        width_mm: note.box_width_mm(),
    };
    paragraph(pen, &placed, &note.resolved_runs(doc, sheet));
}

pub(super) fn leader_text(
    pen: &mut dyn SheetPen,
    (doc, sheet): (&DrawingDocument, usize),
    leader: &DrawingLeaderTextDefinition,
) {
    pen.polyline(INK, &leader.points_mm);
    if let [tip, next, ..] = leader.points_mm[..] {
        leader_arrow(pen, INK, [tip, next], leader.arrowhead_style);
    }
    let placed = Placed {
        item: &leader.name,
        at: leader.text_anchor_mm(),
        height_mm: super::TEXT_HEIGHT_MM,
        clockwise_deg: 0.0,
        width_mm: None,
    };
    paragraph(pen, &placed, &leader.resolved_runs(doc, sheet));
}

/// The caption of a view; `at` is the middle of its first line.
pub(super) fn caption(pen: &mut dyn SheetPen, at: [f64; 2], runs: &[DrawingTextStyleRun]) {
    for (index, line) in lines_of(runs).into_iter().enumerate() {
        let below = index as f64 * LINE_PITCH * super::TEXT_HEIGHT_MM;
        pen.text(SheetText {
            centred: true,
            styles: styles_of(&line),
            ..text_at(INK, [at[0], at[1] - below], text_of(&line))
        });
    }
}

/// Each line of the text goes below the line before it, as the reader sees it.
fn paragraph(pen: &mut dyn SheetPen, placed: &Placed<'_>, runs: &[DrawingTextStyleRun]) {
    let (sin, cos) = placed.clockwise_deg.to_radians().sin_cos();
    let mut lines = lines_of(runs);
    if let Some(width) = placed.width_mm {
        lines = wrap(lines, width, placed.height_mm);
    }
    for (index, line) in lines.into_iter().enumerate() {
        let below = index as f64 * LINE_PITCH * placed.height_mm;
        let at = [placed.at[0] - below * sin, placed.at[1] - below * cos];
        pen.text(SheetText {
            height_mm: placed.height_mm,
            clockwise_deg: placed.clockwise_deg,
            item: placed.item.to_owned(),
            styles: styles_of(&line),
            ..text_at(INK, at, text_of(&line))
        });
    }
}

fn text_of(line: &[DrawingTextStyleRun]) -> String {
    line.iter().map(|run| run.text.as_str()).collect()
}

fn styles_of(line: &[DrawingTextStyleRun]) -> Vec<(usize, bool, bool)> {
    if line.iter().all(|run| !run.bold && !run.italic) {
        return Vec::new();
    }
    let pieces = line.iter();
    pieces
        .map(|run| (run.text.len(), run.bold, run.italic))
        .collect()
}

/// A run can have more than one line, and a line can have more than one run.
fn lines_of(runs: &[DrawingTextStyleRun]) -> Vec<Vec<DrawingTextStyleRun>> {
    let mut lines = vec![Vec::new()];
    for run in runs {
        for (index, text) in run.text.split('\n').enumerate() {
            if index > 0 {
                lines.push(Vec::new());
            }
            let text = text.trim_end_matches('\r').to_owned();
            if let Some(line) = lines.last_mut().filter(|_| !text.is_empty()) {
                line.push(DrawingTextStyleRun {
                    text,
                    ..run.clone()
                });
            }
        }
    }
    lines
}

#[cfg(test)]
#[path = "text_notes_tests.rs"]
mod tests;
