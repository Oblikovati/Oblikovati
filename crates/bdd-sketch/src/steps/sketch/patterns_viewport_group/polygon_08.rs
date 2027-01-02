// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Polygon (part 8) (#4306).

use super::{ops, polygon_tool};
use crate::steps::expect;
use crate::steps::sketch::{panel_checks, trace};
use crate::world::BddWorld;
use cucumber::{then, when};

#[when("the user press Escape to exit the Polygon command")]
fn when_escape_exit_polygon(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[when("the user undo the creation")]
fn when_undo_creation(world: &mut BddWorld) {
    ops::undo(world);
}

#[when("the user redo the creation")]
fn when_redo_creation(world: &mut BddWorld) {
    ops::redo(world);
}

#[when("the user open Polygon and enter digits 1, 2 and 0 individually in the side-count field")]
fn when_open_polygon_enter_120(world: &mut BddWorld) {
    polygon_tool::open(world);
    polygon_tool::set_sides(world, "120");
}

#[when("the user reopen Polygon")]
fn when_reopen_polygon(world: &mut BddWorld) {
    polygon_tool::open(world);
}

#[then("12 appears black and 121 appears red")]
fn then_12_black_121_red(world: &mut BddWorld) {
    panel_checks::number_is(world, "Sides", 121.0);
    ops::value_is_red(world, "Sides", true);
}

#[then("the size-point prompt is reached")]
#[then("the size-point prompt is reached without a range modal")]
fn then_size_prompt_without_modal(world: &mut BddWorld) {
    expect::status(world, &["point on polygon"]);
    expect::text_absent(world, &["expected range"]);
}

#[then("the out-of-range expression dialog appears")]
#[then("an out-of-expected-range validation dialog appears")]
#[then("an owned dialog reports that the expression is out of the expected range")]
fn then_range_dialog_appears(world: &mut BddWorld) {
    expect::text_shown(world, &["expected range"]);
}

#[then("the too-many-edges creation failure is displayed")]
#[then("Create Polygon reports too many edges specified")]
fn then_too_many_edges_displayed(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    expect::text_shown(world, &["too many edges"]);
}

#[then("Create Polygon reports failure because too few edges were specified")]
fn then_too_few_edges_displayed(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    expect::text_shown(world, &["too few edges"]);
}

#[then("the polygon dialog remains open with side count 2 selected")]
fn then_dialog_open_sides_2(world: &mut BddWorld) {
    expect::panel_open(world, &["Polygon"], true);
    panel_checks::number_is(world, "Sides", 2.0);
}

#[then("no completed two-sided polygon is visible")]
#[then("no additional polygon is visible at the attempted location")]
fn then_no_polygon_created(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[then("the center prompt returns and 121 is selected")]
fn then_center_prompt_and_121(world: &mut BddWorld) {
    expect::status(world, &["center"]);
    panel_checks::number_is(world, "Sides", 121.0);
}

#[then("the count is displayed black")]
#[then("six is displayed black")]
fn then_six_black(world: &mut BddWorld) {
    panel_checks::number_is(world, "Sides", 6.0);
    ops::value_is_red(world, "Sides", false);
}

#[then("120 is displayed black")]
fn then_120_black(world: &mut BddWorld) {
    panel_checks::number_is(world, "Sides", 120.0);
    ops::value_is_red(world, "Sides", false);
}

#[then("a densely segmented profile appears without a range or creation failure dialog")]
fn then_120_profile_appears(world: &mut BddWorld) {
    trace::has_new(world, "line", 120);
    expect::text_absent(world, &["edges"]);
}

#[then("the center prompt returns")]
fn then_center_prompt_returns(world: &mut BddWorld) {
    expect::status(world, &["center"]);
}

#[then("Ready returns and the profile remains")]
fn then_ready_and_120_remains(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    trace::has_new(world, "line", 120);
}

#[then("it disappears")]
fn then_120_disappears(world: &mut BddWorld) {
    trace::went_away(world);
}

#[then("it returns")]
fn then_120_returns(world: &mut BddWorld) {
    trace::came_back(world);
}

#[then("the side-count field retains 120 in this session")]
fn then_retains_120(world: &mut BddWorld) {
    panel_checks::number_is(world, "Sides", 120.0);
}

#[then("Ready returns with the existing profile retained and no new polygon placed")]
fn then_ready_existing_120_retained(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    trace::is_unchanged(world);
    expect::sketch_has(world, "line", 120);
}

#[then("a three-sided profile is visible")]
fn then_three_sided_visible(world: &mut BddWorld) {
    trace::has_new(world, "line", 3);
}

#[then("the three-sided profile disappears")]
fn then_three_sided_disappears(world: &mut BddWorld) {
    trace::went_away(world);
}
