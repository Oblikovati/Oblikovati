// SPDX-License-Identifier: GPL-2.0-only
//! Assertions for `features/sketch/extend` scenarios.
use super::super::super::ApplicationWorld;
use super::horizontal_line_endpoints;
use crate::HeadSketchWork;
use cucumber::then;
use oblikovati_viewport::ViewportSketchPreview;

fn assert_right_endpoint_x(world: &mut ApplicationWorld, expected_cm: f64, label: &str) {
    let (_, b) = horizontal_line_endpoints(world);
    assert!(
        (b[0] - expected_cm).abs() < 1e-4,
        "expected {label} at x={expected_cm:.4} cm, got {b:?}"
    );
}

fn assert_arc_end_angle_deg(world: &mut ApplicationWorld, expected_deg: f64) {
    let geometry = world.edited_geometry();
    let arc = geometry.arcs()[0];
    let center = geometry.point(arc.center).unwrap().position;
    let end = geometry.point(arc.end).unwrap().position;
    let start = geometry.point(arc.start).unwrap().position;
    let start_ang = (start[1] - center[1]).atan2(start[0] - center[0]);
    let end_ang = (end[1] - center[1]).atan2(end[0] - center[0]);
    let sweep_deg = (start_ang - end_ang)
        .rem_euclid(std::f64::consts::TAU)
        .to_degrees();
    assert!(
        (sweep_deg - expected_deg).abs() < 0.05,
        "expected arc sweep {expected_deg} deg, got {sweep_deg:.3} deg"
    );
}

#[then("the segment reaches the vertical boundary")]
#[then("the endpoint returns to the boundary")]
#[then("the line reaches the nearer boundary at 12.767 mm")]
#[then("the endpoint returns to the nearer boundary")]
fn line_at_nearer_boundary(world: &mut ApplicationWorld) {
    assert_right_endpoint_x(world, 1.2767, "nearer boundary");
}

#[then("the command ends and the extension remains")]
fn command_ends_and_extension_remains(world: &mut ApplicationWorld) {
    assert!(!world.state().sketch_extend_active);
    world.expect_ready();
    assert_right_endpoint_x(world, 1.2767, "retained extension");
}

#[then("the original gap returns")]
#[then("the endpoint returns to its original position")]
fn original_gap_returns(world: &mut ApplicationWorld) {
    assert_right_endpoint_x(world, 0.8511, "original endpoint");
}

#[then("neither endpoint visibly moves")]
fn neither_endpoint_moves(world: &mut ApplicationWorld) {
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    assert_eq!(current.lines().len(), before.lines().len());
    let (a, b) = horizontal_line_endpoints(world);
    assert!((a[0] + 10.3257).abs() < 1e-4 && (b[0] - 10.3257).abs() < 1e-4);
}

#[then("the Extend selection prompt remains active")]
fn extend_prompt_remains_active(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_extend_active, "expected Extend active");
    world.expect_status("Select curve to extend");
}

#[then("the command ends and the line remains visible")]
fn command_ends_line_visible(world: &mut ApplicationWorld) {
    assert!(!world.state().sketch_extend_active);
    world.expect_ready();
    assert_eq!(world.edited_geometry().lines().len(), 1);
}

#[then("Extend is checked and the selection prompt is visible")]
fn extend_checked_and_prompt_visible(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_extend_active, "expected Extend active");
    assert!(
        world.frame.runs.iter().any(|r| r.text == "Extend"),
        "expected Extend menu item visible"
    );
    let _ = world.run("Cancel");
    world.expect_status("Select curve to extend");
}

#[then("the sketch returns to Ready without a visible geometry change")]
fn returns_to_ready_without_change(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert!(!world.state().sketch_extend_active);
    assert!(!world.state().sketch_split_active);
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    if current.lines() != before.lines() {
        let span = |sketch: &oblikovati_model::sketch::Sketch2D| {
            let pts: Vec<[f64; 2]> = sketch
                .lines()
                .iter()
                .flat_map(|line| line.endpoints)
                .map(|id| sketch.point(id).unwrap().position)
                .collect();
            let min_x = pts.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min);
            let max_x = pts.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max);
            let min_y = pts.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min);
            let max_y = pts.iter().map(|p| p[1]).fold(f64::NEG_INFINITY, f64::max);
            (min_x, max_x, min_y, max_y)
        };
        let a = span(&current);
        let b = span(before);
        assert!(
            (a.0 - b.0).abs() < 1e-5
                && (a.1 - b.1).abs() < 1e-5
                && (a.2 - b.2).abs() < 1e-5
                && (a.3 - b.3).abs() < 1e-5,
            "expected unchanged line outline, got {a:?} vs {b:?}"
        );
    }
}

#[then("a continuation toward the farther boundary is visible while Extend remains active")]
fn continuation_toward_farther_boundary_visible(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_extend_active, "expected Extend active");
    let preview = world
        .app()
        .owner
        .sketch_preview()
        .expect("expected active continuation preview toward farther boundary");
    let ViewportSketchPreview::Resolved { geometry, .. } = preview else {
        panic!("expected resolved preview, got {preview:?}");
    };
    assert_eq!(geometry.lines().len(), 1, "expected continuation line");
    let seg = geometry.lines()[0];
    let a = geometry.point(seg.endpoints[0]).unwrap().position;
    let b = geometry.point(seg.endpoints[1]).unwrap().position;
    assert!(
        (a[0] - 1.2767).abs() < 1e-4 && (b[0] - 1.7022).abs() < 1e-4,
        "expected continuation from 1.2767 to 1.7022 cm, got {a:?}..{b:?}"
    );
}

#[then("the continuation disappears and the nearer extension remains")]
fn continuation_disappears_nearer_remains(world: &mut ApplicationWorld) {
    assert!(!world.state().sketch_extend_active);
    assert!(
        world.app().owner.sketch_preview().is_none(),
        "expected continuation preview cleared on Escape"
    );
    assert_right_endpoint_x(world, 1.2767, "nearer extension");
}

#[then("Measure reports a length of 12.767 mm")]
fn measure_reports_12_767(world: &mut ApplicationWorld) {
    world.expect_measure("Length 12.767 mm");
}

#[then("the endpoint reaches the farther boundary")]
#[then("the endpoint returns to the farther boundary")]
fn line_at_farther_boundary(world: &mut ApplicationWorld) {
    assert_right_endpoint_x(world, 1.7022, "farther boundary");
}

#[then("Measure reports a length of 17.022 mm")]
#[then("its current length is 17.022 mm")]
fn measure_reports_17_022(world: &mut ApplicationWorld) {
    world.expect_measure("Length 17.022 mm");
}

#[then("the circle does not visibly change")]
fn circle_does_not_change(world: &mut ApplicationWorld) {
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    assert_eq!(current.circles().len(), 1);
    assert_eq!(current.circles()[0].radius, before.circles()[0].radius);
}

#[then("the arc endpoint advances to the circular boundary")]
#[then("the advanced endpoint returns")]
fn arc_at_circular_boundary(world: &mut ApplicationWorld) {
    assert_arc_end_angle_deg(world, 218.15);
}

#[then("Measure reports a radius of 4.751 mm and a diameter of 9.501 mm")]
fn measure_arc_radius_and_diameter(world: &mut ApplicationWorld) {
    world.expect_measure("Radius 4.751 mm");
    world.expect_measure("Diameter 9.501 mm");
}

#[then("its length is 18.087 mm within 0.001 mm and sweep is 218.15 degrees")]
fn measure_extended_arc_length_and_sweep(world: &mut ApplicationWorld) {
    let text = world.window_text("Measure");
    assert!(
        text.contains("Length18.086mm")
            || text.contains("Length18.087mm")
            || text.contains("Length18.088mm"),
        "expected length 18.087 +/- 0.001 mm in Measure {text:?}"
    );
    world.expect_measure("Sweep 218.15 deg");
}

#[then("its length is 15.657 mm within 0.001 mm and sweep is 188.83 degrees")]
fn measure_undone_arc_length_and_sweep(world: &mut ApplicationWorld) {
    let text = world.window_text("Measure");
    assert!(
        text.contains("Length15.656mm")
            || text.contains("Length15.657mm")
            || text.contains("Length15.658mm"),
        "expected length 15.657 +/- 0.001 mm in Measure {text:?}"
    );
    world.expect_measure("Sweep 188.83 deg");
}

#[then("its displayed radius and center match the extended state")]
fn measure_arc_radius_and_center_match(world: &mut ApplicationWorld) {
    world.expect_measure("Radius 4.751 mm");
    world.expect_measure("Center X 0.000 Y 0.000 Z 0.000 mm");
}

#[then("the original endpoint returns")]
fn arc_original_endpoint_returns(world: &mut ApplicationWorld) {
    assert_arc_end_angle_deg(world, 188.83);
}

#[then("the line reaches the diagonal")]
fn line_reaches_diagonal(world: &mut ApplicationWorld) {
    assert_right_endpoint_x(world, 23.0, "diagonal boundary");
}

#[then("the extension remains and the opposite-side preview disappears")]
fn diagonal_extension_remains_preview_gone(world: &mut ApplicationWorld) {
    assert!(!world.state().sketch_extend_active);
    assert!(
        world.app().owner.sketch_preview().is_none(),
        "expected preview cleared on Escape"
    );
    assert_right_endpoint_x(world, 23.0, "diagonal extension");
}

#[then("the original shorter line returns")]
fn original_shorter_line_returns(world: &mut ApplicationWorld) {
    assert_right_endpoint_x(world, 20.6514, "original 206.514 mm line");
}
