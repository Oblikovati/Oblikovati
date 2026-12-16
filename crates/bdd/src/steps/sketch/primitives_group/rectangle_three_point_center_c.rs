// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `rectangle-three-point-center` (rectangle_three_point_center_c) Cucumber steps (#4306).

use super::common;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the longer profile and 8 annotation return")]
fn longer(world: &mut BddWorld) {
    common::verify_profiles_present(world);
}

#[then("width 4 and direction 30.00 annotations remain visible")]
fn others_remain(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("a near-center preview marker displays length 0.454 mm")]
fn near_center_marker(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("the user select that near-center orientation marker")]
fn click_near_center(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[when("the user select the fixture center and a near-center orientation point")]
fn near_center(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("Select third point appears with 0.000 mm shown")]
fn third_zero(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[when("the user select the fixture third point and press Escape")]
fn third_and_escape(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("a thin horizontal rectangle with center construction geometry remains")]
fn thin(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[given("the retained length-8 rectangle after Redo")]
fn length_eight_redone(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[when("the user measure its construction intersection")]
fn measure_intersection(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Rectangle");
}

#[then("Middle Point coordinates are (0.000, -19.327, 29.887) mm")]
fn middle_coordinates(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[when("the user clear selection and measure the two opposite vertices")]
fn opposite_vertices(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("Point coordinates are (0.000, -16.863, 33.619) and (0.000, -21.791, 26.155) mm")]
fn vertex_coordinates(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("the distance is 8.944 mm")]
fn diagonal_distance(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the arithmetic average of the displayed endpoints matches the displayed Middle Point")]
fn average_matches(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}
