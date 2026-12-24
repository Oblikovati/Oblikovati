// SPDX-License-Identifier: GPL-2.0-only
//! The marks on a parent view that tell where its sections and details come from: the cutting line
//! with its arrows and letters (ISO 128-3), and the fence of a detail.

use super::{
    SheetPen,
    annotations::ViewBounds,
    centred_text, circle,
    dimension_graphics::{closed_arrow, leader_arrow},
    rectangle,
};
use crate::model::{
    ARROW_MM, DetailFenceShape, DrawingArrowheadStyle, DrawingBaseViewDefinition,
    DrawingDetailSpec, DrawingSectionSpec, SectionArrowheadStyle, side_of_viewer,
};
use oblikovati_foundation::SheetInk;

/// The distance from the end of an arrow to its letter.
const LETTER_GAP_MM: f64 = 4.0;
/// The space between a view and the arrow that tells from where a free view looks at it.
const VIEW_GAP_MM: f64 = 4.0;
const LABEL_ROOM_MM: f64 = 12.0;
/// A chain line: a long dash, a space, a short dash, a space.
const CHAIN_MM: [f64; 4] = [8.0, 1.5, 1.5, 1.5];

type Point = [f64; 2];

pub(in crate::slices) fn draw_callouts(
    pen: &mut dyn SheetPen,
    views: &[DrawingBaseViewDefinition],
    bounds: &ViewBounds,
) {
    for view in views {
        let parent = view.parent_view.as_deref();
        let parent = parent.and_then(|name| views.iter().find(|own| own.name == name));
        let Some(parent) = parent else {
            continue;
        };
        let center = [parent.center_x_mm, parent.center_y_mm];
        if let Some(section) = &view.section {
            draw_cutting_line(pen, section, center);
        }
        if let Some(detail) = &view.detail {
            draw_fence(pen, detail, center);
        }
        if let Some(parent_box) = bounds.get(&parent.name) {
            draw_view_arrow(pen, [parent, view], *parent_box);
        }
    }
}

/// A projected view that left its line has an arrow and its letter beside the parent.
fn draw_view_arrow(
    pen: &mut dyn SheetPen,
    [parent, view]: [&DrawingBaseViewDefinition; 2],
    [min, max]: [Point; 2],
) {
    let letter = view.alignment_callout.as_deref();
    let Some(letter) = letter.filter(|_| view.alignment_broken) else {
        return;
    };
    let Ok(Some(side)) = side_of_viewer(parent, view) else {
        return;
    };
    let middle = [0, 1].map(|k| 0.5 * (min[k] + max[k]));
    let half = [0, 1].map(|k| 0.5 * (max[k] - min[k]));
    let edge = side[0].abs() * half[0] + side[1].abs() * half[1];
    // The label of the parent is below its curves.
    let is_over_label = side[1] < 0.0 && parent.show_label();
    let gap = if is_over_label {
        LABEL_ROOM_MM
    } else {
        VIEW_GAP_MM
    };
    let tip = moved(middle, side, edge + gap);
    let end = moved(tip, side, ARROW_MM);
    pen.line(SheetInk::Annotation, end, tip);
    closed_arrow(pen, SheetInk::Annotation, tip, end);
    let place = moved(end, side, LETTER_GAP_MM);
    pen.text(centred_text(SheetInk::Annotation, place, letter));
}

fn draw_cutting_line(pen: &mut dyn SheetPen, section: &DrawingSectionSpec, center: Point) {
    for leg in section.shown_legs(center) {
        if section.show_entire_line {
            draw_chain(pen, &leg);
        } else {
            pen.line(SheetInk::Annotation, leg[0], leg[1]);
        }
    }
    let look = section.arrow_direction();
    let styles = [section.first_arrowhead, section.second_arrowhead];
    for ([end, tip], style) in section.arrow_lines(center).into_iter().zip(styles) {
        pen.line(SheetInk::Annotation, end, tip);
        leader_arrow(pen, SheetInk::Annotation, [tip, end], arrowhead(style));
        let letter = moved(tip, look, LETTER_GAP_MM);
        let letter = centred_text(SheetInk::Annotation, letter, section.identifier.as_str());
        pen.text(letter);
    }
}

/// A cutting line has closed arrowheads until the user selects a different form.
fn arrowhead(style: SectionArrowheadStyle) -> DrawingArrowheadStyle {
    match style {
        SectionArrowheadStyle::ByStyle | SectionArrowheadStyle::Closed => {
            DrawingArrowheadStyle::Closed
        }
        SectionArrowheadStyle::Open => DrawingArrowheadStyle::Open,
        SectionArrowheadStyle::Filled => DrawingArrowheadStyle::Filled,
        SectionArrowheadStyle::Circle => DrawingArrowheadStyle::Circle,
        SectionArrowheadStyle::None => DrawingArrowheadStyle::None,
    }
}

/// Each dash goes to the pen as a line, because a DXF file from here has no line types.
fn draw_chain(pen: &mut dyn SheetPen, points: &[Point]) {
    for corner in points.windows(2) {
        let (along, length) = direction(corner[0], corner[1]);
        let mut from = 0.0;
        for (index, part) in CHAIN_MM.iter().cycle().enumerate() {
            if from >= length {
                break;
            }
            let to = (from + part).min(length);
            if index % 2 == 0 {
                let ends = [from, to].map(|at| moved(corner[0], along, at));
                pen.line(SheetInk::Annotation, ends[0], ends[1]);
            }
            from += part;
        }
    }
}

fn draw_fence(pen: &mut dyn SheetPen, detail: &DrawingDetailSpec, center: Point) {
    let ink = SheetInk::Annotation;
    let at = moved(center, detail.fence_center_mm, 1.0);
    let half = detail.fence_extents_mm;
    let corner = match detail.fence_shape {
        DetailFenceShape::Circular => {
            pen.arc(ink, circle(at, half[0]));
            half.map(|value| value * std::f64::consts::FRAC_1_SQRT_2)
        }
        DetailFenceShape::Rectangular => {
            rectangle(pen, ink, moved(at, half, -1.0), moved(at, half, 1.0));
            half
        }
    };
    let letter = corner.map(|value| value + LETTER_GAP_MM);
    let letter = moved(at, letter, 1.0);
    pen.text(centred_text(ink, letter, detail.identifier.as_str()));
}

fn moved(from: Point, along: Point, length: f64) -> Point {
    [0, 1].map(|k| from[k] + length * along[k])
}

/// The unit direction and the distance between two points; equal points have no direction.
fn direction(from: Point, to: Point) -> (Point, f64) {
    let along = [to[0] - from[0], to[1] - from[1]];
    let length = along[0].hypot(along[1]);
    if length == 0.0 {
        return ([0.0; 2], 0.0);
    }
    (along.map(|value| value / length), length)
}
