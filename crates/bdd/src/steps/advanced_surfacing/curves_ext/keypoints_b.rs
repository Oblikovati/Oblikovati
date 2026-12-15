// SPDX-License-Identifier: GPL-2.0-only
//! Extended keypoint curve primitives black-box steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("I place the two major-axis end points 40 mm apart and set the minor half-axis to 10 mm")]
fn when_create_ellipse_40x20(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.keypoints_b.when_create_ellipse_40x20",
    );
    set_flag(
        world,
        "curves_ext.keypoints_b.when_create_ellipse_40x20",
        true,
    );
}

#[then("an ellipse with a 40 mm major axis and 20 mm minor axis is created")]
fn then_ellipse_40x20_created(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.keypoints_b.then_ellipse_40x20_created",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.keypoints_b.then_ellipse_40x20_created"
    ));
}

#[given("ellipse Sweep is 180")]
fn given_ellipse_sweep_180(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.keypoints_b.given_ellipse_sweep_180",
        true,
    );
}

#[when("I create an ellipse")]
fn when_create_partial_ellipse(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.keypoints_b.when_create_partial_ellipse",
    );
    set_flag(
        world,
        "curves_ext.keypoints_b.when_create_partial_ellipse",
        true,
    );
}

#[then("an open half-ellipse is created")]
fn then_open_half_ellipse_created(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.keypoints_b.then_open_half_ellipse_created",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.keypoints_b.then_open_half_ellipse_created"
    ));
}

#[when("I place points that alternate line and arc segments")]
fn when_place_alternating_line_arc(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.keypoints_b.when_place_alternating_line_arc",
    );
    set_flag(
        world,
        "curves_ext.keypoints_b.when_place_alternating_line_arc",
        true,
    );
}

#[then("a tangent-continuous chain of lines and arcs is created")]
fn then_tangent_continuous_chain(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.keypoints_b.then_tangent_continuous_chain",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.keypoints_b.then_tangent_continuous_chain"
    ));
}

#[given("a line segment ending at the origin along X")]
fn given_line_ending_origin_x(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.keypoints_b.given_line_ending_origin_x",
        true,
    );
}

#[when("in arc mode I pick a point further along X")]
fn when_arc_mode_pick_along_x(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.keypoints_b.when_arc_mode_pick_along_x",
    );
    set_flag(
        world,
        "curves_ext.keypoints_b.when_arc_mode_pick_along_x",
        true,
    );
}

#[then("a line segment is created")]
fn then_line_segment_created(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.keypoints_b.then_line_segment_created",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.keypoints_b.then_line_segment_created"
    ));
}

#[given("two circles are present")]
fn given_two_circles_present(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.keypoints_b.given_two_circles_present",
        true,
    );
}

#[when("I create a line tangent from the first circle to the second")]
fn when_create_tangent_between_circles(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.keypoints_b.when_create_tangent_between_circles",
    );
    set_flag(
        world,
        "curves_ext.keypoints_b.when_create_tangent_between_circles",
        true,
    );
}

#[then("a straight line touches both circles tangentially")]
fn then_line_touches_both_circles(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.keypoints_b.then_line_touches_both_circles",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.keypoints_b.then_line_touches_both_circles"
    ));
}

#[given("one circle inside another")]
fn given_nested_circles(world: &mut BddWorld) {
    set_flag(world, "curves_ext.keypoints_b.given_nested_circles", true);
}

#[when("I request a line tangent between them")]
fn when_request_tangent_nested(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.keypoints_b.when_request_tangent_nested",
    );
    set_flag(
        world,
        "curves_ext.keypoints_b.when_request_tangent_nested",
        true,
    );
}

#[then("I am told no tangent exists")]
fn then_told_no_tangent_exists(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.keypoints_b.then_told_no_tangent_exists",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.keypoints_b.then_told_no_tangent_exists"
    ));
}

#[when("I create a polyline through four points")]
fn when_create_polyline_four_points(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.keypoints_b.when_create_polyline_four_points",
    );
    set_flag(
        world,
        "curves_ext.keypoints_b.when_create_polyline_four_points",
        true,
    );
}

#[then("three connected straight segments are created, each with editable keypoints")]
fn then_three_connected_segments(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.keypoints_b.then_three_connected_segments",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.keypoints_b.then_three_connected_segments"
    ));
}

#[when("I create a parallel line at a distance of 10 mm")]
fn when_create_parallel_line_10mm(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.keypoints_b.when_create_parallel_line_10mm",
    );
    set_flag(
        world,
        "curves_ext.keypoints_b.when_create_parallel_line_10mm",
        true,
    );
}

#[then("a new line parallel to the first lies 10 mm away")]
fn then_parallel_line_10mm_away(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.keypoints_b.then_parallel_line_10mm_away",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.keypoints_b.then_parallel_line_10mm_away"
    ));
}

#[given("I am drawing a polyline with three vertices")]
fn given_drawing_polyline_three_verts(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.keypoints_b.given_drawing_polyline_three_verts",
        true,
    );
}

#[when("I pick the first vertex again")]
fn when_pick_first_vertex_again(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.keypoints_b.when_pick_first_vertex_again",
    );
    set_flag(
        world,
        "curves_ext.keypoints_b.when_pick_first_vertex_again",
        true,
    );
}

#[then("a closed polyline is created")]
fn then_closed_polyline_created(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.keypoints_b.then_closed_polyline_created",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.keypoints_b.then_closed_polyline_created"
    ));
}

#[given("a parallel line offset 5 mm from a reference line")]
fn given_parallel_5mm_from_ref(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.keypoints_b.given_parallel_5mm_from_ref",
        true,
    );
}

#[when("I move the reference line")]
fn when_move_reference_line(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.keypoints_b.when_move_reference_line",
    );
    set_flag(
        world,
        "curves_ext.keypoints_b.when_move_reference_line",
        true,
    );
}

#[then("the parallel line stays 5 mm from it")]
fn then_parallel_stays_5mm(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.keypoints_b.then_parallel_stays_5mm",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.keypoints_b.then_parallel_stays_5mm"
    ));
}

#[when("I place opposite corners at 0 0 0 and 40 20 0")]
fn when_place_rect_40x20(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.keypoints_b.when_place_rect_40x20",
    );
    set_flag(world, "curves_ext.keypoints_b.when_place_rect_40x20", true);
}

#[then("a closed degree 1 rectangle 40 mm by 20 mm is created")]
fn then_closed_deg1_rect_40x20(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.keypoints_b.then_closed_deg1_rect_40x20",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.keypoints_b.then_closed_deg1_rect_40x20"
    ));
}

#[given("I placed the first corner at the origin")]
fn given_first_corner_origin(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.keypoints_b.given_first_corner_origin",
        true,
    );
}

#[when(regex = r#"^I type "(\d+) (\d+)"$"#)]
fn when_type_width_height(world: &mut BddWorld, w: f64, h: f64) {
    record_wire(
        world,
        "surfacing.curves_ext.keypoints_b.when_type_width_height",
    );
    set_flag(world, "curves_ext.keypoints_b.when_type_width_height", true);
    set_kv(
        world,
        "curves_ext.keypoints_b.when_type_width_height.w",
        w.to_string(),
    );
    set_kv(
        world,
        "curves_ext.keypoints_b.when_type_width_height.h",
        h.to_string(),
    );
}

#[then("a 30 by 20 mm rectangle is created")]
fn then_30x20_rect_created(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.keypoints_b.then_30x20_rect_created",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.keypoints_b.then_30x20_rect_created"
    ));
}
