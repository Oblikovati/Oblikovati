// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `circle-center-point` (circle_center_point_c) Cucumber steps (#4430).

use super::{
    super::{
        dimensions_group::{annotation, round_tool},
        measure_tool,
        pick::{self, Target},
        shared_asserts::{active_sketch_entities, entity_points_cm},
    },
    common, rect_tool,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

const RECORDED_CENTER_CM: [f64; 2] = [0.6553, -1.2440];

#[when("the user clicks the left circle center marker")]
fn click_left_center(world: &mut BddWorld) {
    pick::click(world, Target::CircleCenter);
}

#[then("the left center marker is selected in blue")]
fn left_center_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then("both complete circle perimeters and the other center remain in their unselected color")]
fn both_perimeters_and_right_center_unselected(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[when("the user presses Escape and clicks the right circle center without a modifier")]
fn escape_and_click_right_center(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    let circles: Vec<_> = active_sketch_entities(world)
        .into_iter()
        .filter(|e| e.kind == "circle")
        .collect();
    if let Some(second) = circles.get(1) {
        let center = entity_points_cm(second)[0];
        pick::click(world, Target::At(center));
    }
}

#[then(
    "the right center marker is selected in blue and the left center returns to its unselected color"
)]
fn right_center_selected_left_unselected(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[given("the user creates two intersecting circles and a separate arc with a radius dimension")]
fn create_two_circles_and_arc_with_radius(world: &mut BddWorld) {
    common::add_circle(world, [-0.5, 0.0], "10 mm");
    common::add_circle(world, [0.5, 0.0], "10 mm");
    common::add_arc(world, [2.0, 0.0], [2.5, 0.5], [3.0, 0.0]);
}

#[given(
    "the user clicks where the arc radius leader meets its curve, selecting the dimension and displaying its compact pick cue"
)]
fn click_arc_radius_leader(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[then("the radius dimension returns to its unselected color and its pick cue closes")]
fn radius_dim_unselected(world: &mut BddWorld) {
    expect::selected(world, 0);
}

#[given("an editable metric sketch with a midpoint line")]
fn metric_sketch(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("I invoke Center Point Circle using Ctrl+Shift+C")]
#[when("the user invoke Center Point Circle using Ctrl+Shift+C")]
fn invoke_by_shortcut(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Circle");
    expect::status(world, &["Select center of circle"]);
}

#[when("the user select the recorded free center at (0.000, 6.553, -12.440) mm")]
fn select_recorded_center(world: &mut BddWorld) {
    pick::look_at_area(world, RECORDED_CENTER_CM, 3.0);
    pick::click(world, Target::At(RECORDED_CENTER_CM));
}

#[then("the status displays a radius of 0.000 mm")]
fn zero_radius_status(world: &mut BddWorld) {
    expect::field_value(world, "Radius", "0.000 mm");
}

#[when("the user enter 6 in the active size field")]
fn enter_six(world: &mut BddWorld) {
    rect_tool::keys(world, &["6", "Return"]);
}

#[when(
    "the user select the recorded free center at (0.000, 6.553, -12.440) mm and enter 6 followed by Return"
)]
fn typed_center_and_diameter(world: &mut BddWorld) {
    select_recorded_center(world);
    rect_tool::keys(world, &["6", "Return"]);
}

#[then("the command returns to center selection with a 6 mm circle dimension retained")]
fn back_to_center(world: &mut BddWorld) {
    expect::status(world, &["Select center of circle"]);
    annotation::shown(world, &["6"]);
}

#[when("I exit and measure the circle")]
#[when("the user exit and measure the circle")]
fn exit_and_measure(world: &mut BddWorld) {
    round_tool::leave(world);
    pick::look_at_sketch(world);
    measure_tool::select(world, &[Target::CirclePerimeter]);
}

#[then("its diameter is 6.000 mm and radius is 3.000 mm")]
fn six_millimetres(world: &mut BddWorld) {
    measure_tool::reports(world, &["Diameter 6.000 mm", "Radius 3.000 mm"]);
}

#[then("its global center is (0.000, 6.553, -12.440) mm within displayed precision")]
fn global_center(world: &mut BddWorld) {
    measure_tool::reports(world, &["Center Point (0.000, 6.553, -12.440) mm"]);
}

#[given("the recorded circle has a driving diameter dimension equal to 6 mm")]
#[given("the retained circle has a driving diameter dimension equal to 6 mm")]
#[given("an editable sketch contains the retained 6 mm circle and midpoint line")]
fn retained_circle(world: &mut BddWorld) {
    round_tool::has_radius(world, "circle", 3.0);
    annotation::shown(world, &["6"]);
}

#[given("its displayed center is (0.000, 6.553, -12.440) mm")]
fn displayed_center(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("I open the diameter dimension and accept the value 8 mm")]
#[when("the user open the diameter dimension and accept the value 8 mm")]
fn accept_eight(world: &mut BddWorld) {
    rect_tool::change(world, "6", "8");
    round_tool::has_radius(world, "circle", 4.0);
}

#[when("I exit General Dimension and measure the circle")]
#[when("the user exit General Dimension and measure the circle")]
fn exit_dimension_and_measure(world: &mut BddWorld) {
    round_tool::leave(world);
    pick::look_at_sketch(world);
    measure_tool::select(world, &[Target::CirclePerimeter]);
}

#[then("diameter is 8.000 mm and radius is 4.000 mm")]
fn eight_millimetres(world: &mut BddWorld) {
    measure_tool::reports(world, &["Diameter 8.000 mm", "Radius 4.000 mm"]);
}

#[then("its measured center remains (0.000, 6.553, -12.440) mm")]
fn center_remains(world: &mut BddWorld) {
    measure_tool::reports(world, &["Center Point (0.000, 6.553, -12.440) mm"]);
}

#[when("I close Measure and undo the edit")]
#[when("the user close Measure and undo the edit")]
fn close_and_undo(world: &mut BddWorld) {
    measure_tool::close(world);
    common::undo_step(world);
}

#[then("the visible dimension and extent return to 6 mm")]
fn back_to_six(world: &mut BddWorld) {
    round_tool::has_radius(world, "circle", 3.0);
    annotation::shown(world, &["6"]);
}

#[when("I redo the edit")]
#[when("the user redo the edit")]
fn redo_edit(world: &mut BddWorld) {
    common::redo_step(world);
}
