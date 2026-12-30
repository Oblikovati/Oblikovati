// SPDX-License-Identifier: GPL-2.0-only
//! Live UI helpers for 2D Sketch Interpolation and Control-Vertex Splines (#4430).

use crate::steps::sketch::pick;
use crate::steps::sketch::pick::Target;
use crate::steps::sketch::primitives_group::rect_shape::CHANGE_TIME;
use crate::steps::sketch::shared_asserts::{active_sketch_entities, entity_points_cm};
use crate::steps::sketch::splines_ellipse_group::spline_math::curve_at;
use crate::steps::sketch::splines_ellipse_group::{common, curve_picture};
use crate::wait::wait_for;
use crate::world::BddWorld;
use oblikovati_api::wire::SketchEntityInfo;

pub type Place = [f64; 2];

/// The vertices of the usual open spline, in millimeters.
pub const FOUR_MM: [Place; 4] = [[0.0, 0.0], [10.0, 20.0], [30.0, 20.0], [40.0, 0.0]];

/// Convert millimeters to centimeters for sketch-plane picks.
pub fn mm_to_cm(pt: Place) -> Place {
    [pt[0] / 10.0, pt[1] / 10.0]
}

/// Frame the sketch so the given millimeter points are comfortably visible in the viewport.
pub fn frame_mm(world: &mut BddWorld, pts_mm: &[Place]) {
    if pts_mm.is_empty() {
        pick::look_at_area(world, [2.0, 0.5], 6.0);
        return;
    }
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for &[x, y] in pts_mm {
        let [cx, cy] = mm_to_cm([x, y]);
        min_x = min_x.min(cx);
        max_x = max_x.max(cx);
        min_y = min_y.min(cy);
        max_y = max_y.max(cy);
    }
    let center = [(min_x + max_x) / 2.0, (min_y + max_y) / 2.0];
    let span = ((max_x - min_x).max(max_y - min_y) * 1.8).max(4.0);
    pick::look_at_area(world, center, span);
}

/// Click a sequence of points given in millimeters in the active sketch.
pub fn click_mm(world: &mut BddWorld, pts_mm: &[Place]) {
    for &pt in pts_mm {
        pick::click(world, Target::At(mm_to_cm(pt)));
    }
}

/// Start Control Vertex Spline, frame, and click `pts_mm`.
pub fn start_cv_and_click(world: &mut BddWorld, pts_mm: &[Place]) {
    frame_mm(world, pts_mm);
    common::invoke_tool(world, "Sketch.Spline.ControlVertex");
    click_mm(world, pts_mm);
}

/// Commit the active spline via the panel's `OK` button (commits and returns to Ready) and wait
/// for the new spline entity to appear.
pub fn accept_ok(world: &mut BddWorld) {
    let before = splines(world).len();
    if world.click_widget("OK").is_err() {
        common::tap_key_step(world, "Return");
    }
    let _ = wait_for(CHANGE_TIME, || {
        (splines(world).len() > before).then_some(())
    });
}

/// All spline entities (interpolation `"spline"` or control-vertex `"controlSpline"`) in the
/// active sketch.
pub fn splines(world: &BddWorld) -> Vec<SketchEntityInfo> {
    active_sketch_entities(world)
        .into_iter()
        .filter(|e| e.kind.to_ascii_lowercase().contains("spline"))
        .collect()
}

/// Points (in cm) of the first spline entity in the active sketch.
pub fn spline_points_cm(world: &BddWorld) -> Vec<Place> {
    let list = splines(world);
    let spline = list
        .first()
        .expect("expected at least one spline in active sketch");
    entity_points_cm(spline)
}

/// A pickable point on the spline curve away from its fit/control points.
pub fn curve_pick_cm(world: &BddWorld) -> Place {
    let list = splines(world);
    let first = list.first();
    curve_place(first.expect("expected at least one spline in active sketch"))
}

pub fn curve_place(spline: &SketchEntityInfo) -> Place {
    let pts = entity_points_cm(spline);
    if spline.kind.to_ascii_lowercase().contains("control") {
        return curve_at(&pts, 0.5);
    }
    match pts.as_slice() {
        [p0, p1] => [(p0[0] + p1[0]) * 0.5, (p0[1] + p1[1]) * 0.5],
        [p0, p1, p2, ..] => [
            // Quadratic Lagrange point at t = 0.25 through p0, p1, p2 — lies on the bowed curve.
            0.375 * p0[0] + 0.75 * p1[0] - 0.125 * p2[0],
            0.375 * p0[1] + 0.75 * p1[1] - 0.125 * p2[1],
        ],
        [p0] => *p0,
        [] => [0.0, 0.0],
    }
}

/// First endpoint (in cm) of the first spline.
pub fn endpoint_cm(world: &BddWorld) -> Place {
    let pts = spline_points_cm(world);
    assert!(!pts.is_empty(), "expected spline points for endpoint pick");
    pts[0]
}

/// Click the spline curve away from its fit points.
pub fn click_curve(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let at = curve_pick_cm(world);
    pick::click(world, Target::At(at));
}

/// Right-click the spline curve away from its fit points.
pub fn right_click_curve(world: &mut BddWorld) {
    curve_picture::note(world);
    let at = curve_pick_cm(world);
    pick::right_click(world, Target::At(at));
}
