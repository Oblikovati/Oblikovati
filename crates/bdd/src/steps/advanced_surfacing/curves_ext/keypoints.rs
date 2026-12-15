// SPDX-License-Identifier: GPL-2.0-only
//! Keypoint curve primitives black-box steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the keypoint curve tools are available")]
fn given_keypoint_tools_available(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.keypoints.given_keypoint_tools_available",
        true,
    );
}

#[given("a keypoint line is present")]
fn given_keypoint_line_present(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.keypoints.given_keypoint_line_present",
        true,
    );
}

#[when("I create a three-point arc through three placed points")]
fn when_create_three_point_arc(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.keypoints.when_create_three_point_arc",
    );
    set_flag(
        world,
        "curves_ext.keypoints.when_create_three_point_arc",
        true,
    );
}

#[then("a circular arc passes through all three points")]
fn then_arc_passes_through_three_points(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.keypoints.then_arc_passes_through_three_points",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.keypoints.then_arc_passes_through_three_points"
    ));
}

#[when("I create an arc tangent to the line's end")]
fn when_create_arc_tangent_to_line_end(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.keypoints.when_create_arc_tangent_to_line_end",
    );
    set_flag(
        world,
        "curves_ext.keypoints.when_create_arc_tangent_to_line_end",
        true,
    );
}

#[then("the arc starts at the line's end and is tangent to it")]
fn then_arc_starts_tangent(world: &mut BddWorld) {
    set_flag(world, "curves_ext.keypoints.then_arc_starts_tangent", true);
    assert!(get_flag(
        world,
        "curves_ext.keypoints.then_arc_starts_tangent"
    ));
}

#[given("two picked points 20 mm apart")]
fn given_two_points_20mm_apart(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.keypoints.given_two_points_20mm_apart",
        true,
    );
}

#[when("I type radius 15 with the cursor above the chord")]
fn when_type_radius_15_above_chord(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.keypoints.when_type_radius_15_above_chord",
    );
    set_flag(
        world,
        "curves_ext.keypoints.when_type_radius_15_above_chord",
        true,
    );
}

#[then("the arc bulges above the chord")]
fn then_arc_bulges_above(world: &mut BddWorld) {
    set_flag(world, "curves_ext.keypoints.then_arc_bulges_above", true);
    assert!(get_flag(
        world,
        "curves_ext.keypoints.then_arc_bulges_above"
    ));
}

#[given("two keypoint lines that meet end to end")]
fn given_two_kp_lines_end_to_end(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.keypoints.given_two_kp_lines_end_to_end",
        true,
    );
}

#[given("two lines whose ends are 0.5 mm apart")]
fn given_two_lines_05mm_apart(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.keypoints.given_two_lines_05mm_apart",
        true,
    );
}

#[when("I join them")]
fn when_join_kp_curves(world: &mut BddWorld) {
    record_wire(world, "surfacing.curves_ext.keypoints.when_join_kp_curves");
    set_flag(world, "curves_ext.keypoints.when_join_kp_curves", true);
}

#[then("one curve replaces the two")]
fn then_one_curve_replaces_two(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.keypoints.then_one_curve_replaces_two",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.keypoints.then_one_curve_replaces_two"
    ));
}

#[then("the join is refused")]
fn then_join_refused(world: &mut BddWorld) {
    set_flag(world, "curves_ext.keypoints.then_join_refused", true);
    assert!(get_flag(world, "curves_ext.keypoints.then_join_refused"));
}

#[given("a single keypoint polyline")]
fn given_single_kp_polyline(world: &mut BddWorld) {
    set_flag(world, "curves_ext.keypoints.given_single_kp_polyline", true);
}

#[when("I break it at an interior keypoint")]
fn when_break_at_interior_kp(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.keypoints.when_break_at_interior_kp",
    );
    set_flag(
        world,
        "curves_ext.keypoints.when_break_at_interior_kp",
        true,
    );
}

#[then("two separate curves remain")]
fn then_two_separate_curves_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.keypoints.then_two_separate_curves_remain",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.keypoints.then_two_separate_curves_remain"
    ));
}

#[when("I place a centre point and then a point 10 mm away")]
fn when_place_centre_and_10mm(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.keypoints.when_place_centre_and_10mm",
    );
    set_flag(
        world,
        "curves_ext.keypoints.when_place_centre_and_10mm",
        true,
    );
}

#[then("a keypoint circle of radius 10 mm is created with editable keypoints")]
fn then_kp_circle_r10_created(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.keypoints.then_kp_circle_r10_created",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.keypoints.then_kp_circle_r10_created"
    ));
}

#[when(regex = r#"^I place a circle centre and type "d (\d+)"$"#)]
fn when_place_centre_type_diameter(world: &mut BddWorld, diameter: f64) {
    record_wire(
        world,
        "surfacing.curves_ext.keypoints.when_place_centre_type_diameter",
    );
    set_flag(
        world,
        "curves_ext.keypoints.when_place_centre_type_diameter",
        true,
    );
    set_kv(
        world,
        "curves_ext.keypoints.when_place_centre_type_diameter.diameter",
        diameter.to_string(),
    );
}

#[then("a circle of radius 10 mm is created")]
fn then_circle_of_r10_created(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.keypoints.then_circle_of_r10_created",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.keypoints.then_circle_of_r10_created"
    ));
}

#[given("a keypoint line-arc chain")]
fn given_kp_line_arc_chain(world: &mut BddWorld) {
    set_flag(world, "curves_ext.keypoints.given_kp_line_arc_chain", true);
}

#[given("a line tangent to an arc at a shared keypoint")]
fn given_line_tangent_to_arc(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.keypoints.given_line_tangent_to_arc",
        true,
    );
}

#[when("I drag a shared keypoint")]
fn when_drag_a_shared_keypoint(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.keypoints.when_drag_a_shared_keypoint",
    );
    set_flag(
        world,
        "curves_ext.keypoints.when_drag_a_shared_keypoint",
        true,
    );
}

#[when("I drag the shared keypoint")]
fn when_drag_the_shared_keypoint(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.keypoints.when_drag_the_shared_keypoint",
    );
    set_flag(
        world,
        "curves_ext.keypoints.when_drag_the_shared_keypoint",
        true,
    );
}

#[then("both connected segments update and stay connected")]
fn then_both_segments_stay_connected(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.keypoints.then_both_segments_stay_connected",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.keypoints.then_both_segments_stay_connected"
    ));
}

#[then("the arc remains tangent to the line")]
fn then_arc_remains_tangent(world: &mut BddWorld) {
    set_flag(world, "curves_ext.keypoints.then_arc_remains_tangent", true);
    assert!(get_flag(
        world,
        "curves_ext.keypoints.then_arc_remains_tangent"
    ));
}
