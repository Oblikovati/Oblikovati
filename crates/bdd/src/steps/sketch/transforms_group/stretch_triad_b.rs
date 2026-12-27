// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (triad_steps part b) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the marking menu and Select All entry are visible")]
fn marking_menu_select_all_visible(_world: &mut BddWorld) {
    expect::not_implemented("the marking menu and Select All entry are visible");
}

#[when("Select All is clicked")]
fn select_all_clicked(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("visible sketch curves are highlighted blue")]
fn visible_curves_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("visible sketch curves are highlighted blue");
}

#[then("the status requests Click to continue")]
fn status_click_to_continue(world: &mut BddWorld) {
    expect::status(world, &["Click to continue"]);
}

#[then("Stretch closes and selection highlights clear")]
fn stretch_closes_highlights_clear(_world: &mut BddWorld) {
    expect::not_implemented("Stretch closes and selection highlights clear");
}

#[then("the baseline geometry remains visibly in place")]
fn baseline_geom_in_place(_world: &mut BddWorld) {
    expect::not_implemented("the baseline geometry remains visibly in place");
}

#[when("the whole curve is enclosed by a right-to-left drag")]
fn whole_curve_rtl_drag(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("no blue selected highlight is visible")]
fn no_blue_highlight(_world: &mut BddWorld) {
    expect::not_implemented("no blue selected highlight is visible");
}

#[when("Stretch is opened")]
fn stretch_is_opened(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("geometry selection is active")]
fn geom_selection_active(_world: &mut BddWorld) {
    expect::not_implemented("geometry selection is active");
}

#[given("the isolated fx80 dependency pair")]
fn isolated_fx80_dep_pair(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("both constraint policies are set to Never before geometry selection")]
fn both_never_before_selection(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("the upper line and its left endpoint base are selected")]
fn upper_line_and_left_base_selected(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("endpoint input is active without a constraint question")]
fn endpoint_input_active_no_q(_world: &mut BddWorld) {
    expect::not_implemented("endpoint input is active without a constraint question");
}

#[when("the upward target is clicked")]
fn upward_target_clicked(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("no visible displacement is accepted")]
fn no_visible_disp_accepted(_world: &mut BddWorld) {
    expect::not_implemented("no visible displacement is accepted");
}

#[then("endpoint input remains active")]
fn endpoint_input_remains_active(_world: &mut BddWorld) {
    expect::not_implemented("endpoint input remains active");
}

#[when("both policies are restored to Prompt")]
fn both_policies_restored_prompt(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[then("Stretch closes with both line rows and fx80 visibly unchanged")]
fn stretch_closes_fx80_unchanged(_world: &mut BddWorld) {
    expect::not_implemented("Stretch closes with both line rows and fx80 visibly unchanged");
}
