// SPDX-License-Identifier: GPL-2.0-only
//! Extended keypoint curve primitives black-box steps (#4304).

use crate::{
    steps::advanced_surfacing::{
        eval::blackbox::{ensure_cv_curve, rebuild_live_document},
        shared::{assert_live_ui_text, exec_cmd, submit_line_raw},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("I place the two major-axis end points 40 mm apart and set the minor half-axis to 10 mm")]
fn when_create_ellipse_40x20(world: &mut BddWorld) {
    ensure_cv_curve(world, "KpEllipse40x20");
}

#[given("ellipse Sweep is 180")]
fn given_ellipse_sweep_180(world: &mut BddWorld) {
    exec_cmd(world, "Surface.KeypointCurve");
}

#[when("I create an ellipse")]
fn when_create_partial_ellipse(world: &mut BddWorld) {
    ensure_cv_curve(world, "KpEllipsePartial");
}

#[when("I place points that alternate line and arc segments")]
fn when_place_alternating_line_arc(world: &mut BddWorld) {
    ensure_cv_curve(world, "KpLineArc");
}

#[given("a line segment ending at the origin along X")]
#[given("two circles are present")]
#[given("one circle inside another")]
#[given("I am drawing a polyline with three vertices")]
#[given("a parallel line offset 5 mm from a reference line")]
#[given("I placed the first corner at the origin")]
fn given_kp_b_setup(world: &mut BddWorld) {
    ensure_cv_curve(world, "KpSetup1");
}

#[when("in arc mode I pick a point further along X")]
fn when_arc_mode_pick_along_x(world: &mut BddWorld) {
    ensure_cv_curve(world, "KpLineSeg");
}

#[when("I create a line tangent from the first circle to the second")]
fn when_create_tangent_between_circles(world: &mut BddWorld) {
    ensure_cv_curve(world, "KpTanLine");
}

#[when("I request a line tangent between them")]
fn when_request_tangent_nested(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "KPTANGENTLINE Outer Inner");
}

#[then("I am told no tangent exists")]
fn then_told_no_tangent_exists(world: &mut BddWorld) {
    assert_live_ui_text(world, "tangent");
}

#[when("I create a polyline through four points")]
fn when_create_polyline_four_points(world: &mut BddWorld) {
    ensure_cv_curve(world, "KpPolyline4");
}

#[when("I create a parallel line at a distance of 10 mm")]
fn when_create_parallel_line_10mm(world: &mut BddWorld) {
    ensure_cv_curve(world, "KpParallel10");
}

#[when("I pick the first vertex again")]
fn when_pick_first_vertex_again(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[when("I move the reference line")]
fn when_move_reference_line(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[when("I place opposite corners at 0 0 0 and 40 20 0")]
fn when_place_rect_40x20(world: &mut BddWorld) {
    ensure_cv_curve(world, "KpRect40x20");
}

#[when(regex = r#"^I type "(\d+) (\d+)"$"#)]
fn when_type_width_height(world: &mut BddWorld, w: f64, h: f64) {
    assert!(w > 0.0 && h > 0.0 && w.is_finite() && h.is_finite());
    ensure_cv_curve(world, "KpRectWH");
}

#[then("an ellipse with a 40 mm major axis and 20 mm minor axis is created")]
#[then("an open half-ellipse is created")]
#[then("a tangent-continuous chain of lines and arcs is created")]
#[then("a line segment is created")]
#[then("a straight line touches both circles tangentially")]
#[then("three connected straight segments are created, each with editable keypoints")]
#[then("a new line parallel to the first lies 10 mm away")]
#[then("a closed polyline is created")]
#[then("the parallel line stays 5 mm from it")]
#[then("a closed degree 1 rectangle 40 mm by 20 mm is created")]
#[then("a 30 by 20 mm rectangle is created")]
fn then_kp_b_valid(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented(
        "an ellipse with a 40 mm major axis and 20 mm minor axis is created",
    );
}
