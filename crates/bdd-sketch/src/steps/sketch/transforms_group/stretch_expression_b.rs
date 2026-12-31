// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (expression_steps part b) (#4306).

use super::{
    ops, rotate_picks, rotate_state, rotate_tool, shift_precise, shift_tool,
    stretch_tool::{self, STRETCH},
};
use crate::steps::{
    expect,
    sketch::dimensions_group::{annotation, round_tool},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("both lines move upward while spacing remains fx:80")]
fn both_move_up_fx80(world: &mut BddWorld) {
    stretch_tool::pair_moved(world);
    stretch_tool::went_up(world);
    annotation::shown(world, &["fx:80"]);
}

#[then("no dimensional question appears")]
fn no_dim_q_appears(world: &mut BddWorld) {
    stretch_tool::asks_to_relax(world, false);
    expect::no_dialog_except(world, &[STRETCH]);
}

#[when("Done and Ctrl+Z are invoked")]
fn done_and_ctrl_z(world: &mut BddWorld) {
    stretch_tool::finish(world);
    ops::undo(world);
}

#[then("the baseline dependency fixture rows return")]
fn baseline_dep_rows_return(world: &mut BddWorld) {
    rotate_state::is_at(world, 1);
}

#[when(
    "the user opens Stretch and sets the dimensional constraint policy to Always before selecting the upper line"
)]
fn open_stretch_always_select_upper(world: &mut BddWorld) {
    stretch_tool::open(world, false, true);
    rotate_tool::set_policy(world, rotate_tool::DIMENSIONS, "Always");
    rotate_picks::only_upper_line(world);
}

#[when("the upper line left endpoint is chosen as base and the marked upward target is chosen")]
fn upper_left_base_and_marked_target(world: &mut BddWorld) {
    stretch_tool::pick_start_of_upper_line(world);
    stretch_tool::pick_marked_target(world);
}

#[then("only the upper line moves and spacing displays 111.032 without fx")]
fn only_upper_moves_111_no_fx(world: &mut BddWorld) {
    shift_tool::is_moved(world);
    stretch_tool::went_up(world);
    annotation::shown(world, &["111.032"]);
    annotation::absent(world, "fx:80");
}

#[when("Prompt is restored and Done closes Stretch")]
fn restore_prompt_done(world: &mut BddWorld) {
    rotate_tool::set_policy(world, rotate_tool::DIMENSIONS, "Prompt");
    stretch_tool::finish(world);
}

#[then("the editor displays numeric 111.032 mm")]
fn editor_displays_111(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d150", "111.032 mm");
}

#[when("Escape then Ctrl+Z are invoked and d150 reopened")]
fn escape_ctrl_z_reopen_d150(world: &mut BddWorld) {
    round_tool::leave(world);
    ops::undo(world);
    round_tool::reopen(world, "fx:80");
}

#[then("the baseline rows and fx:80 return and the editor retains d129")]
fn baseline_rows_fx80_d129(world: &mut BddWorld) {
    rotate_state::is_at(world, 1);
    annotation::shown(world, &["fx:80"]);
    round_tool::editor_holds(world, "d150", "d129");
}

#[when("X and Y coordinate mode and Absolute reference are selected")]
fn select_xy_absolute(world: &mut BddWorld) {
    shift_precise::choose_mode(world, shift_precise::XY);
    shift_precise::set_reference(world, "Absolute");
}

#[then("the triad appears at the displayed sketch origin")]
fn triad_at_displayed_origin(world: &mut BddWorld) {
    shift_precise::triad_is_at(world, rotate_picks::ORIGIN);
}

#[when("Tab selects Y and 0 is entered")]
fn tab_y_0(world: &mut BddWorld) {
    stretch_tool::tab_to(world, "Y", "0");
    let base = rotate_state::picks(world).center;
    shift_tool::typed(world, base.map(|at| -at));
}

#[then("a diagonal preview begins at the origin")]
fn diag_preview_at_origin(world: &mut BddWorld) {
    stretch_tool::look_beside_panels(world);
    stretch_tool::preview_is_drawn(world);
}

#[then("Stretch returns to geometry selection with the relocated diagonal")]
fn returns_geom_relocated_diag(world: &mut BddWorld) {
    shift_tool::asks_for_geometry(world, STRETCH);
    shift_tool::is_moved(world);
}

#[then("the accepted placement remains")]
fn accepted_placement_remains(world: &mut BddWorld) {
    stretch_tool::is_closed(world);
    rotate_state::is_at(world, 0);
}

#[then("the isolated dependency pair remains at fx:80")]
fn isolated_pair_remains_fx80(world: &mut BddWorld) {
    annotation::shown(world, &["fx:80"]);
}

#[given("the user opens Stretch, enables Precise Input and selects Cartesian Absolute reference")]
fn open_precise_cartesian_absolute(world: &mut BddWorld) {
    // The window has the reference only after the selection of the geometry (stretch-06).
    stretch_tool::open_with_diagonal(world);
    shift_precise::choose_mode(world, shift_precise::XY);
    shift_precise::set_reference(world, "Absolute");
}

#[given("Stretch retains Cartesian Absolute reference and Precise Input on")]
fn retains_abs_precise_on(world: &mut BddWorld) {
    expect::text_shown(world, &["Absolute reference", shift_precise::XY]);
    expect::widget_checked(world, &[rotate_tool::PRECISE], true);
}

#[when("the diagonal is selected and Base Point activated")]
fn diag_selected_base_activated(world: &mut BddWorld) {
    expect::selected(world, 1);
    shift_tool::request_base(world, STRETCH);
}

#[when("the reference menu selects Relative")]
fn ref_menu_relative(world: &mut BddWorld) {
    shift_precise::set_reference(world, "Relative");
}

#[when("Precise Input is disabled and Escape pressed")]
fn precise_disabled_escape(world: &mut BddWorld) {
    shift_precise::switch_off(world);
    ops::tap_key(world, "Escape");
}

#[then("Stretch closes with the diagonal at its baseline")]
fn stretch_closes_diag_baseline(world: &mut BddWorld) {
    shift_tool::ended_unchanged(world, STRETCH);
}

#[then("no base or endpoint was accepted in this sequence")]
fn no_base_or_endpoint_accepted(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
}
