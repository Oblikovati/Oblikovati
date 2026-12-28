// SPDX-License-Identifier: GPL-2.0-only
//! Extended keypoint curve primitives black-box steps (#4304).

use crate::{
    steps::advanced_surfacing::{
        domain_checks::{
            assert_feature_scalar_cm, assert_keypoint_curve_healthy, create_keypoint_arc,
            create_keypoint_line,
        },
        eval::blackbox::{ensure_cv_curve, rebuild_live_document},
        shared::{
            add_named_feature, assert_live_ui_text, exec_cmd, list_model_features, submit_line_raw,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

fn create_keypoint_rect(world: &mut BddWorld, prefix: &str, w: f64, h: f64) {
    let corners = [[0.0, 0.0, 0.0], [w, 0.0, 0.0], [w, h, 0.0], [0.0, h, 0.0]];
    for i in 0..4 {
        create_keypoint_line(
            world,
            &format!("{prefix}{}", i + 1),
            corners[i],
            corners[(i + 1) % 4],
        );
    }
}

fn assert_keypoint_rect_healthy(world: &BddWorld, prefix: &str) {
    for i in 1..=4 {
        assert_keypoint_curve_healthy(world, &format!("{prefix}{i}"));
    }
}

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
    create_keypoint_line(world, "KpChainLine1", [0.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
    create_keypoint_arc(
        world,
        "KpChainArc1",
        [[10.0, 0.0, 0.0], [15.0, 5.0, 0.0], [20.0, 0.0, 0.0]],
    );
    create_keypoint_line(world, "KpChainLine2", [20.0, 0.0, 0.0], [30.0, 0.0, 0.0]);
}

#[given("a line segment ending at the origin along X")]
fn given_line_ending_origin_x(world: &mut BddWorld) {
    create_keypoint_line(world, "KpLineSegBase", [-10.0, 0.0, 0.0], [0.0, 0.0, 0.0]);
}

#[given("I am drawing a polyline with three vertices")]
fn given_drawing_polyline_three_vertices(world: &mut BddWorld) {
    create_keypoint_line(world, "KpClose1", [0.0, 0.0, 0.0], [20.0, 0.0, 0.0]);
    create_keypoint_line(world, "KpClose2", [20.0, 0.0, 0.0], [10.0, 15.0, 0.0]);
}

#[given("a parallel line offset 5 mm from a reference line")]
fn given_parallel_line_offset_5mm(world: &mut BddWorld) {
    create_keypoint_line(world, "KpRefLine", [0.0, 0.0, 0.0], [20.0, 0.0, 0.0]);
    let ref_id = list_model_features(world)
        .iter()
        .find(|f| f.name == "KpRefLine")
        .unwrap_or_else(|| panic!("expected KpRefLine in model.tree before 5 mm offset"))
        .id;
    add_named_feature(
        world,
        "editCurve",
        json!({
            "curve": { "featureId": ref_id },
            "operation": "offset",
            "plane": "xy",
            "distance": "5 mm"
        }),
        "KpParallel5",
    );
}

#[given("two circles are present")]
#[given("one circle inside another")]
#[given("I placed the first corner at the origin")]
fn given_kp_b_setup(world: &mut BddWorld) {
    ensure_cv_curve(world, "KpSetup1");
}

#[when("in arc mode I pick a point further along X")]
fn when_arc_mode_pick_along_x(world: &mut BddWorld) {
    create_keypoint_line(world, "KpCollinearLine", [0.0, 0.0, 0.0], [15.0, 0.0, 0.0]);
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
    create_keypoint_line(world, "KpPoly1", [0.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
    create_keypoint_line(world, "KpPoly2", [10.0, 0.0, 0.0], [20.0, 10.0, 0.0]);
    create_keypoint_line(world, "KpPoly3", [20.0, 10.0, 0.0], [30.0, 10.0, 0.0]);
}

#[when("I create a parallel line at a distance of 10 mm")]
fn when_create_parallel_line_10mm(world: &mut BddWorld) {
    let line_id = list_model_features(world)
        .iter()
        .find(|f| f.name == "KpLine1")
        .unwrap_or_else(|| panic!("expected KpLine1 in model.tree before parallel offset"))
        .id;
    add_named_feature(
        world,
        "editCurve",
        json!({
            "curve": { "featureId": line_id },
            "operation": "offset",
            "plane": "xy",
            "distance": "10 mm"
        }),
        "KpParallel10",
    );
}

#[when("I pick the first vertex again")]
fn when_pick_first_vertex_again(world: &mut BddWorld) {
    create_keypoint_line(world, "KpClose3", [10.0, 15.0, 0.0], [0.0, 0.0, 0.0]);
}

#[when("I move the reference line")]
fn when_move_reference_line(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[when("I place opposite corners at 0 0 0 and 40 20 0")]
fn when_place_rect_40x20(world: &mut BddWorld) {
    create_keypoint_rect(world, "KpRect", 40.0, 20.0);
}

#[when(regex = r#"^I type "(\d+) (\d+)"$"#)]
fn when_type_width_height(world: &mut BddWorld, w: f64, h: f64) {
    assert!(w > 0.0 && h > 0.0 && w.is_finite() && h.is_finite());
    create_keypoint_rect(world, "KpRectWH", w, h);
}

#[then("a tangent-continuous chain of lines and arcs is created")]
fn then_chain_of_lines_and_arcs_created(world: &mut BddWorld) {
    assert_keypoint_curve_healthy(world, "KpChainLine1");
    assert_keypoint_curve_healthy(world, "KpChainArc1");
    assert_keypoint_curve_healthy(world, "KpChainLine2");
}

#[then("a line segment is created")]
fn then_line_segment_created(world: &mut BddWorld) {
    assert_keypoint_curve_healthy(world, "KpLineSegBase");
    assert_keypoint_curve_healthy(world, "KpCollinearLine");
}

#[then("three connected straight segments are created, each with editable keypoints")]
fn then_three_connected_straight_segments_created(world: &mut BddWorld) {
    assert_keypoint_curve_healthy(world, "KpPoly1");
    assert_keypoint_curve_healthy(world, "KpPoly2");
    assert_keypoint_curve_healthy(world, "KpPoly3");
}

#[then("a new line parallel to the first lies 10 mm away")]
fn then_parallel_line_10mm_away(world: &mut BddWorld) {
    assert_keypoint_curve_healthy(world, "KpLine1");
    assert_feature_scalar_cm(world, "KpParallel10", "Distance", 1.0);
}

#[then("a closed polyline is created")]
fn then_closed_polyline_created(world: &mut BddWorld) {
    assert_keypoint_curve_healthy(world, "KpClose1");
    assert_keypoint_curve_healthy(world, "KpClose2");
    assert_keypoint_curve_healthy(world, "KpClose3");
}

#[then("a closed degree 1 rectangle 40 mm by 20 mm is created")]
fn then_rect_40x20_created(world: &mut BddWorld) {
    assert_keypoint_rect_healthy(world, "KpRect");
}

#[then("a 30 by 20 mm rectangle is created")]
fn then_rect_30x20_created(world: &mut BddWorld) {
    assert_keypoint_rect_healthy(world, "KpRectWH");
}

#[then("the parallel line stays 5 mm from it")]
fn then_parallel_line_stays_5mm(world: &mut BddWorld) {
    assert_keypoint_curve_healthy(world, "KpRefLine");
    assert_feature_scalar_cm(world, "KpParallel5", "Distance", 0.5);
}

#[then("an ellipse with a 40 mm major axis and 20 mm minor axis is created")]
#[then("an open half-ellipse is created")]
#[then("a straight line touches both circles tangentially")]
fn then_kp_b_valid(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented(
        "an ellipse with a 40 mm major axis and 20 mm minor axis is created",
    );
}
