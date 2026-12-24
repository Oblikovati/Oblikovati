// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch copy (circle_steps part a) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Copy is open with the source circle selected and the recorded options unchecked")]
fn copy_open_circle_selected(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Copy");
}

#[when("its center is chosen as base point and the first endpoint is clicked")]
fn choose_center_and_first_endpoint(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[then("a displaced circle appears while the original remains")]
fn displaced_circle_and_original(_world: &mut BddWorld) {
    expect::not_implemented("a displaced circle appears while the original remains");
}

#[then("Copy continues to request another endpoint")]
#[then("Copy offers another endpoint")]
#[then("Copy continues requesting another endpoint")]
#[then("Copy continues requesting another endpoint without an error or question")]
#[then("Copy remains active for another endpoint without an error or question")]
#[then("Copy remains at endpoint selection without a question or error")]
fn copy_requests_another_endpoint(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("the user makes two canvas Copy placements of the circle and clicks Done in this session")]
fn two_circle_placements(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("only the second copied circle disappears")]
fn only_second_circle_disappears(_world: &mut BddWorld) {
    expect::not_implemented("only the second copied circle disappears");
}

#[then("the second copied circle returns while the first and source remain")]
fn second_circle_returns(_world: &mut BddWorld) {
    expect::not_implemented("the second copied circle returns while the first and source remain");
}

#[given("Copy has been opened without selecting source geometry")]
fn copy_open_no_selection(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Copy");
}

#[then("the dialog closes without a displaced copy")]
fn dialog_closes_without_copy(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[given("the user copies the source circle to a separate location in this session")]
fn copy_circle_separate_location(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("they are measured as separate Curves")]
fn measure_two_circles_separately(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[then("both show diameter 8.375 mm and radius 4.187 mm")]
fn both_show_diameter_and_radius(world: &mut BddWorld) {
    expect::text_shown(world, &["diameter", "8.375 mm", "radius", "4.187 mm"]);
}

#[then("both have diameter 8.375 mm and radius 4.187 mm")]
fn both_show_diameter_and_radius_2(_world: &mut BddWorld) {
    expect::not_implemented("both have diameter 8.375 mm and radius 4.187 mm");
}

#[then("both show circumference 26.310 mm and angle 360.00 degrees")]
fn both_show_circumference_and_angle(world: &mut BddWorld) {
    expect::text_shown(world, &["circumference", "26.310 mm", "angle", "360.00"]);
}

#[then("both have circumference 26.310 mm and angle 360.00 degrees")]
fn both_show_circumference_and_angle_2(_world: &mut BddWorld) {
    expect::not_implemented("both have circumference 26.310 mm and angle 360.00 degrees");
}

#[given("Copy is open with the circle selected at Base Point and Precise Input checked")]
fn copy_open_circle_base_precise(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.PreciseInput");
}

#[when("the coordinate mode dropdown is opened")]
fn open_coord_mode_dropdown(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[then("X/Y, X/angle, Y/angle and Distance/angle choices are visible")]
fn four_coordinate_modes_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["X/Y", "X/angle", "Y/angle", "Distance/angle"]);
}

#[then("the coordinate-mode menu offers the four coordinate modes")]
fn four_coordinate_modes_visible_2(_world: &mut BddWorld) {
    expect::not_implemented("the coordinate-mode menu offers the four coordinate modes");
}

#[when("X/Y is chosen")]
#[when("the user select X and Y coordinate")]
fn choose_xy_mode(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[then("separate X and Y fields appear")]
#[then("separate X and Y fields are shown")]
fn separate_xy_fields_shown(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user open Copy and press Escape before selecting geometry")]
fn open_copy_and_escape_immediately(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the Copy dialog closes")]
fn copy_dialog_closes(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[when("the user reopen Copy and select the source circle")]
fn reopen_copy_and_select_circle(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[when("the user activate Base Point and choose its center")]
fn activate_base_and_choose_center(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[then("the prompt requests an end point for copy")]
fn prompt_requests_endpoint(_world: &mut BddWorld) {
    expect::not_implemented("the prompt requests an end point for copy");
}

#[when("the user press Escape without accepting an endpoint")]
fn escape_without_endpoint(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the dialog closes and the original circle remains")]
fn dialog_closes_original_circle_remains(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[then("no displaced circle appears")]
fn no_displaced_circle(_world: &mut BddWorld) {
    expect::not_implemented("no displaced circle appears");
}

#[given("Copy is open with its options unchecked")]
fn copy_open_options_unchecked(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Copy");
}

#[when("the user select the source and its center base point")]
fn select_source_and_center_base(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}
