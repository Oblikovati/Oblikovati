// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (detached_steps part a) (#4306).

use super::{
    ops, rotate_state, rotate_tool, shift_precise, shift_tool,
    stretch_tool::{self, STRETCH},
    stretch_window,
};
use crate::steps::{
    expect,
    sketch::{dimensions_group::annotation, widget_state},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("geometric constraint removal is set to Prompt and Always show this message is enabled")]
fn geom_prompt_always_enabled(world: &mut BddWorld) {
    stretch_tool::open(world, false, true);
    rotate_tool::set_policy(world, rotate_tool::RELATIONS, "Prompt");
    ops::tap_key(world, "Escape");
    stretch_tool::is_closed(world);
}

#[given("a fresh Stretch command with Precise Input off")]
fn fresh_stretch_precise_off(world: &mut BddWorld) {
    stretch_tool::open(world, false, true);
}

#[when("the linked rectangle upper edge is selected")]
fn linked_rect_upper_selected(world: &mut BddWorld) {
    stretch_tool::pick_only_upper_edge(world);
}

#[when("Base Point is activated and its upper-left corner chosen")]
fn base_activated_upper_left(world: &mut BddWorld) {
    stretch_tool::pick_corner_of_upper_edge(world);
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
    stretch_tool::open(world, false, true);
    rotate_tool::set_policy(world, rotate_tool::RELATIONS, "Prompt");
}

#[given("the temporary rectangle upper edge is selected with geometric Prompt")]
fn temp_rect_upper_selected(world: &mut BddWorld) {
    stretch_tool::pick_only_upper_edge(world);
}

#[given("its upper-left base has opened the constraint-removal question")]
fn upper_left_opened_question(world: &mut BddWorld) {
    stretch_tool::pick_corner_of_upper_edge(world);
    rotate_tool::asks_to_remove_relations(world, true);
}

#[when("Yes is clicked")]
fn yes_is_clicked(world: &mut BddWorld) {
    rotate_tool::answer(world, "Yes");
}

#[then("the question closes and endpoint entry displays a detached-edge preview")]
fn question_closes_detached_preview(world: &mut BddWorld) {
    stretch_tool::is_at_end_point(world);
    stretch_tool::preview_follows_pointer(world);
}

#[then(
    "Stretch returns to geometry selection with the upper edge detached above the side endpoints"
)]
fn returns_geom_detached_upper(world: &mut BddWorld) {
    shift_tool::asks_for_geometry(world, STRETCH);
    shift_tool::is_moved(world);
    stretch_tool::went_up(world);
}

#[then("the accepted detached edge remains")]
fn accepted_detached_remains(world: &mut BddWorld) {
    stretch_tool::is_closed(world);
    rotate_state::is_at(world, 0);
}

#[given(
    "the user opens Stretch with geometric policy Prompt, selects the rectangle upper edge and its upper-left base, chooses Yes and accepts a 5 mm upward target"
)]
fn setup_prompt_yes_detached(world: &mut BddWorld) {
    stretch_tool::open(world, false, true);
    rotate_tool::set_policy(world, rotate_tool::RELATIONS, "Prompt");
    stretch_tool::pick_upper_edge(world);
    rotate_tool::answer(world, "Yes");
    shift_tool::pick_end(world, stretch_tool::UPWARD);
    shift_tool::is_moved(world);
}

#[given("the detached-edge Prompt Yes result has been accepted")]
fn detached_accepted(world: &mut BddWorld) {
    shift_tool::asks_for_geometry(world, STRETCH);
    stretch_tool::finish(world);
}

#[then("the rectangle top edge returns")]
fn rect_top_edge_returns(world: &mut BddWorld) {
    rotate_state::is_at(world, 1);
    rotate_state::note(world);
}

#[when("a fresh Stretch selects the same edge and original base")]
fn fresh_stretch_same_edge_base(world: &mut BddWorld) {
    stretch_tool::open(world, false, true);
    stretch_tool::pick_upper_edge(world);
}

#[then("the geometric constraint-removal question returns")]
fn geom_question_returns(world: &mut BddWorld) {
    rotate_tool::asks_to_remove_relations(world, true);
}

#[when("No is clicked and Escape cancels the preview")]
fn no_clicked_escape_cancels(world: &mut BddWorld) {
    rotate_tool::answer(world, "No");
    ops::tap_key(world, "Escape");
}

#[then("Stretch closes with the original rectangle visually restored")]
fn stretch_closes_orig_rect_restored(world: &mut BddWorld) {
    shift_tool::ended_unchanged(world, STRETCH);
}

#[then("the isolated pair still displays fx:80")]
fn isolated_pair_still_fx80(world: &mut BddWorld) {
    annotation::shown(world, &["fx:80"]);
}

#[given(
    "Base Point is active, Pin Mini-Toolbar Position is unchecked, and the toolbar's settings-button position lies over the viewport"
)]
fn base_active_unpinned_over_viewport(world: &mut BddWorld) {
    shift_tool::asks_for_base(world, STRETCH);
    // A scenario before this one in the same window can leave the setting on.
    shift_precise::set_row(world, shift_precise::PIN, false);
}

#[when(
    "the user remembers the settings-button position and drags the toolbar handle 200 pixels right and 100 pixels down"
)]
fn remember_settings_and_drag(world: &mut BddWorld) {
    stretch_window::remember_settings_button(world);
    stretch_window::drag_window(world);
}

#[then("the toolbar remains at its earlier position initially")]
fn toolbar_earlier_pos(world: &mut BddWorld) {
    expect::panel_open(world, &["Precise Input"], true);
}

#[then("the toolbar later appears at the new position")]
fn toolbar_new_pos(world: &mut BddWorld) {
    stretch_window::window_is_at_drag(world);
}

#[when("the user clicks the remembered settings-button position")]
#[when("the user clicks the remembered settings-button location")]
fn click_remembered_settings(world: &mut BddWorld) {
    stretch_window::click_remembered_place(world);
}

#[then("the click sets a canvas base rather than opening settings")]
fn click_sets_canvas_base(world: &mut BddWorld) {
    expect::menu_open(world, false);
    shift_tool::asks_for_end(world, "Stretch");
}
