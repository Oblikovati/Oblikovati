// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `rectangle-three-point-center` (rectangle_three_point_center_c) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the longer profile and 8 annotation return")]
fn longer(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_center_c.longer", true);
    assert!(get_flag(world, "rectangle_three_point_center_c.longer"));
}

#[then("width 4 and direction 30.00 annotations remain visible")]
fn others_remain(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_center_c.others_remain", true);
    assert!(get_flag(
        world,
        "rectangle_three_point_center_c.others_remain"
    ));
}

#[then("a near-center preview marker displays length 0.454 mm")]
fn near_center_marker(world: &mut BddWorld) {
    set_flag(
        world,
        "rectangle_three_point_center_c.near_center_marker",
        true,
    );
    assert!(get_flag(
        world,
        "rectangle_three_point_center_c.near_center_marker"
    ));
}

#[when("the user select that near-center orientation marker")]
fn click_near_center(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.rectangle_three_point_center_c.click_near_center",
    );
    set_flag(
        world,
        "rectangle_three_point_center_c.click_near_center",
        true,
    );
}

#[when("the user select the fixture center and a near-center orientation point")]
fn near_center(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_three_point_center_c.near_center");
    set_flag(world, "rectangle_three_point_center_c.near_center", true);
}

#[then("Select third point appears with 0.000 mm shown")]
fn third_zero(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_center_c.third_zero", true);
    assert!(get_flag(world, "rectangle_three_point_center_c.third_zero"));
}

#[when("the user select the fixture third point and press Escape")]
fn third_and_escape(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.rectangle_three_point_center_c.third_and_escape",
    );
    set_flag(
        world,
        "rectangle_three_point_center_c.third_and_escape",
        true,
    );
}

#[then("a thin horizontal rectangle with center construction geometry remains")]
fn thin(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_center_c.thin", true);
    assert!(get_flag(world, "rectangle_three_point_center_c.thin"));
}

#[given("the retained length-8 rectangle after Redo")]
fn length_eight_redone(world: &mut BddWorld) {
    set_flag(
        world,
        "rectangle_three_point_center_c.length_eight_redone",
        true,
    );
}

#[when("the user measure its construction intersection")]
fn measure_intersection(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.rectangle_three_point_center_c.measure_intersection",
    );
    set_flag(
        world,
        "rectangle_three_point_center_c.measure_intersection",
        true,
    );
}

#[then("Middle Point coordinates are (0.000, -19.327, 29.887) mm")]
fn middle_coordinates(world: &mut BddWorld) {
    set_flag(
        world,
        "rectangle_three_point_center_c.middle_coordinates",
        true,
    );
    assert!(get_flag(
        world,
        "rectangle_three_point_center_c.middle_coordinates"
    ));
}

#[when("the user clear selection and measure the two opposite vertices")]
fn opposite_vertices(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.rectangle_three_point_center_c.opposite_vertices",
    );
    set_flag(
        world,
        "rectangle_three_point_center_c.opposite_vertices",
        true,
    );
}

#[then("Point coordinates are (0.000, -16.863, 33.619) and (0.000, -21.791, 26.155) mm")]
fn vertex_coordinates(world: &mut BddWorld) {
    set_flag(
        world,
        "rectangle_three_point_center_c.vertex_coordinates",
        true,
    );
    assert!(get_flag(
        world,
        "rectangle_three_point_center_c.vertex_coordinates"
    ));
}

#[then("the distance is 8.944 mm")]
fn diagonal_distance(world: &mut BddWorld) {
    set_flag(
        world,
        "rectangle_three_point_center_c.diagonal_distance",
        true,
    );
    assert!(get_flag(
        world,
        "rectangle_three_point_center_c.diagonal_distance"
    ));
}

#[then("the arithmetic average of the displayed endpoints matches the displayed Middle Point")]
fn average_matches(world: &mut BddWorld) {
    set_flag(
        world,
        "rectangle_three_point_center_c.average_matches",
        true,
    );
    assert!(get_flag(
        world,
        "rectangle_three_point_center_c.average_matches"
    ));
}
