// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire RPC and OS input helpers for 2D Sketch slots and modify steps.

use crate::world::BddWorld;

pub(super) use super::super::shared::*;
pub(super) use super::super::shared_asserts::{active_sketch_entities, entity_points_cm};

/// Point along the first horizontal line at fraction `t` from left (`0.0`) to right (`1.0`).
pub(super) fn horizontal_line_point(world: &BddWorld, t: f64) -> [f64; 2] {
    active_sketch_entities(world)
        .into_iter()
        .filter(|e| e.kind == "line")
        .find_map(|e| {
            let pts = entity_points_cm(&e);
            if pts.len() < 2 || (pts[0][1] - pts[1][1]).abs() > 1e-3 {
                return None;
            }
            let (left, right) = if pts[0][0] <= pts[1][0] {
                (pts[0], pts[1])
            } else {
                (pts[1], pts[0])
            };
            Some([
                left[0] + t * (right[0] - left[0]),
                left[1] + t * (right[1] - left[1]),
            ])
        })
        .expect("expected a horizontal line in the active sketch")
}

/// Point on the first arc at fraction `t` along its CCW sweep from start (`0.0`) to end (`1.0`).
pub(super) fn first_arc_point(world: &BddWorld, t: f64) -> [f64; 2] {
    let arc = active_sketch_entities(world)
        .into_iter()
        .find(|e| e.kind == "arc")
        .expect("expected an arc in the active sketch");
    let pts = entity_points_cm(&arc);
    let [center, start, end, ..] = pts.as_slice() else {
        panic!("arc {arc:?}: expected center, start, and end points");
    };
    let a0 = (start[1] - center[1]).atan2(start[0] - center[0]);
    let a1 = (end[1] - center[1]).atan2(end[0] - center[0]);
    let sweep = (a1 - a0).rem_euclid(std::f64::consts::TAU);
    let angle = a0 + t * sweep;
    [
        center[0] + arc.radius * angle.cos(),
        center[1] + arc.radius * angle.sin(),
    ]
}

/// Point on the first circle at angle `radians` from the +X axis.
pub(super) fn first_circle_point(world: &BddWorld, radians: f64) -> [f64; 2] {
    let circle = active_sketch_entities(world)
        .into_iter()
        .find(|e| e.kind == "circle")
        .expect("expected a circle in the active sketch");
    let pts = entity_points_cm(&circle);
    let center = *pts.first().expect("circle center point");
    [
        center[0] + circle.radius * radians.cos(),
        center[1] + circle.radius * radians.sin(),
    ]
}
