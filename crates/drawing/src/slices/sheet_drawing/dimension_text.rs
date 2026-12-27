// SPDX-License-Identifier: GPL-2.0-only
//! The text of a dimension: the value, the stacked tolerances beside it, and the frame around it
//! (#4434).

use super::{SheetPen, estimated_width_mm, rectangle, text_at};
use crate::model::{DrawingInspectionShape, FormattedDrawingDimension};
use oblikovati_foundation::{SheetInk, SheetText};

/// The height of a line of text with its descenders, as a number of letter heights.
const LINE: f64 = 1.4;
/// Free space, as a number of letter heights: between two pieces, and between a frame and its text.
const PIECE_GAP: f64 = 0.4;
const FRAME_GAP: f64 = 0.45;
/// The width of a pointed end of a frame, as a part of the height of the frame.
const POINT: f64 = 0.5;
/// Lines in the half circle at the end of a rounded frame.
const ROUND_STEPS: u32 = 12;

type Point = [f64; 2];

/// One piece of text: its left end from the start of the value, and its middle above the line.
struct Piece {
    text: String,
    left: f64,
    up: f64,
}

/// The pieces of the text of a dimension, in millimetres from the start of the value.
pub(super) struct DimensionText {
    height: f64,
    pieces: Vec<Piece>,
    /// The line between the two classes of a fit.
    divider: Option<[f64; 2]>,
    width: f64,
    basic: bool,
    shape: DrawingInspectionShape,
    /// The widths of the label and of the rate of an inspection; 0 for an empty text.
    sides: [(String, f64); 2],
}

impl DimensionText {
    /// Put the pieces beside each other. `sides` are the label and the rate of an inspection.
    pub(super) fn new(shown: &FormattedDrawingDimension, sides: [&str; 2], height: f64) -> Self {
        let mut row = Self {
            height,
            pieces: Vec::new(),
            divider: None,
            width: 0.0,
            basic: shown.basic_frame,
            shape: shown.inspection_shape,
            sides: sides.map(|text| (text.to_owned(), row_width(text, height))),
        };
        row.add(&shown.primary_text);
        if let (Some(upper), Some(lower)) = (&shown.stacked_upper, &shown.stacked_lower) {
            row.stack([upper, lower], shown);
        }
        row.add(&shown.trailing_text);
        row
    }

    fn add(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        let left = self.next_left();
        self.put(text, left, 0.0);
    }

    fn next_left(&self) -> f64 {
        if self.pieces.is_empty() {
            return 0.0;
        }
        self.width + PIECE_GAP * self.height
    }

    fn put(&mut self, text: &str, left: f64, up: f64) {
        let end = left + estimated_width_mm(text, self.height);
        self.width = self.width.max(end);
        self.pieces.push(Piece {
            text: text.to_owned(),
            left,
            up,
        });
    }

    /// The two values are above each other and start at one place.
    fn stack(&mut self, [upper, lower]: [&String; 2], shown: &FormattedDrawingDimension) {
        if shown.stacked_in_parens {
            self.add("(");
        }
        let (left, up) = (self.next_left(), 0.5 * LINE * self.height);
        self.put(upper, left, up);
        self.put(lower, left, -up);
        self.divider = shown.stacked_divider.then_some([left, self.width]);
        if shown.stacked_in_parens {
            self.add(")");
        }
    }

    pub(super) fn is_framed(&self) -> bool {
        self.basic || self.shape != DrawingInspectionShape::None
    }

    /// Half the width and half the height of all that the text shows, with its frame.
    pub(super) fn half_size(&self) -> Point {
        let is_stacked = self.pieces.iter().any(|piece| piece.up > 0.0);
        let lines = if is_stacked { 2.0 } else { 1.0 };
        let half = [0.5 * self.width, 0.5 * lines * LINE * self.height];
        if self.shape != DrawingInspectionShape::None {
            let [left, right] = self.frame_sides(half[1] + FRAME_GAP * self.height);
            let gap = FRAME_GAP * self.height;
            return [half[0] + left.max(right) + gap, half[1] + gap];
        }
        if self.basic {
            return half.map(|size| size + FRAME_GAP * self.height);
        }
        half
    }

    /// The space that the label, the rate, and the ends of an inspection frame need.
    fn frame_sides(&self, half_height: f64) -> [f64; 2] {
        let end = 2.0 * POINT * half_height;
        [0, 1].map(|k| self.sides[k].1 + end)
    }

    /// Draw the text with its middle at `at`.
    pub(super) fn draw(&self, pen: &mut dyn SheetPen, ink: SheetInk, at: Point) {
        let start = at[0] - 0.5 * self.width;
        if let [only] = &self.pieces[..] {
            // The display knows the true width of one text, thus the middle is exact.
            self.centred(pen, ink, at, &only.text);
        } else {
            for piece in &self.pieces {
                let place = [
                    start + piece.left,
                    at[1] + piece.up - 0.5 * LINE * self.height,
                ];
                pen.text(self.sized(text_at(ink, place, piece.text.as_str())));
            }
        }
        if let Some([left, right]) = self.divider {
            pen.line(ink, [start + left, at[1]], [start + right, at[1]]);
        }
        self.frame(pen, ink, at);
    }

    fn centred(&self, pen: &mut dyn SheetPen, ink: SheetInk, at: Point, text: &str) {
        pen.text(self.sized(super::centred_text(ink, at, text)));
    }

    fn sized(&self, text: SheetText) -> SheetText {
        SheetText {
            height_mm: self.height,
            ..text
        }
    }

    fn frame(&self, pen: &mut dyn SheetPen, ink: SheetInk, at: Point) {
        if self.shape != DrawingInspectionShape::None {
            self.inspection(pen, ink, at);
        } else if self.basic {
            let [x, y] = self.half_size();
            rectangle(pen, ink, [at[0] - x, at[1] - y], [at[0] + x, at[1] + y]);
        }
    }

    /// The label, the value, and the rate are in one frame, with a line between them.
    fn inspection(&self, pen: &mut dyn SheetPen, ink: SheetInk, at: Point) {
        let up = self.half_size()[1];
        let gap = FRAME_GAP * self.height;
        let value = [-1.0, 1.0].map(|side| at[0] + side * (0.5 * self.width + gap));
        let room = self.frame_sides(up);
        let ends = [value[0] - room[0], value[1] + room[1]];
        let outline = outline(self.shape, ends, [at[1], up]);
        pen.polyline(ink, &outline);
        let corner = 2.0 * POINT * up;
        for (k, (text, width)) in self.sides.iter().enumerate() {
            if text.is_empty() {
                continue;
            }
            pen.line(ink, [value[k], at[1] - up], [value[k], at[1] + up]);
            let middle = [value[0] - 0.5 * width, value[1] + 0.5 * width][k];
            let toward_end = [-0.25, 0.25][k] * corner;
            self.centred(pen, ink, [middle + toward_end, at[1]], text);
        }
    }
}

fn row_width(text: &str, height: f64) -> f64 {
    if text.is_empty() {
        return 0.0;
    }
    estimated_width_mm(text, height) + 2.0 * FRAME_GAP * height
}

/// The closed outline of an inspection frame between two ends, around the level `y`.
fn outline(
    shape: DrawingInspectionShape,
    [left, right]: [f64; 2],
    [y, half]: [f64; 2],
) -> Vec<Point> {
    let reach = 2.0 * POINT * half;
    let mut points = frame_end(shape, right - reach, [y, half], [reach, 1.0]);
    points.extend(frame_end(shape, left + reach, [y, half], [reach, -1.0]));
    points.push(points[0]);
    points
}

fn frame_end(
    shape: DrawingInspectionShape,
    x: f64,
    [y, half]: [f64; 2],
    [reach, side]: [f64; 2],
) -> Vec<Point> {
    if shape == DrawingInspectionShape::Angular {
        return vec![
            [x, y + side * half],
            [x + side * reach, y],
            [x, y - side * half],
        ];
    }
    let step = std::f64::consts::PI / f64::from(ROUND_STEPS);
    (0..=ROUND_STEPS)
        .map(|k| (f64::from(k) * step).sin_cos())
        .map(|(sin, cos)| [x + side * reach * sin, y + side * half * cos])
        .collect()
}

#[cfg(test)]
#[path = "dimension_text_tests.rs"]
mod tests;
