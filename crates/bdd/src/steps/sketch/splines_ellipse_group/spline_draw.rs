// SPDX-License-Identifier: GPL-2.0-only
//! Live UI helpers for 2D Sketch Interpolation and Control-Vertex Splines (#4430).

use super::{
    super::{
        measure_tool,
        pick::{self, Target},
        primitives_group::{rect_shape::CHANGE_TIME, rect_tool},
        shared_asserts::{active_sketch_entities, entity_points_cm},
    },
    common,
};
use crate::{steps::expect, wait::wait_for, world::BddWorld};
use oblikovati_api::wire::SketchEntityInfo;

type Place = [f64; 2];

/// Convert millimeters to centimeters for sketch-plane picks.
fn mm_to_cm(pt: Place) -> Place {
    [pt[0] / 10.0, pt[1] / 10.0]
}

/// Frame the sketch so the given millimeter points are comfortably visible in the viewport.
pub(super) fn frame_mm(world: &mut BddWorld, pts_mm: &[Place]) {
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

/// Start `Sketch.Spline` (Interpolation) in the live window.
pub(super) fn start_interp(world: &mut BddWorld) {
    if active_sketch_entities(world).len() <= 1 {
        pick::look_at_area(world, [2.0, 0.5], 6.0);
    }
    common::invoke_tool(world, "Sketch.Spline");
}

/// Start `Sketch.Spline.ControlVertex` in the live window.
pub(super) fn start_cv(world: &mut BddWorld) {
    if active_sketch_entities(world).len() <= 1 {
        pick::look_at_area(world, [2.0, 0.5], 6.0);
    }
    common::invoke_tool(world, "Sketch.Spline.ControlVertex");
}

/// Click a sequence of points given in millimeters in the active sketch.
pub(super) fn click_mm(world: &mut BddWorld, pts_mm: &[Place]) {
    for &pt in pts_mm {
        pick::click(world, Target::At(mm_to_cm(pt)));
    }
}

/// Start Interpolation Spline, frame, and click `pts_mm`.
pub(super) fn start_interp_and_click(world: &mut BddWorld, pts_mm: &[Place]) {
    frame_mm(world, pts_mm);
    common::invoke_tool(world, "Sketch.Spline");
    click_mm(world, pts_mm);
}

/// Start Control Vertex Spline, frame, and click `pts_mm`.
pub(super) fn start_cv_and_click(world: &mut BddWorld, pts_mm: &[Place]) {
    frame_mm(world, pts_mm);
    common::invoke_tool(world, "Sketch.Spline.ControlVertex");
    click_mm(world, pts_mm);
}

/// Commit the active spline via the panel's `OK` button (commits and returns to Ready) and wait
/// for the new spline entity to appear.
pub(super) fn accept_ok(world: &mut BddWorld) {
    let before = splines(world).len();
    if world.click_widget("OK").is_err() {
        common::tap_key_step(world, "Return");
    }
    let _ = wait_for(CHANGE_TIME, || {
        (splines(world).len() > before).then_some(())
    });
}

/// Commit the active spline via the panel's `Apply` button (commits and restarts the tool).
pub(super) fn accept_apply(world: &mut BddWorld) {
    let before = splines(world).len();
    common::click_ui(world, "Apply");
    let _ = wait_for(CHANGE_TIME, || {
        (splines(world).len() > before).then_some(())
    });
}

/// All spline entities (interpolation `"spline"` or control-vertex `"controlSpline"`) in the
/// active sketch.
pub(super) fn splines(world: &BddWorld) -> Vec<SketchEntityInfo> {
    active_sketch_entities(world)
        .into_iter()
        .filter(|e| e.kind.to_ascii_lowercase().contains("spline"))
        .collect()
}

/// Assert at least `min` spline entities (interpolation or control-vertex) exist in the active
/// sketch.
pub(super) fn assert_has_spline(world: &BddWorld, min: usize) {
    let count = splines(world).len();
    assert!(
        count >= min,
        "expected at least {min} spline entities (spline/controlSpline), got {count}"
    );
}

/// Points (in cm) of the first spline entity in the active sketch.
pub(super) fn spline_points_cm(world: &BddWorld) -> Vec<Place> {
    let list = splines(world);
    let spline = list
        .first()
        .expect("expected at least one spline in active sketch");
    entity_points_cm(spline)
}

/// A pickable point on the spline curve away from its fit/control points.
pub(super) fn curve_pick_cm(world: &BddWorld) -> Place {
    let list = splines(world);
    let spline = list
        .first()
        .expect("expected at least one spline in active sketch");
    let pts = entity_points_cm(spline);
    let is_cv = spline.kind.to_ascii_lowercase().contains("control");
    match pts.as_slice() {
        [p0, p1] => [(p0[0] + p1[0]) * 0.5, (p0[1] + p1[1]) * 0.5],
        [p0, p1, p2, p3, ..] if is_cv => [
            0.125 * p0[0] + 0.375 * p1[0] + 0.375 * p2[0] + 0.125 * p3[0],
            0.125 * p0[1] + 0.375 * p1[1] + 0.375 * p2[1] + 0.125 * p3[1],
        ],
        [p0, p1, p2, ..] if is_cv => [
            0.25 * p0[0] + 0.5 * p1[0] + 0.25 * p2[0],
            0.25 * p0[1] + 0.5 * p1[1] + 0.25 * p2[1],
        ],
        [p0, p1, p2, ..] => [
            // Quadratic Lagrange point at t = 0.25 through p0, p1, p2 — lies on the bowed curve.
            0.375 * p0[0] + 0.75 * p1[0] - 0.125 * p2[0],
            0.375 * p0[1] + 0.75 * p1[1] - 0.125 * p2[1],
        ],
        [p0] => *p0,
        [] => [0.0, 0.0],
    }
}

/// Middle fit/control point (in cm) of the first spline.
pub(super) fn middle_point_cm(world: &BddWorld) -> Place {
    let pts = spline_points_cm(world);
    assert!(
        !pts.is_empty(),
        "expected spline points for middle-point pick"
    );
    pts[pts.len() / 2]
}

/// The only selected object is the middle fit/control point of the first spline, not the curve.
pub(super) fn middle_point_is_selected(world: &BddWorld) {
    let client = world.client().expect("wire client");
    let selection = client.model().selection().expect("model.selection");
    let refs = selection.refs.unwrap_or_default();
    let rows = active_sketch_entities(world);
    let row = rows.iter().find(|row| refs.contains(&row.reference_key));
    let row = row.unwrap_or_else(|| panic!("selection {refs:?}: expected an entity of the sketch"));
    let found = (row.kind.as_str(), entity_points_cm(row));
    assert_eq!(found, ("point", vec![middle_point_cm(world)]));
}

/// First endpoint (in cm) of the first spline.
pub(super) fn endpoint_cm(world: &BddWorld) -> Place {
    let pts = spline_points_cm(world);
    assert!(!pts.is_empty(), "expected spline points for endpoint pick");
    pts[0]
}

/// Click the spline curve away from its fit points.
pub(super) fn click_curve(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let at = curve_pick_cm(world);
    pick::click(world, Target::At(at));
}

/// Right-click the spline curve away from its fit points.
pub(in crate::steps::sketch) fn right_click_curve(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let at = curve_pick_cm(world);
    pick::right_click(world, Target::At(at));
}

/// Click the middle fit/control point of the spline.
pub(super) fn click_middle_point(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let at = middle_point_cm(world);
    pick::click(world, Target::At(at));
}

/// Right-click the middle fit/control point of the spline.
pub(super) fn right_click_middle_point(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let at = middle_point_cm(world);
    pick::right_click(world, Target::At(at));
}

/// Right-click empty viewport space (preserving current selection).
pub(super) fn right_click_empty(world: &mut BddWorld) {
    pick::right_click(world, Target::Empty);
}

fn has_widget(world: &BddWorld, label: &str) -> bool {
    world
        .query_widgets()
        .map(|nodes| nodes.iter().any(|n| n.name == label))
        .unwrap_or(false)
}

/// Right-click the spline curve and click `label` from its live context menu.
pub(super) fn choose_curve_menu(world: &mut BddWorld, label: &str) {
    if !has_widget(world, label) {
        right_click_curve(world);
        expect::text_shown(world, &[label]);
    }
    common::click_ui(world, label);
    expect::menu_open(world, false);
}

/// Right-click the spline curve and open the `Fit Method` submenu.
pub(super) fn open_fit_method_submenu(world: &mut BddWorld) {
    if !has_widget(world, "Fit Method") {
        right_click_curve(world);
        expect::text_shown(world, &["Fit Method"]);
    }
    world.click_widget("Fit Method").expect("click Fit Method");
    expect::text_shown(world, &["Standard", "AutoCAD", "Minimum Energy"]);
}

/// Open the `Fit Method` submenu (if not already open) and click `label`.
pub(super) fn choose_fit_method(world: &mut BddWorld, label: &str) {
    if !has_widget(world, "AutoCAD") {
        open_fit_method_submenu(world);
    }
    common::click_ui(world, label);
    expect::menu_open(world, false);
}

/// Right-click the middle fit point and wait for its handle context menu.
pub(super) fn open_middle_point_menu(world: &mut BddWorld) {
    right_click_middle_point(world);
    expect::text_shown(world, &["Activate Handle"]);
}

/// Open the middle fit-point context menu (if `label` is not already visible) and click `label`.
pub(super) fn choose_middle_point_menu(world: &mut BddWorld, label: &str) {
    if !has_widget(world, label) {
        open_middle_point_menu(world);
    }
    common::click_ui(world, label);
    expect::menu_open(world, false);
}

/// Open Measure and click the spline curve.
pub(super) fn measure_curve(world: &mut BddWorld) {
    rect_tool::leave(world);
    pick::look_at_sketch(world);
    let at = curve_pick_cm(world);
    measure_tool::select(world, &[Target::At(at)]);
}

/// Ensure a separate rectangle exists away from the spline so its constraints/dimensions can be
/// picked cleanly.
pub(super) fn add_separate_rectangle(world: &mut BddWorld, with_dimension: bool) {
    pick::look_at_area(world, [2.0, -3.0], 8.0);
    rect_tool::start(world, rect_tool::TWO_POINT);
    pick::click(world, Target::At([0.0, -4.0]));
    if with_dimension {
        rect_tool::keys(world, &["10", "Tab", "6", "Return"]);
    } else {
        pick::click(world, Target::At([1.0, -3.0]));
    }
    rect_tool::leave(world);
    pick::look_at_sketch(world);
}
