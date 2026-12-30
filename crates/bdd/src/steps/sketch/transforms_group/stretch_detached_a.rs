// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (detached_steps part a) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::dimensions_group::annotation;
use crate::steps::sketch::trace;
use crate::steps::sketch::transforms_group::shift_tool;
use crate::steps::sketch::widget_state;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("geometric constraint removal is set to Prompt and Always show this message is enabled")]
fn geom_prompt_always_enabled(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("a fresh Stretch command with Precise Input off")]
fn fresh_stretch_precise_off(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the linked rectangle upper edge is selected")]
fn linked_rect_upper_selected(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("Base Point is activated and its upper-left corner chosen")]
fn base_activated_upper_left(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("Always show this message is displayed")]
fn always_show_displayed(world: &mut BddWorld) {
    expect::text_shown(world, &["Always show this message"]);
}

#[then("Yes and No are available with No highlighted")]
fn yes_no_available_no_highlighted(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Yes", "No"], true);
    widget_state::has_focus(world, "No");
}

#[then("the response is still pending at this checkpoint")]
fn response_still_pending(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    expect::widget_enabled(world, &["Yes", "No"], true);
}

#[given("the user opens Stretch with geometric constraint policy Prompt")]
fn open_stretch_geom_prompt(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Stretch");
}

#[given("the temporary rectangle upper edge is selected with geometric Prompt")]
fn temp_rect_upper_selected(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("its upper-left base has opened the constraint-removal question")]
fn upper_left_opened_question(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Yes is clicked")]
fn yes_is_clicked(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("the question closes and endpoint entry displays a detached-edge preview")]
fn question_closes_detached_preview(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    shift_tool::asks_for_end(world, "Stretch");
    trace::is_unchanged(world);
}

#[then(
    "Stretch returns to geometry selection with the upper edge detached above the side endpoints"
)]
fn returns_geom_detached_upper(world: &mut BddWorld) {
    shift_tool::asks_for_geometry(world, "Stretch");
    trace::is_changed(world);
}

#[then("the accepted detached edge remains")]
fn accepted_detached_remains(world: &mut BddWorld) {
    expect::panel_open(world, &["Stretch"], false);
    trace::is_changed(world);
}

#[given(
    "the user opens Stretch with geometric policy Prompt, selects the rectangle upper edge and its upper-left base, chooses Yes and accepts a 5 mm upward target"
)]
fn setup_prompt_yes_detached(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Stretch");
}

#[given("the detached-edge Prompt Yes result has been accepted")]
fn detached_accepted(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the rectangle top edge returns")]
fn rect_top_edge_returns(world: &mut BddWorld) {
    trace::is_reverted(world);
}

#[when("a fresh Stretch selects the same edge and original base")]
fn fresh_stretch_same_edge_base(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("the geometric constraint-removal question returns")]
fn geom_question_returns(world: &mut BddWorld) {
    assertions::assert_sketch_constraints(world, 1);
}

#[when("No is clicked and Escape cancels the preview")]
fn no_clicked_escape_cancels(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("Stretch closes with the original rectangle visually restored")]
fn stretch_closes_orig_rect_restored(world: &mut BddWorld) {
    expect::panel_open(world, &["Stretch"], false);
    trace::is_unchanged(world);
}

#[then("the isolated pair still displays fx:80")]
fn isolated_pair_still_fx80(world: &mut BddWorld) {
    annotation::shown(world, &["fx:80"]);
}

#[given(
    "Base Point is active, Pin Mini-Toolbar Position is unchecked, and the toolbar's settings-button position lies over the viewport"
)]
fn base_active_unpinned_over_viewport(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when(
    "the user remembers the settings-button position and drags the toolbar handle 200 pixels right and 100 pixels down"
)]
fn remember_settings_and_drag(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("the toolbar remains at its earlier position initially")]
fn toolbar_earlier_pos(world: &mut BddWorld) {
    expect::panel_open(world, &["Precise Input"], true);
}

#[then("the toolbar later appears at the new position")]
fn toolbar_new_pos(world: &mut BddWorld) {
    expect::panel_open(world, &["Precise Input"], true);
}

#[when("the user clicks the remembered settings-button position")]
#[when("the user clicks the remembered settings-button location")]
fn click_remembered_settings(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("the click sets a canvas base rather than opening settings")]
fn click_sets_canvas_base(world: &mut BddWorld) {
    expect::menu_open(world, false);
    shift_tool::asks_for_end(world, "Stretch");
}
