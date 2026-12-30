// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (triad_steps part b) (#4306).

use super::{
    rotate_picks, rotate_state, rotate_tool, shift_tool,
    stretch_tool::{self, STRETCH},
};
use crate::steps::{
    expect,
    sketch::{dimensions_group::annotation, format_text_group::curve_format},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the marking menu and Select All entry are visible")]
fn marking_menu_select_all_visible(world: &mut BddWorld) {
    expect::menu_open(world, true);
    curve_format::row_is_offered(world, "Select All");
}

#[when("Select All is clicked")]
fn select_all_clicked(world: &mut BddWorld) {
    curve_format::choose_row(world, "Select All");
}

#[then("visible sketch curves are highlighted blue")]
fn visible_curves_highlighted(world: &mut BddWorld) {
    expect::selected(world, 4);
}

#[then("the status requests Click to continue")]
fn status_click_to_continue(world: &mut BddWorld) {
    expect::status(world, &["Click to continue"]);
}

#[then("Stretch closes and selection highlights clear")]
fn stretch_closes_highlights_clear(world: &mut BddWorld) {
    stretch_tool::is_closed(world);
    expect::selected(world, 0);
}

#[then("the baseline geometry remains visibly in place")]
fn baseline_geom_in_place(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
}

#[when("the whole curve is enclosed by a right-to-left drag")]
fn whole_curve_rtl_drag(world: &mut BddWorld) {
    rotate_state::note_first(world);
    let [lower, upper] = rotate_picks::diagonal_ends(world);
    stretch_tool::drag_box_over(world, upper, lower);
}

#[then("no blue selected highlight is visible")]
fn no_blue_highlight(world: &mut BddWorld) {
    expect::selected(world, 0);
}

#[when("Stretch is opened")]
fn stretch_is_opened(world: &mut BddWorld) {
    shift_tool::open(world, STRETCH);
}

#[then("geometry selection is active")]
fn geom_selection_active(world: &mut BddWorld) {
    shift_tool::asks_for_geometry(world, "Stretch");
}

#[given("the isolated fx80 dependency pair")]
fn isolated_fx80_dep_pair(world: &mut BddWorld) {
    annotation::shown(world, &["fx:80"]);
}

#[when("both constraint policies are set to Never before geometry selection")]
fn both_never_before_selection(world: &mut BddWorld) {
    stretch_tool::open(world, false, true);
    rotate_tool::set_policies(world, "Never");
}

#[when("the upper line and its left endpoint base are selected")]
fn upper_line_and_left_base_selected(world: &mut BddWorld) {
    stretch_tool::pick_upper_line(world);
}

#[then("endpoint input is active without a constraint question")]
fn endpoint_input_active_no_q(world: &mut BddWorld) {
    stretch_tool::is_at_end_point(world);
}

#[when("the upward target is clicked")]
fn upward_target_clicked(world: &mut BddWorld) {
    shift_tool::pick_end(world, stretch_tool::UPWARD);
}

#[then("no visible displacement is accepted")]
fn no_visible_disp_accepted(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
}

#[then("endpoint input remains active")]
fn endpoint_input_remains_active(world: &mut BddWorld) {
    stretch_tool::is_at_end_point(world);
}

#[when("both policies are restored to Prompt")]
fn both_policies_restored_prompt(world: &mut BddWorld) {
    rotate_tool::set_policies(world, "Prompt");
}

#[then("Stretch closes with both line rows and fx80 visibly unchanged")]
fn stretch_closes_fx80_unchanged(world: &mut BddWorld) {
    shift_tool::ended_unchanged(world, STRETCH);
    annotation::shown(world, &["fx:80"]);
}
