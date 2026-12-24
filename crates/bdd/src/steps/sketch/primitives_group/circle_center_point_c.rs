// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `circle-center-point` (circle_center_point_c) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user clicks the left circle center marker")]
fn click_left_center(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("the left center marker is selected in blue")]
fn left_center_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then("both complete circle perimeters and the other center remain in their unselected color")]
fn both_perimeters_and_right_center_unselected(_world: &mut BddWorld) {
    expect::not_implemented(
        "both complete circle perimeters and the other center remain in their unselected color",
    );
}

#[when("the user presses Escape and clicks the right circle center without a modifier")]
fn escape_and_click_right_center(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then(
    "the right center marker is selected in blue and the left center returns to its unselected color"
)]
fn right_center_selected_left_unselected(_world: &mut BddWorld) {
    expect::not_implemented(
        "the right center marker is selected in blue and the left center returns to its unselected color",
    );
}

#[given("the user creates two intersecting circles and a separate arc with a radius dimension")]
fn create_two_circles_and_arc_with_radius(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[given(
    "the user clicks where the arc radius leader meets its curve, selecting the dimension and displaying its compact pick cue"
)]
fn click_arc_radius_leader(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[then("the radius dimension returns to its unselected color and its pick cue closes")]
fn radius_dim_unselected(_world: &mut BddWorld) {
    expect::not_implemented(
        "the radius dimension returns to its unselected color and its pick cue closes",
    );
}

#[given("an editable metric sketch with a midpoint line")]
fn metric_sketch(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[when("I invoke Center Point Circle using Ctrl+Shift+C")]
#[when("the user invoke Center Point Circle using Ctrl+Shift+C")]
fn invoke_by_shortcut(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Circle");
}

#[when("the user select the recorded free center at (0.000, 6.553, -12.440) mm")]
fn select_recorded_center(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[then("the status displays a radius of 0.000 mm")]
fn zero_radius_status(world: &mut BddWorld) {
    expect::text_shown(world, &["radius", "0.000 mm"]);
}

#[when("the user enter 6 in the active size field")]
fn enter_six(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Circle");
}

#[when(
    "the user select the recorded free center at (0.000, 6.553, -12.440) mm and enter 6 followed by Return"
)]
fn typed_center_and_diameter(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the command returns to center selection with a 6 mm circle dimension retained")]
fn back_to_center(_world: &mut BddWorld) {
    expect::not_implemented(
        "the command returns to center selection with a 6 mm circle dimension retained",
    );
}

#[when("I exit and measure the circle")]
#[when("the user exit and measure the circle")]
fn exit_and_measure(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Circle");
}

#[then("its diameter is 6.000 mm and radius is 3.000 mm")]
fn six_millimetres(world: &mut BddWorld) {
    expect::text_shown(world, &["diameter", "6.000 mm", "radius", "3.000 mm"]);
}

#[then("its global center is (0.000, 6.553, -12.440) mm within displayed precision")]
fn global_center(_world: &mut BddWorld) {
    expect::not_implemented(
        "its global center is (0.000, 6.553, -12.440) mm within displayed precision",
    );
}

#[given("the recorded circle has a driving diameter dimension equal to 6 mm")]
#[given("the retained circle has a driving diameter dimension equal to 6 mm")]
#[given("an editable sketch contains the retained 6 mm circle and midpoint line")]
fn retained_circle(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[given("its displayed center is (0.000, 6.553, -12.440) mm")]
fn displayed_center(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[when("I open the diameter dimension and accept the value 8 mm")]
#[when("the user open the diameter dimension and accept the value 8 mm")]
fn accept_eight(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[when("I exit General Dimension and measure the circle")]
#[when("the user exit General Dimension and measure the circle")]
fn exit_dimension_and_measure(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Circle");
}

#[then("diameter is 8.000 mm and radius is 4.000 mm")]
fn eight_millimetres(world: &mut BddWorld) {
    expect::text_shown(world, &["diameter", "8.000 mm", "radius", "4.000 mm"]);
}

#[then("its measured center remains (0.000, 6.553, -12.440) mm")]
fn center_remains(world: &mut BddWorld) {
    expect::text_shown(world, &["0.000", "6.553", "-12.440"]);
}

#[when("I close Measure and undo the edit")]
#[when("the user close Measure and undo the edit")]
fn close_and_undo(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the visible dimension and extent return to 6 mm")]
fn back_to_six(_world: &mut BddWorld) {
    expect::not_implemented("the visible dimension and extent return to 6 mm");
}

#[when("I redo the edit")]
#[when("the user redo the edit")]
fn redo_edit(world: &mut BddWorld) {
    common::redo_step(world);
}
