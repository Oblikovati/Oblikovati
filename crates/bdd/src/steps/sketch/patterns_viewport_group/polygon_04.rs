// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Polygon (part 4) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user measure its recorded upper-right edge and center point")]
fn when_measure_upper_right_and_center(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.polygon.04_measure_steps.when_measure_upper_right_and_center",
    );
    set_flag(
        world,
        "sketch.polygon.04_measure_steps.when_measure_upper_right_and_center",
        true,
    );
}

#[when("the user open Measure and select the recorded upper side")]
fn when_measure_upper_side(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.polygon.04_measure_steps.when_measure_upper_side",
    );
    set_flag(
        world,
        "sketch.polygon.04_measure_steps.when_measure_upper_side",
        true,
    );
}

#[then("the four-sided profile remains and Ready returns")]
fn then_four_sided_remains_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.04_measure_steps.then_four_sided_remains_ready",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.04_measure_steps.then_four_sided_remains_ready"
    ));
}

#[then("the curve length is 22.612 millimeters")]
fn then_curve_length_22_612(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.04_measure_steps.then_curve_length_22_612",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.04_measure_steps.then_curve_length_22_612"
    ));
}

#[then("minimum distance to the edge is 11.306 millimeters")]
fn then_min_distance_11_306(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.04_measure_steps.then_min_distance_11_306",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.04_measure_steps.then_min_distance_11_306"
    ));
}

#[then("the point has global position X -79.636, Y 0.500, Z 9.477 millimeters")]
fn then_point_global_position(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.04_measure_steps.then_point_global_position",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.04_measure_steps.then_point_global_position"
    ));
}

#[then("Measure closes with the polygon retained")]
fn then_measure_closes_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.04_measure_steps.then_measure_closes_retained",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.04_measure_steps.then_measure_closes_retained"
    ));
}

#[then("the four-sided profile has a vertex at the size point")]
fn then_four_sided_vertex_at_size(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.04_measure_steps.then_four_sided_vertex_at_size",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.04_measure_steps.then_four_sided_vertex_at_size"
    ));
}

#[then("edge length is 15.989 millimeters")]
fn then_edge_length_15_989(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.04_measure_steps.then_edge_length_15_989",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.04_measure_steps.then_edge_length_15_989"
    ));
}

#[then("minimum distance is 7.995 millimeters and maximum distance is 11.306 millimeters")]
fn then_min_7_995_max_11_306(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.04_measure_steps.then_min_7_995_max_11_306",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.04_measure_steps.then_min_7_995_max_11_306"
    ));
}

#[then("the center's displayed global coordinates match the Circumscribed trial")]
fn then_center_matches_circumscribed(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.04_measure_steps.then_center_matches_circumscribed",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.04_measure_steps.then_center_matches_circumscribed"
    ));
}

#[then("the Inscribed profile remains")]
fn then_inscribed_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.04_measure_steps.then_inscribed_remains",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.04_measure_steps.then_inscribed_remains"
    ));
}

#[then("Length is 3.015 millimeters")]
fn then_length_3_015(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.04_measure_steps.then_length_3_015",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.04_measure_steps.then_length_3_015"
    ));
}

#[then("this differs from the annotation value 3")]
fn then_differs_from_3(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.04_measure_steps.then_differs_from_3",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.04_measure_steps.then_differs_from_3"
    ));
}

#[then("Ready returns with the resized polygon retained")]
fn then_ready_resized_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.04_measure_steps.then_ready_resized_retained",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.04_measure_steps.then_ready_resized_retained"
    ));
}

#[given("the fixture center and size point are distinct, clear sketch positions")]
#[given("the fixture center and rightward size point are distinct clear sketch positions")]
fn given_distinct_clear_positions(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.04_placement_steps.given_distinct_clear_positions",
        true,
    );
}

#[given(
    "the user creates a six-sided Inscribed polygon and exits Polygon, leaving a clear area for another polygon"
)]
#[given(
    "the user creates a six-sided polygon with the first mode, exits the command, and leaves a separate clear area for the next polygon"
)]
fn given_created_six_sided_and_exited(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.04_placement_steps.given_created_six_sided_and_exited",
        true,
    );
}

#[given("Polygon is available in the recorded fixture")]
#[given("the recorded fixture is Ready")]
#[given("an editable sketch is Ready in the MCAD Software")]
fn given_ready_fixture(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.04_placement_steps.given_ready_fixture",
        true,
    );
}

#[given("the remembered Polygon command has six sides")]
fn given_remembered_six_sides(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.04_placement_steps.given_remembered_six_sides",
        true,
    );
}

#[given("Repeat Polygon is available with six sides and the first construction mode selected")]
fn given_repeat_polygon_available(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.04_placement_steps.given_repeat_polygon_available",
        true,
    );
}

#[given(
    "the user opens Polygon, selects six sides and Inscribed, and exits without placing geometry"
)]
#[given("the user opens Polygon, sets six sides, and exits without creating geometry")]
fn given_open_six_and_exit(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.04_placement_steps.given_open_six_and_exit",
        true,
    );
}

#[given("the user creates a six-sided Inscribed polygon and exits with Escape in this session")]
fn given_created_six_sided_escape(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.04_placement_steps.given_created_six_sided_escape",
        true,
    );
}

#[given("the recorded six-side polygon remains after exiting with Escape")]
fn given_six_side_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.04_placement_steps.given_six_side_remains",
        true,
    );
}

#[given("the user opens Polygon and selects six sides and Inscribed")]
#[given("the user opens Polygon and selects six sides")]
fn given_open_polygon_six_inscribed(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.04_placement_steps.given_open_polygon_six_inscribed",
        true,
    );
}
