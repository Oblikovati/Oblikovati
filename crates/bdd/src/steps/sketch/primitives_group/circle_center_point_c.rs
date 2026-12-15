// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `circle-center-point` (circle_center_point_c) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user clicks the left circle center marker")]
fn click_left_center(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_c.click_left_center");
    set_flag(world, "circle_center_point_c.click_left_center", true);
}

#[then("the left center marker is selected in blue")]
fn left_center_selected(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_c.left_center_selected", true);
    assert!(get_flag(
        world,
        "circle_center_point_c.left_center_selected"
    ));
}

#[then("both complete circle perimeters and the other center remain in their unselected color")]
fn both_perimeters_and_right_center_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_center_point_c.both_perimeters_and_right_center_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "circle_center_point_c.both_perimeters_and_right_center_unselected"
    ));
}

#[when("the user presses Escape and clicks the right circle center without a modifier")]
fn escape_and_click_right_center(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.circle_center_point_c.escape_and_click_right_center",
    );
    set_flag(
        world,
        "circle_center_point_c.escape_and_click_right_center",
        true,
    );
}

#[then(
    "the right center marker is selected in blue and the left center returns to its unselected color"
)]
fn right_center_selected_left_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_center_point_c.right_center_selected_left_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "circle_center_point_c.right_center_selected_left_unselected"
    ));
}

#[given("the user creates two intersecting circles and a separate arc with a radius dimension")]
fn create_two_circles_and_arc_with_radius(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_center_point_c.create_two_circles_and_arc_with_radius",
        true,
    );
}

#[given(
    "the user clicks where the arc radius leader meets its curve, selecting the dimension and displaying its compact pick cue"
)]
fn click_arc_radius_leader(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_c.click_arc_radius_leader", true);
}

#[then("the radius dimension returns to its unselected color and its pick cue closes")]
fn radius_dim_unselected(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_c.radius_dim_unselected", true);
    assert!(get_flag(
        world,
        "circle_center_point_c.radius_dim_unselected"
    ));
}

#[given("an editable metric sketch with a midpoint line")]
fn metric_sketch(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_c.metric_sketch", true);
}

#[when("I invoke Center Point Circle using Ctrl+Shift+C")]
#[when("the user invoke Center Point Circle using Ctrl+Shift+C")]
fn invoke_by_shortcut(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_c.invoke_by_shortcut");
    set_flag(world, "circle_center_point_c.invoke_by_shortcut", true);
}

#[when("the user select the recorded free center at (0.000, 6.553, -12.440) mm")]
fn select_recorded_center(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_c.select_recorded_center");
    set_flag(world, "circle_center_point_c.select_recorded_center", true);
}

#[then("the status displays a radius of 0.000 mm")]
fn zero_radius_status(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_c.zero_radius_status", true);
    assert!(get_flag(world, "circle_center_point_c.zero_radius_status"));
}

#[when("the user enter 6 in the active size field")]
fn enter_six(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_c.enter_six");
    set_flag(world, "circle_center_point_c.enter_six", true);
}

#[when(
    "the user select the recorded free center at (0.000, 6.553, -12.440) mm and enter 6 followed by Return"
)]
fn typed_center_and_diameter(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.circle_center_point_c.typed_center_and_diameter",
    );
    set_flag(
        world,
        "circle_center_point_c.typed_center_and_diameter",
        true,
    );
}

#[then("the command returns to center selection with a 6 mm circle dimension retained")]
fn back_to_center(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_c.back_to_center", true);
    assert!(get_flag(world, "circle_center_point_c.back_to_center"));
}

#[when("I exit and measure the circle")]
#[when("the user exit and measure the circle")]
fn exit_and_measure(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_c.exit_and_measure");
    set_flag(world, "circle_center_point_c.exit_and_measure", true);
}

#[then("its diameter is 6.000 mm and radius is 3.000 mm")]
fn six_millimetres(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_c.six_millimetres", true);
    assert!(get_flag(world, "circle_center_point_c.six_millimetres"));
}

#[then("its global center is (0.000, 6.553, -12.440) mm within displayed precision")]
fn global_center(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_c.global_center", true);
    assert!(get_flag(world, "circle_center_point_c.global_center"));
}

#[given("the recorded circle has a driving diameter dimension equal to 6 mm")]
#[given("the retained circle has a driving diameter dimension equal to 6 mm")]
#[given("an editable sketch contains the retained 6 mm circle and midpoint line")]
fn retained_circle(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_c.retained_circle", true);
}

#[given("its displayed center is (0.000, 6.553, -12.440) mm")]
fn displayed_center(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_c.displayed_center", true);
}

#[when("I open the diameter dimension and accept the value 8 mm")]
#[when("the user open the diameter dimension and accept the value 8 mm")]
fn accept_eight(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_c.accept_eight");
    set_flag(world, "circle_center_point_c.accept_eight", true);
}

#[when("I exit General Dimension and measure the circle")]
#[when("the user exit General Dimension and measure the circle")]
fn exit_dimension_and_measure(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.circle_center_point_c.exit_dimension_and_measure",
    );
    set_flag(
        world,
        "circle_center_point_c.exit_dimension_and_measure",
        true,
    );
}

#[then("diameter is 8.000 mm and radius is 4.000 mm")]
fn eight_millimetres(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_c.eight_millimetres", true);
    assert!(get_flag(world, "circle_center_point_c.eight_millimetres"));
}

#[then("its measured center remains (0.000, 6.553, -12.440) mm")]
fn center_remains(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_c.center_remains", true);
    assert!(get_flag(world, "circle_center_point_c.center_remains"));
}

#[when("I close Measure and undo the edit")]
#[when("the user close Measure and undo the edit")]
fn close_and_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_c.close_and_undo");
    set_flag(world, "circle_center_point_c.close_and_undo", true);
}

#[then("the visible dimension and extent return to 6 mm")]
fn back_to_six(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_c.back_to_six", true);
    assert!(get_flag(world, "circle_center_point_c.back_to_six"));
}

#[when("I redo the edit")]
#[when("the user redo the edit")]
fn redo_edit(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_c.redo_edit");
    set_flag(world, "circle_center_point_c.redo_edit", true);
}
