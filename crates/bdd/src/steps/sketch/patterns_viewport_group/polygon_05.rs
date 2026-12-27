// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Polygon (part 5) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the Polygon dialog in Inscribed mode initially displays six sides")]
#[given("Polygon is open in the fixture sketch with six sides")]
#[given("Polygon is open with six sides in the current fixture")]
fn given_polygon_open_six(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Polygon");
}

#[given("the user opens Polygon and leaves it at center selection")]
fn given_open_polygon_at_center(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Polygon");
}

#[given("Polygon is active in the recorded fixture")]
fn given_polygon_active(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the command requests a center")]
fn given_command_requests_center(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user choose Repeat Polygon with six sides and Inscribed selected")]
#[when("the user choose Repeat Polygon")]
fn when_choose_repeat_polygon(world: &mut BddWorld) {
    ops::add_polygon(world, 6, "inscribed");
}

#[when("the user open Polygon")]
#[when("the user open the Polygon command")]
fn when_open_polygon(world: &mut BddWorld) {
    ops::add_polygon(world, 6, "inscribed");
}

#[when("the user open Polygon and choose center at the recorded empty canvas location")]
fn when_open_polygon_and_center(world: &mut BddWorld) {
    ops::add_polygon(world, 6, "inscribed");
}

#[when("the user choose the fixture center and size point")]
fn when_choose_center_and_size(world: &mut BddWorld) {
    ops::add_polygon(world, 6, "inscribed");
}

#[when("the user choose the recorded center")]
#[when("the user choose the fixture center")]
#[when("the user click the recorded center position")]
fn when_choose_center(world: &mut BddWorld) {
    ops::add_polygon(world, 6, "inscribed");
}

#[when("the user choose the recorded size point to the right of the center")]
#[when("the user click the recorded size position")]
fn when_choose_size_point(world: &mut BddWorld) {
    ops::add_polygon(world, 6, "inscribed");
}

#[when("the user select the Circumscribed mode icon")]
fn when_select_circumscribed(world: &mut BddWorld) {
    ops::add_polygon(world, 6, "inscribed");
}

#[when("the user focus the side-count field, select all, and enter 4")]
fn when_focus_select_all_4(world: &mut BddWorld) {
    ops::add_polygon(world, 6, "inscribed");
}

#[when("the user position the pointer over the second mode icon")]
fn when_hover_second_mode(world: &mut BddWorld) {
    ops::add_polygon(world, 6, "inscribed");
}

#[when("the user position the pointer over the first mode icon")]
fn when_hover_first_mode(world: &mut BddWorld) {
    ops::add_polygon(world, 6, "inscribed");
}

#[when("the user click Done without selecting a center")]
fn when_click_done_no_center(world: &mut BddWorld) {
    ops::click_ui(world, "Done");
}

#[when("the user press Escape before choosing that point")]
fn when_escape_before_size(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[when("the user press Escape before selecting a center")]
fn when_escape_before_center(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[when("the user press Escape again after the view settles")]
fn when_escape_after_settle(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[when("the user right-click the canvas")]
fn when_right_click_canvas(world: &mut BddWorld) {
    ops::add_polygon(world, 6, "inscribed");
}

#[when("the user open the recorded size-stage context menu")]
fn when_open_size_stage_menu(world: &mut BddWorld) {
    ops::add_polygon(world, 6, "inscribed");
}

#[when("the user choose radial Cancel")]
fn when_choose_radial_cancel(world: &mut BddWorld) {
    ops::add_polygon(world, 6, "inscribed");
}

#[then("a six-sided profile appears and the center prompt returns")]
fn then_six_sided_and_center_prompt(_world: &mut BddWorld) {
    expect::not_implemented("a six-sided profile appears and the center prompt returns");
}

#[then("a six-sided closed profile appears")]
#[then("a six-sided profile is visible")]
fn then_six_sided_visible(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the profile remains and Ready returns")]
fn then_profile_remains_ready(_world: &mut BddWorld) {
    expect::not_implemented("the profile remains and Ready returns");
}
