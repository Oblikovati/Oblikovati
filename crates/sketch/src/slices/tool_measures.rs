// SPDX-License-Identifier: GPL-2.0-only
//! The sizes between the picks of a drawing tool (#4430): lengths, angles, widths, and sweeps.

use super::{
    SketchToolKind,
    tool_arc::{center_through, distance, radius_through},
    tool_fields::CENTER_ARC_SIZE,
    tool_recipe::ToolPoint,
};
use crate::tolerances::DIRECTION_TOL;

/// The size that the third pick or the fourth pick gives.
pub(super) fn later_size(
    kind: SketchToolKind,
    base: [[f64; 2]; 2],
    later: &[ToolPoint],
) -> (&'static str, f64) {
    use SketchToolKind as K;
    let third = later[0].at;
    match kind {
        K::ArcSlot | K::SlotCenterPointArc => match later.get(1) {
            Some(side) => ("secondary", arc_slot_width(kind, (base, third), side.at)),
            None => (CENTER_ARC_SIZE, center_arc_size(kind, base, third)),
        },
        K::ThreePointArc => ("secondary", radius_through(base, third)),
        K::CenterPointArc => ("secondary", sweep_angle(base, third)),
        _ => ("secondary", width_at(kind, base, third)),
    }
}

/// The radius or the sweep of the center arc of a slot.
fn center_arc_size(kind: SketchToolKind, base: [[f64; 2]; 2], third: [f64; 2]) -> f64 {
    match kind {
        SketchToolKind::SlotCenterPointArc => sweep_angle(base, third),
        _ => radius_through(base, third),
    }
}

/// The full width of an arc slot that has its side at `side`.
fn arc_slot_width(
    kind: SketchToolKind,
    (base, third): ([[f64; 2]; 2], [f64; 2]),
    side: [f64; 2],
) -> f64 {
    let (center, on_arc) = match kind {
        SketchToolKind::SlotCenterPointArc => (base[0], base[1]),
        _ => (center_through(base, third), base[0]),
    };
    2.0 * (distance(center, side) - distance(center, on_arc)).abs()
}

/// The width and the height between two corners, or `share` times as much from a center.
pub(super) fn side_sizes([start, end]: [[f64; 2]; 2], share: f64) -> Vec<(&'static str, f64)> {
    let [width, height] = [end[0] - start[0], end[1] - start[1]].map(|side| side.abs() * share);
    vec![("primary", width), ("secondary", height)]
}

/// The shorter angular sweep (radians) from `start` to `end` around `center`.
fn sweep_angle([center, start]: [[f64; 2]; 2], end: [f64; 2]) -> f64 {
    let a_start = (start[1] - center[1]).atan2(start[0] - center[0]);
    let a_end = (end[1] - center[1]).atan2(end[0] - center[0]);
    let ccw = (a_end - a_start).rem_euclid(std::f64::consts::TAU);
    if ccw <= std::f64::consts::PI {
        ccw
    } else {
        std::f64::consts::TAU - ccw
    }
}

/// The length and the direction between two picks, which show only `share` of the length.
pub(super) fn aimed_sizes([start, end]: [[f64; 2]; 2], share: f64) -> [(&'static str, f64); 2] {
    let offset = [end[0] - start[0], end[1] - start[1]];
    let reach = offset[0].hypot(offset[1]);
    [
        ("primary", reach / share),
        ("angle", offset[1].atan2(offset[0])),
    ]
}

/// The full width of a shape that has its axis on `line` and its side at `side`.
pub(super) fn width_at(kind: SketchToolKind, line: [[f64; 2]; 2], side: [f64; 2]) -> f64 {
    let offset = side_of(line, side).abs();
    match kind {
        // The two picks are on one edge of this rectangle, not on its axis.
        SketchToolKind::ThreePointRectangle => offset,
        _ => 2.0 * offset,
    }
}

/// The distance of `point` from the line; positive on the left side.
pub(super) fn side_of([a, b]: [[f64; 2]; 2], point: [f64; 2]) -> f64 {
    let along = [b[0] - a[0], b[1] - a[1]];
    let offset = [point[0] - a[0], point[1] - a[1]];
    let length = along[0].hypot(along[1]);
    if length <= DIRECTION_TOL {
        return 0.0;
    }
    (along[0] * offset[1] - along[1] * offset[0]) / length
}
