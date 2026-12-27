// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (detached_steps part a) (#4306).

use super::ops;
use crate::steps::expect;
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
fn always_show_displayed(_world: &mut BddWorld) {
    expect::not_implemented("Always show this message is displayed");
}

#[then("Yes and No are available with No highlighted")]
fn yes_no_available_no_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("Yes and No are available with No highlighted");
}

#[then("the response is still pending at this checkpoint")]
fn response_still_pending(_world: &mut BddWorld) {
    expect::not_implemented("the response is still pending at this checkpoint");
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
fn question_closes_detached_preview(_world: &mut BddWorld) {
    expect::not_implemented(
        "the question closes and endpoint entry displays a detached-edge preview",
    );
}

#[then(
    "Stretch returns to geometry selection with the upper edge detached above the side endpoints"
)]
fn returns_geom_detached_upper(_world: &mut BddWorld) {
    expect::not_implemented(
        "Stretch returns to geometry selection with the upper edge detached above the side endpoints",
    );
}

#[then("the accepted detached edge remains")]
fn accepted_detached_remains(_world: &mut BddWorld) {
    expect::not_implemented("the accepted detached edge remains");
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
fn rect_top_edge_returns(_world: &mut BddWorld) {
    expect::not_implemented("the rectangle top edge returns");
}

#[when("a fresh Stretch selects the same edge and original base")]
fn fresh_stretch_same_edge_base(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("the geometric constraint-removal question returns")]
fn geom_question_returns(_world: &mut BddWorld) {
    expect::not_implemented("the geometric constraint-removal question returns");
}

#[when("No is clicked and Escape cancels the preview")]
fn no_clicked_escape_cancels(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("Stretch closes with the original rectangle visually restored")]
fn stretch_closes_orig_rect_restored(_world: &mut BddWorld) {
    expect::not_implemented("Stretch closes with the original rectangle visually restored");
}

#[then("the isolated pair still displays fx:80")]
fn isolated_pair_still_fx80(_world: &mut BddWorld) {
    expect::not_implemented("the isolated pair still displays fx:80");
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
fn toolbar_earlier_pos(_world: &mut BddWorld) {
    expect::not_implemented("the toolbar remains at its earlier position initially");
}

#[then("the toolbar later appears at the new position")]
fn toolbar_new_pos(_world: &mut BddWorld) {
    expect::not_implemented("the toolbar later appears at the new position");
}

#[when("the user clicks the remembered settings-button position")]
#[when("the user clicks the remembered settings-button location")]
fn click_remembered_settings(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("the click sets a canvas base rather than opening settings")]
fn click_sets_canvas_base(_world: &mut BddWorld) {
    expect::not_implemented("the click sets a canvas base rather than opening settings");
}
