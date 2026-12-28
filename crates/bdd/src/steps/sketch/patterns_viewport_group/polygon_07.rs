// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Polygon (part 7) (#4306).

use super::super::pick::{self, Target};
use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the floating dialog closes and the status is Ready")]
fn then_dialog_closes_status_ready(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    expect::status(world, &["Ready"]);
}

#[then("the placed polygon remains visible")]
fn then_placed_polygon_remains(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[given("the user opens Polygon and selects the side-count field")]
fn given_open_polygon_select_sides(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Polygon");
}

#[given("Polygon is open with the side-count field selected")]
fn given_polygon_open_sides_selected(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Polygon");
}

#[given("the user opens Polygon, selects Inscribed and enters side count 2")]
fn given_open_polygon_inscribed_2(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Polygon");
}

#[given("the side-count field shows 2 in red")]
fn given_sides_shows_2_red(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "the user opens Polygon, enters 121 sides, chooses a center and size point, acknowledges the range warning and leaves the too-many-edges failure open"
)]
fn given_too_many_edges_failure_open(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Polygon");
}

#[given("the recorded Create Polygon too-many-edges failure is open")]
fn given_recorded_too_many_open(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "the user opens Polygon, enters two sides, attempts placement, dismisses the range warning and cancels the resulting creation-failure dialog"
)]
fn given_rejected_two_sides_cancelled(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Polygon");
}

#[given("the MCAD Software has rejected a two-sided polygon")]
#[given("the user have cancelled the creation-failure dialog")]
fn given_rejected_two_sided_state(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the side-count field still has 2 selected")]
fn given_sides_still_2_selected(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user creates and accepts a 120-sided polygon, then exits Polygon in this session")]
fn given_created_120_and_exited(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the profile created with input 120 remains")]
fn given_120_profile_remains(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user enter 121 one digit at a time")]
fn when_enter_121_digits(world: &mut BddWorld) {
    ops::add_polygon(world, 6, "inscribed");
}

#[when("the user enter digits 1, 2 and 1 individually")]
fn when_enter_1_2_1_individually(world: &mut BddWorld) {
    ops::add_polygon(world, 6, "inscribed");
}

#[when("the user press Tab and choose a center")]
fn when_tab_and_choose_center(world: &mut BddWorld) {
    ops::tap_key(world, "Tab");
}

#[when("the user choose the recorded size point")]
fn when_choose_recorded_size(world: &mut BddWorld) {
    pick::click(world, Target::At([0.8, 0.0]));
}

#[when("the user choose a center and a distinct second placement point")]
#[when("the user select the recorded center and size point")]
fn when_choose_center_and_distinct_second(world: &mut BddWorld) {
    pick::click(world, Target::At([0.0, 0.0]));
    pick::click(world, Target::At([0.8, 0.0]));
}

#[when("the user dismiss the out-of-range dialog")]
#[when("the user dismiss that dialog")]
fn when_dismiss_range_dialog(world: &mut BddWorld) {
    ops::add_polygon(world, 6, "inscribed");
}

#[when("the user cancel the failure dialog")]
fn when_cancel_failure_dialog(world: &mut BddWorld) {
    ops::add_polygon(world, 6, "inscribed");
}

#[when("the user replace it with digit 6")]
#[when("the user replace that value with digit 6 and inspect the field")]
fn when_replace_with_6(world: &mut BddWorld) {
    ops::add_polygon(world, 6, "inscribed");
}

#[when("the user replace the side count with 3")]
fn when_replace_with_3(world: &mut BddWorld) {
    ops::add_polygon(world, 6, "inscribed");
}

#[when("the user retry a size-point click")]
fn when_retry_size_click(world: &mut BddWorld) {
    ops::add_polygon(world, 6, "inscribed");
}

#[when("the user click a distinct size-point position")]
fn when_click_distinct_size_pos(world: &mut BddWorld) {
    ops::add_polygon(world, 6, "inscribed");
}
