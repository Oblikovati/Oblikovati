// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Polygon (part 8) (#4306).

use super::ops;
use crate::steps::expect;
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
    ops::add_polygon(world, 6, "inscribed");
}

#[when("the user reopen Polygon")]
fn when_reopen_polygon(world: &mut BddWorld) {
    ops::add_polygon(world, 6, "inscribed");
}

#[then("12 appears black and 121 appears red")]
fn then_12_black_121_red(_world: &mut BddWorld) {
    expect::not_implemented("12 appears black and 121 appears red");
}

#[then("the size-point prompt is reached")]
#[then("the size-point prompt is reached without a range modal")]
fn then_size_prompt_without_modal(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the out-of-range expression dialog appears")]
#[then("an out-of-expected-range validation dialog appears")]
#[then("an owned dialog reports that the expression is out of the expected range")]
fn then_range_dialog_appears(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the too-many-edges creation failure is displayed")]
#[then("Create Polygon reports too many edges specified")]
fn then_too_many_edges_displayed(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("Create Polygon reports failure because too few edges were specified")]
fn then_too_few_edges_displayed(_world: &mut BddWorld) {
    expect::not_implemented("Create Polygon reports failure because too few edges were specified");
}

#[then("the polygon dialog remains open with side count 2 selected")]
fn then_dialog_open_sides_2(_world: &mut BddWorld) {
    expect::not_implemented("the polygon dialog remains open with side count 2 selected");
}

#[then("no completed two-sided polygon is visible")]
#[then("no additional polygon is visible at the attempted location")]
fn then_no_polygon_created(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the center prompt returns and 121 is selected")]
fn then_center_prompt_and_121(_world: &mut BddWorld) {
    expect::not_implemented("the center prompt returns and 121 is selected");
}

#[then("the count is displayed black")]
#[then("six is displayed black")]
fn then_six_black(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("120 is displayed black")]
fn then_120_black(_world: &mut BddWorld) {
    expect::not_implemented("120 is displayed black");
}

#[then("a densely segmented profile appears without a range or creation failure dialog")]
fn then_120_profile_appears(_world: &mut BddWorld) {
    expect::not_implemented(
        "a densely segmented profile appears without a range or creation failure dialog",
    );
}

#[then("the center prompt returns")]
fn then_center_prompt_returns(_world: &mut BddWorld) {
    expect::not_implemented("the center prompt returns");
}

#[then("Ready returns and the profile remains")]
fn then_ready_and_120_remains(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns and the profile remains");
}

#[then("it disappears")]
fn then_120_disappears(_world: &mut BddWorld) {
    expect::not_implemented("it disappears");
}

#[then("it returns")]
fn then_120_returns(_world: &mut BddWorld) {
    expect::not_implemented("it returns");
}

#[then("the side-count field retains 120 in this session")]
fn then_retains_120(_world: &mut BddWorld) {
    expect::not_implemented("the side-count field retains 120 in this session");
}

#[then("Ready returns with the existing profile retained and no new polygon placed")]
fn then_ready_existing_120_retained(_world: &mut BddWorld) {
    expect::not_implemented(
        "Ready returns with the existing profile retained and no new polygon placed",
    );
}

#[then("a three-sided profile is visible")]
fn then_three_sided_visible(_world: &mut BddWorld) {
    expect::not_implemented("a three-sided profile is visible");
}

#[then("the three-sided profile disappears")]
fn then_three_sided_disappears(_world: &mut BddWorld) {
    expect::not_implemented("the three-sided profile disappears");
}
