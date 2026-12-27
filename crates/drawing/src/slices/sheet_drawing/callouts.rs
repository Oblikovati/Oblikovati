// SPDX-License-Identifier: GPL-2.0-only
//! The marks on a parent view that tell where its sections and details come from: the cutting line
//! with its arrows and letters (ISO 128-3), and the fence of a detail.

use super::{
    SheetPen,
    annotations::ViewBounds,
    centred_text, circle,
    dimension_graphics::{closed_arrow, leader_arrow},
};
use crate::model::{
    ARROW_MM, DetailFenceShape, DrawingArrowheadStyle, DrawingBaseViewDefinition,
    DrawingDetailSpec, DrawingSectionSpec, SectionArrowheadStyle, side_of_viewer,
};
use crate::slices::wire_view_geom::ViewArc;
use oblikovati_foundation::SheetInk;
use std::f64::consts::TAU;

/// The distance from the end of an arrow to its letter.
const LETTER_GAP_MM: f64 = 4.0;
/// The space between a view and the arrow that tells from where a free view looks at it.
const VIEW_GAP_MM: f64 = 4.0;
const LABEL_ROOM_MM: f64 = 12.0;
/// The opening of a fence on each side of its letter.
const FENCE_GAP_MM: f64 = 2.0;
/// The largest opening of a small fence: radians of a circle, or the part of half a side.
const LARGEST_GAP: f64 = 0.5;
/// A chain line: a long dash, a space, a short dash, a space.
const CHAIN_MM: [f64; 4] = [8.0, 1.5, 1.5, 1.5];

type Point = [f64; 2];

pub(in crate::slices) fn draw_callouts(
    pen: &mut dyn SheetPen,
    views: &[DrawingBaseViewDefinition],
    bounds: &ViewBounds,
) {
    for view in views {
        let parent = view
            .parent_view
            .as_deref()
            .and_then(|name| views.iter().find(|own| own.name == name));
        if let Some(parent) = parent {
            draw_view_callouts(pen, parent, view, bounds);
        }
    }
}

fn draw_view_callouts(
    pen: &mut dyn SheetPen,
    parent: &DrawingBaseViewDefinition,
    view: &DrawingBaseViewDefinition,
    bounds: &ViewBounds,
) {
    let center = [parent.center_x_mm, parent.center_y_mm];
    if let Some(section) = &view.section {
        draw_cutting_line(pen, section, center);
    }
    if let Some(detail) = &view.detail {
        draw_fence(pen, detail, center);
        draw_connection(pen, detail, [parent, view]);
    }
    if let Some(parent_box) = bounds.get(&parent.name) {
        draw_view_arrow(pen, [parent, view], *parent_box);
    }
}

/// A projected view that left its line has an arrow and its letter beside the parent.
fn draw_view_arrow(
    pen: &mut dyn SheetPen,
    [parent, view]: [&DrawingBaseViewDefinition; 2],
    bounds: [Point; 2],
) {
    let Some(letter) = view
        .alignment_callout
        .as_deref()
        .filter(|_| view.alignment_broken)
    else {
        return;
    };
    let Ok(Some(side)) = side_of_viewer(parent, view) else {
        return;
    };
    draw_arrow_with_letter(pen, arrow_tip(parent, bounds, side), side, letter);
}

fn draw_arrow_with_letter(pen: &mut dyn SheetPen, tip: Point, side: Point, letter: &str) {
    let end = moved(tip, side, ARROW_MM);
    pen.line(SheetInk::Annotation, end, tip);
    closed_arrow(pen, SheetInk::Annotation, tip, end);
    let place = moved(end, side, LETTER_GAP_MM);
    pen.text(centred_text(SheetInk::Annotation, place, letter));
}

fn arrow_tip(parent: &DrawingBaseViewDefinition, [min, max]: [Point; 2], side: Point) -> Point {
    let middle = [0, 1].map(|k| 0.5 * (min[k] + max[k]));
    let half = [0, 1].map(|k| 0.5 * (max[k] - min[k]));
    let edge = side[0].abs() * half[0] + side[1].abs() * half[1];
    let gap = if side[1] < 0.0 && parent.show_label() {
        LABEL_ROOM_MM
    } else {
        VIEW_GAP_MM
    };
    moved(middle, side, edge + gap)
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

/// A line joins the fence to the boundary of the enlarged view.
fn draw_connection(
    pen: &mut dyn SheetPen,
    detail: &DrawingDetailSpec,
    [parent, view]: [&DrawingBaseViewDefinition; 2],
) {
    let from = detail.fence_center([parent.center_x_mm, parent.center_y_mm]);
    let to = [view.center_x_mm, view.center_y_mm];
    let (along, distance) = direction(from, to);
    let reach = detail.fence_reach(along);
    let end = distance - reach * view.scale / parent.scale;
    // A detail that covers its fence has no space for the line.
    if detail.connection_line && end > reach {
        let ends = [reach, end].map(|length| moved(from, along, length));
        pen.line(SheetInk::Annotation, ends[0], ends[1]);
    }
}

/// The fence is open at its letter, and an arrowhead at each end points to the letter.
fn draw_fence(pen: &mut dyn SheetPen, detail: &DrawingDetailSpec, center: Point) {
    let ink = SheetInk::Annotation;
    let at = detail.fence_center(center);
    let half = detail.fence_extents_mm;
    let corner = match detail.fence_shape {
        DetailFenceShape::Circular => {
            draw_open_circle(pen, at, half[0]);
            half.map(|value| value * std::f64::consts::FRAC_1_SQRT_2)
        }
        DetailFenceShape::Rectangular => {
            draw_open_rectangle(pen, at, half);
            half
        }
    };
    let letter = corner.map(|value| value + LETTER_GAP_MM);
    let letter = moved(at, letter, 1.0);
    pen.text(centred_text(ink, letter, detail.identifier.as_str()));
}

fn draw_open_circle(pen: &mut dyn SheetPen, at: Point, radius: f64) {
    let gap = (FENCE_GAP_MM / radius).min(LARGEST_GAP);
    let start = std::f64::consts::FRAC_PI_4 + gap;
    let sweep = TAU - 2.0 * gap;
    let arc = ViewArc {
        start_angle_rad: start,
        sweep_rad: sweep,
        is_full_circle: false,
        ..circle(at, radius)
    };
    pen.arc(SheetInk::Annotation, arc);
    for (angle, turn) in [(start, 1.0), (start + sweep, -1.0)] {
        let out = [angle.cos(), angle.sin()];
        let tip = moved(at, out, radius);
        let from = moved(tip, [-out[1], out[0]], turn);
        closed_arrow(pen, SheetInk::Annotation, tip, from);
    }
}

fn draw_open_rectangle(pen: &mut dyn SheetPen, at: Point, half: Point) {
    let [low, high] = [-1.0, 1.0].map(|side| moved(at, half, side));
    let gap = half.map(|side| FENCE_GAP_MM.min(LARGEST_GAP * side));
    let line = [
        [high[0] - gap[0], high[1]],
        [low[0], high[1]],
        low,
        [high[0], low[1]],
        [high[0], high[1] - gap[1]],
    ];
    for leg in line.windows(2) {
        pen.line(SheetInk::Annotation, leg[0], leg[1]);
    }
    for [tip, from] in [[line[0], line[1]], [line[4], line[3]]] {
        closed_arrow(pen, SheetInk::Annotation, tip, from);
    }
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
