// SPDX-License-Identifier: GPL-2.0-only
//! The lines, the arrows, and the text of a dimension.

use super::{SheetPen, circle, dimension_text::DimensionText};
use crate::{
    model::{
        DrawingArrowheadStyle, DrawingDimensionDefinition, DrawingDimensionKind,
        DrawingDimensionStyle, DrawingDocument,
    },
    slices::wire_dimensions_fmt::wire_kind_str,
    tolerances::GEOM_EPS,
};
use oblikovati_foundation::SheetInk;

/// ISO 129-1: free space between the edge and its extension line, and the length after the arrow.
const EXTENSION_GAP_MM: f64 = 1.0;
const EXTENSION_OVERSHOOT_MM: f64 = 2.0;
/// The arrowhead of a mark that has no dimension style.
const ARROW_SIZE_MM: f64 = 3.5;

type Point = [f64; 2];

struct DimensionInk<'a> {
    ink: SheetInk,
    dimension: &'a DrawingDimensionDefinition,
    style: DrawingDimensionStyle,
    text: DimensionText,
}

/// The tail of an outside arrow, as a number of arrow lengths.
const TAIL_ARROWS: f64 = 2.0;

/// Draw one dimension with the values that it has now.
pub(in crate::slices) fn draw_dimension(
    pen: &mut dyn SheetPen,
    doc: &DrawingDocument,
    dimension: &DrawingDimensionDefinition,
    ink: SheetInk,
) {
    let style = doc.resolve_dimension_style(dimension.style_name.as_deref());
    let kind = wire_kind_str(dimension);
    let shown = dimension.display(kind, &style);
    let sides = [&dimension.inspection_label, &dimension.inspection_rate];
    let text = DimensionText::new(&shown, sides.map(String::as_str), style.text_height_mm);
    let drawn = DimensionInk {
        ink,
        dimension,
        style,
        text,
    };
    drawn.draw_body(pen, kind);
    drawn.text.draw(pen, ink, dimension.text_position_mm);
}

impl DimensionInk<'_> {
    fn draw_body(&self, pen: &mut dyn SheetPen, kind: &str) {
        match kind {
            "radius" | "diameter" => self.leader(pen, self.dimension.anchor_end_mm),
            "angular" | "arcLength" => {
                self.leader(pen, self.dimension.anchor_start_mm);
                self.leader(pen, self.dimension.anchor_end_mm);
            }
            _ => self.length(pen),
        }
    }

    /// The dimension line goes through the text, and the extension lines go to it from the edge.
    fn length(&self, pen: &mut dyn SheetPen) {
        let ends = [self.dimension.anchor_start_mm, self.dimension.anchor_end_mm];
        let Some(along) = self.direction(ends) else {
            return;
        };
        let feet = ends.map(|end| foot(self.dimension.line_point_mm(), along, end));
        for (end, foot) in ends.into_iter().zip(feet) {
            self.extension(pen, end, foot);
        }
        self.length_arrows(pen, feet);
        self.length_span(pen, feet, along);
    }

    fn length_arrows(&self, pen: &mut dyn SheetPen, feet: [Point; 2]) {
        let inside = [
            self.dimension.first_arrowhead_inside,
            self.dimension.second_arrowhead_inside,
        ];
        for (k, style) in self.arrow_styles().into_iter().enumerate() {
            self.end_arrow(pen, [feet[k], feet[1 - k]], style, inside[k]);
        }
    }

    fn length_span(&self, pen: &mut dyn SheetPen, feet: [Point; 2], along: Point) {
        if self.is_text_off_line(along) {
            let middle = [0, 1].map(|k| 0.5 * (feet[0][k] + feet[1][k]));
            pen.line(self.ink, feet[0], feet[1]);
            self.line_from_text(pen, middle);
        } else {
            self.line_around_text(pen, feet, along);
        }
    }

    /// A leader is necessary only when the text does not touch the dimension line.
    fn is_text_off_line(&self, along: Point) -> bool {
        let text = self.dimension.text_position_mm;
        let on_line = foot(self.dimension.line_point_mm(), along, text);
        unit(text, on_line).is_some_and(|away| distance(text, on_line) > self.half_gap(away))
    }

    /// An arrow outside the extension lines points back to its line, on a tail of its own.
    fn end_arrow(
        &self,
        pen: &mut dyn SheetPen,
        [tip, other]: [Point; 2],
        style: DrawingArrowheadStyle,
        is_inside: bool,
    ) {
        let away = unit(other, tip).filter(|_| !is_inside);
        let Some(away) = away else {
            self.arrow(pen, tip, other, style);
            return;
        };
        let tail = shifted(tip, away, TAIL_ARROWS * self.style.arrow_size_mm);
        pen.line(self.ink, tip, tail);
        self.arrow(pen, tip, tail, style);
    }

    fn direction(&self, [start, end]: [Point; 2]) -> Option<Point> {
        match self.dimension.kind {
            DrawingDimensionKind::LinearHorizontal => Some([1.0, 0.0]),
            DrawingDimensionKind::LinearVertical => Some([0.0, 1.0]),
            _ => unit(start, end),
        }
    }

    fn extension(&self, pen: &mut dyn SheetPen, end: Point, foot: Point) {
        let Some(away) = unit(end, foot) else {
            return;
        };
        let from = shifted(end, away, EXTENSION_GAP_MM);
        pen.line(self.ink, from, shifted(foot, away, EXTENSION_OVERSHOOT_MM));
    }

    /// The text is in the line, thus the line has a gap there. A text beside a short line does not
    /// cut it.
    fn line_around_text(&self, pen: &mut dyn SheetPen, feet: [Point; 2], along: Point) {
        let middle = dot(self.dimension.text_position_mm, along);
        let half = self.half_gap(along);
        let mut places = feet.map(|foot| (dot(foot, along), foot));
        places.sort_by(|a, b| a.0.total_cmp(&b.0));
        let [(low, first), (high, last)] = places;
        if middle + half <= low || middle - half >= high {
            pen.line(self.ink, first, last);
            return;
        }
        if middle - half > low {
            pen.line(self.ink, first, shifted(first, along, middle - half - low));
        }
        if middle + half < high {
            pen.line(self.ink, shifted(last, along, middle + half - high), last);
        }
    }

    /// Half the length that the horizontal text takes from a line in the direction `along`. A frame
    /// touches the line, and a text without one has free space.
    fn half_gap(&self, along: Point) -> f64 {
        let free = if self.text.is_framed() {
            0.0
        } else {
            0.5 * self.style.text_height_mm
        };
        let [half_width, half_height] = self.text.half_size().map(|half| half + free);
        let across = |half: f64, part: f64| {
            if part.abs() > GEOM_EPS {
                half / part.abs()
            } else {
                f64::INFINITY
            }
        };
        across(half_width, along[0]).min(across(half_height, along[1]))
    }

    /// A line from the text to an arrow at `tip`.
    fn leader(&self, pen: &mut dyn SheetPen, tip: Point) {
        self.line_from_text(pen, tip);
        let text = self.dimension.text_position_mm;
        self.arrow(pen, tip, text, self.arrow_styles()[1]);
    }

    /// The line starts at the border of the free space around the text.
    fn line_from_text(&self, pen: &mut dyn SheetPen, tip: Point) {
        let text = self.dimension.text_position_mm;
        let Some(along) = unit(text, tip) else {
            return;
        };
        let gap = self.half_gap(along);
        if gap < distance(text, tip) {
            pen.line(self.ink, shifted(text, along, gap), tip);
        }
    }

    fn arrow_styles(&self) -> [DrawingArrowheadStyle; 2] {
        let dimension = self.dimension;
        let own = [
            dimension.first_arrowhead_style,
            dimension.second_arrowhead_style,
        ];
        own.map(|style| match style {
            DrawingArrowheadStyle::ByStyle => self.style.arrowhead_style,
            style => style,
        })
    }

    /// The mark at the end of a dimension line that comes from `from`.
    fn arrow(&self, pen: &mut dyn SheetPen, tip: Point, from: Point, style: DrawingArrowheadStyle) {
        mark(
            pen,
            self.ink,
            [tip, from],
            (style, self.style.arrow_size_mm),
        );
    }
}

/// The mark at the first point of a line, in one of the arrowhead styles.
fn mark(
    pen: &mut dyn SheetPen,
    ink: SheetInk,
    [tip, from]: [Point; 2],
    (style, size): (DrawingArrowheadStyle, f64),
) {
    use DrawingArrowheadStyle as A;
    let Some(back) = unit(tip, from) else { return };
    let side = [-back[1], back[0]];
    match style {
        A::None => {}
        A::Circle | A::Origin | A::SmallDot | A::LargeDot => pen.arc(ink, circle(tip, 0.25 * size)),
        A::Oblique | A::ThickLine => draw_oblique_mark(pen, ink, tip, [back, side], size),
        _ => pen.polyline(ink, &triangle(tip, [back, side], size, style == A::Open)),
    }
}

fn draw_oblique_mark(
    pen: &mut dyn SheetPen,
    ink: SheetInk,
    tip: Point,
    [b, s]: [Point; 2],
    sz: f64,
) {
    let slope = [b[0] + s[0], b[1] + s[1]];
    let ends = [-0.35, 0.35].map(|part| shifted(tip, slope, part * sz));
    pen.line(ink, ends[0], ends[1]);
}

/// The arrowhead of a leader at `tip`, on a line that comes from `from`.
pub(super) fn leader_arrow(
    pen: &mut dyn SheetPen,
    ink: SheetInk,
    ends: [Point; 2],
    style: DrawingArrowheadStyle,
) {
    mark(pen, ink, ends, (style, ARROW_SIZE_MM));
}

/// A closed arrowhead of the standard size at `tip`, on a line that comes from `from`.
pub(super) fn closed_arrow(pen: &mut dyn SheetPen, ink: SheetInk, tip: Point, from: Point) {
    if let Some(back) = unit(tip, from) {
        let side = [-back[1], back[0]];
        pen.polyline(ink, &triangle(tip, [back, side], ARROW_SIZE_MM, false));
    }
}

/// The outline of an arrowhead; an open arrow has no base line.
fn triangle(tip: Point, [back, side]: [Point; 2], size: f64, open: bool) -> Vec<Point> {
    let base = shifted(tip, back, size);
    let corners = [-1.0, 1.0].map(|part| shifted(base, side, part * size / 6.0));
    let mut outline = vec![corners[0], tip, corners[1]];
    if !open {
        outline.push(corners[0]);
    }
    outline
}

/// The point where the extension line of `end` meets the dimension line through `on`.
fn foot(on: Point, along: Point, end: Point) -> Point {
    let from = [end[0] - on[0], end[1] - on[1]];
    shifted(on, along, dot(from, along))
}

fn unit(from: Point, to: Point) -> Option<Point> {
    let length = distance(from, to);
    (length > GEOM_EPS).then(|| [0, 1].map(|k| (to[k] - from[k]) / length))
}

fn distance(a: Point, b: Point) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

fn shifted(point: Point, along: Point, length: f64) -> Point {
    [0, 1].map(|k| point[k] + along[k] * length)
}
