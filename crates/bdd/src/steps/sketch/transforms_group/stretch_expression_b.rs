// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (expression_steps part b) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("both lines move upward while spacing remains fx:80")]
fn both_move_up_fx80(_world: &mut BddWorld) {
    expect::not_implemented("both lines move upward while spacing remains fx:80");
}

#[then("no dimensional question appears")]
fn no_dim_q_appears(_world: &mut BddWorld) {
    expect::not_implemented("no dimensional question appears");
}

#[when("Done and Ctrl+Z are invoked")]
fn done_and_ctrl_z(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the baseline dependency fixture rows return")]
fn baseline_dep_rows_return(_world: &mut BddWorld) {
    expect::not_implemented("the baseline dependency fixture rows return");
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
fn only_upper_moves_111_no_fx(_world: &mut BddWorld) {
    expect::not_implemented("only the upper line moves and spacing displays 111.032 without fx");
}

#[when("Prompt is restored and Done closes Stretch")]
fn restore_prompt_done(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[then("the editor displays numeric 111.032 mm")]
fn editor_displays_111(_world: &mut BddWorld) {
    expect::not_implemented("the editor displays numeric 111.032 mm");
}

#[when("Escape then Ctrl+Z are invoked and d150 reopened")]
fn escape_ctrl_z_reopen_d150(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the baseline rows and fx:80 return and the editor retains d129")]
fn baseline_rows_fx80_d129(_world: &mut BddWorld) {
    expect::not_implemented("the baseline rows and fx:80 return and the editor retains d129");
}

#[when("X and Y coordinate mode and Absolute reference are selected")]
fn select_xy_absolute(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("the triad appears at the displayed sketch origin")]
fn triad_at_displayed_origin(_world: &mut BddWorld) {
    expect::not_implemented("the triad appears at the displayed sketch origin");
}

#[when("Tab selects Y and 0 is entered")]
fn tab_y_0(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("a diagonal preview begins at the origin")]
fn diag_preview_at_origin(_world: &mut BddWorld) {
    expect::not_implemented("a diagonal preview begins at the origin");
}

#[then("Stretch returns to geometry selection with the relocated diagonal")]
fn returns_geom_relocated_diag(_world: &mut BddWorld) {
    expect::not_implemented("Stretch returns to geometry selection with the relocated diagonal");
}

#[then("the accepted placement remains")]
fn accepted_placement_remains(_world: &mut BddWorld) {
    expect::not_implemented("the accepted placement remains");
}

#[then("the isolated dependency pair remains at fx:80")]
fn isolated_pair_remains_fx80(_world: &mut BddWorld) {
    expect::not_implemented("the isolated dependency pair remains at fx:80");
}

#[given("the user opens Stretch, enables Precise Input and selects Cartesian Absolute reference")]
fn open_precise_cartesian_absolute(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.PreciseInput");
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
fn stretch_closes_diag_baseline(_world: &mut BddWorld) {
    expect::not_implemented("Stretch closes with the diagonal at its baseline");
}

#[then("no base or endpoint was accepted in this sequence")]
fn no_base_or_endpoint_accepted(_world: &mut BddWorld) {
    expect::not_implemented("no base or endpoint was accepted in this sequence");
}
