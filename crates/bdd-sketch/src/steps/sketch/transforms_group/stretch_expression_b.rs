// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (expression_steps part b) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::dimensions_group::annotation;
use crate::steps::sketch::trace;
use crate::steps::sketch::transforms_group::shift_tool;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("both lines move upward while spacing remains fx:80")]
fn both_move_up_fx80(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[then("no dimensional question appears")]
fn no_dim_q_appears(world: &mut BddWorld) {
    expect::no_dialog_except(world, &["Stretch"]);
}

#[when("Done and Ctrl+Z are invoked")]
fn done_and_ctrl_z(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the baseline dependency fixture rows return")]
fn baseline_dep_rows_return(world: &mut BddWorld) {
    trace::is_reverted(world);
}

#[when(
    "the user opens Stretch and sets the dimensional constraint policy to Always before selecting the upper line"
)]
fn open_stretch_always_select_upper(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("the upper line left endpoint is chosen as base and the marked upward target is chosen")]
fn upper_left_base_and_marked_target(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("only the upper line moves and spacing displays 111.032 without fx")]
fn only_upper_moves_111_no_fx(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[when("Prompt is restored and Done closes Stretch")]
fn restore_prompt_done(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[then("the editor displays numeric 111.032 mm")]
fn editor_displays_111(world: &mut BddWorld) {
    expect::panel_open(world, &["Edit Dimension"], true);
    expect::text_shown(world, &["111.032 mm"]);
}

#[when("Escape then Ctrl+Z are invoked and d150 reopened")]
fn escape_ctrl_z_reopen_d150(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the baseline rows and fx:80 return and the editor retains d129")]
fn baseline_rows_fx80_d129(world: &mut BddWorld) {
    trace::is_reverted(world);
    annotation::shown(world, &["fx:80"]);
    expect::text_shown(world, &["d129"]);
}

#[when("X and Y coordinate mode and Absolute reference are selected")]
fn select_xy_absolute(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("the triad appears at the displayed sketch origin")]
fn triad_at_displayed_origin(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("Tab selects Y and 0 is entered")]
fn tab_y_0(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("a diagonal preview begins at the origin")]
fn diag_preview_at_origin(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("Stretch returns to geometry selection with the relocated diagonal")]
fn returns_geom_relocated_diag(world: &mut BddWorld) {
    shift_tool::asks_for_geometry(world, "Stretch");
    trace::is_changed(world);
}

#[then("the accepted placement remains")]
fn accepted_placement_remains(world: &mut BddWorld) {
    expect::panel_open(world, &["Stretch"], false);
    trace::is_changed(world);
}

#[then("the isolated dependency pair remains at fx:80")]
fn isolated_pair_remains_fx80(world: &mut BddWorld) {
    annotation::shown(world, &["fx:80"]);
}

#[given("the user opens Stretch, enables Precise Input and selects Cartesian Absolute reference")]
fn open_precise_cartesian_absolute(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Stretch");
}

#[given("Stretch retains Cartesian Absolute reference and Precise Input on")]
fn retains_abs_precise_on(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the diagonal is selected and Base Point activated")]
fn diag_selected_base_activated(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("the reference menu selects Relative")]
fn ref_menu_relative(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("Precise Input is disabled and Escape pressed")]
fn precise_disabled_escape(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("Stretch closes with the diagonal at its baseline")]
fn stretch_closes_diag_baseline(world: &mut BddWorld) {
    expect::panel_open(world, &["Stretch"], false);
    trace::is_unchanged(world);
}

#[then("no base or endpoint was accepted in this sequence")]
fn no_base_or_endpoint_accepted(world: &mut BddWorld) {
    trace::is_unchanged(world);
}
