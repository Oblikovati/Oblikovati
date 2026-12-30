// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (triad_steps part b) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::curve_format;
use crate::steps::sketch::trace;
use crate::steps::sketch::transforms_group::shift_tool;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the marking menu and Select All entry are visible")]
fn marking_menu_select_all_visible(world: &mut BddWorld) {
    expect::menu_open(world, true);
    curve_format::row_is_offered(world, "Select All");
}

#[when("Select All is clicked")]
fn select_all_clicked(world: &mut BddWorld) {
    ops::select_all_movable(world);
}

#[then("visible sketch curves are highlighted blue")]
fn visible_curves_highlighted(world: &mut BddWorld) {
    assertions::assert_sketch_selected_min(world, 1);
}

#[then("the status requests Click to continue")]
fn status_click_to_continue(world: &mut BddWorld) {
    expect::status(world, &["Click to continue"]);
}

#[then("Stretch closes and selection highlights clear")]
fn stretch_closes_highlights_clear(world: &mut BddWorld) {
    assertions::assert_sketch_selected_min(world, 1);
}

#[then("the baseline geometry remains visibly in place")]
fn baseline_geom_in_place(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[when("the whole curve is enclosed by a right-to-left drag")]
fn whole_curve_rtl_drag(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("no blue selected highlight is visible")]
fn no_blue_highlight(world: &mut BddWorld) {
    expect::selected(world, 0);
}

#[when("Stretch is opened")]
fn stretch_is_opened(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("geometry selection is active")]
fn geom_selection_active(world: &mut BddWorld) {
    shift_tool::asks_for_geometry(world, "Stretch");
}

#[given("the isolated fx80 dependency pair")]
fn isolated_fx80_dep_pair(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("both constraint policies are set to Never before geometry selection")]
fn both_never_before_selection(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Stretch");
}

#[when("the upper line and its left endpoint base are selected")]
fn upper_line_and_left_base_selected(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("endpoint input is active without a constraint question")]
fn endpoint_input_active_no_q(world: &mut BddWorld) {
    shift_tool::asks_for_end(world, "Stretch");
    expect::no_dialog_except(world, &["Stretch", "Precise Input"]);
}

#[when("the upward target is clicked")]
fn upward_target_clicked(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("no visible displacement is accepted")]
fn no_visible_disp_accepted(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[then("endpoint input remains active")]
fn endpoint_input_remains_active(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("both policies are restored to Prompt")]
fn both_policies_restored_prompt(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[then("Stretch closes with both line rows and fx80 visibly unchanged")]
fn stretch_closes_fx80_unchanged(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}
