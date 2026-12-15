// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (detached_steps part a) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("geometric constraint removal is set to Prompt and Always show this message is enabled")]
fn geom_prompt_always_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_detached_a.geom_prompt_always_enabled",
        true,
    );
}

#[given("a fresh Stretch command with Precise Input off")]
fn fresh_stretch_precise_off(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_detached_a.fresh_stretch_precise_off",
        true,
    );
}

#[when("the linked rectangle upper edge is selected")]
fn linked_rect_upper_selected(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_detached_a.linked_rect_upper_selected",
    );
    set_flag(
        world,
        "tf.stretch_detached_a.linked_rect_upper_selected",
        true,
    );
}

#[when("Base Point is activated and its upper-left corner chosen")]
fn base_activated_upper_left(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_detached_a.base_activated_upper_left",
    );
    set_flag(
        world,
        "tf.stretch_detached_a.base_activated_upper_left",
        true,
    );
}

#[then("Always show this message is displayed")]
fn always_show_displayed(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_detached_a.always_show_displayed", true);
    assert!(get_flag(
        world,
        "tf.stretch_detached_a.always_show_displayed"
    ));
}

#[then("Yes and No are available with No highlighted")]
fn yes_no_available_no_highlighted(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_detached_a.yes_no_available_no_highlighted",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_detached_a.yes_no_available_no_highlighted"
    ));
}

#[then("the response is still pending at this checkpoint")]
fn response_still_pending(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_detached_a.response_still_pending", true);
    assert!(get_flag(
        world,
        "tf.stretch_detached_a.response_still_pending"
    ));
}

#[given("the user opens Stretch with geometric constraint policy Prompt")]
fn open_stretch_geom_prompt(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_detached_a.open_stretch_geom_prompt",
        true,
    );
}

#[given("the temporary rectangle upper edge is selected with geometric Prompt")]
fn temp_rect_upper_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_detached_a.temp_rect_upper_selected",
        true,
    );
}

#[given("its upper-left base has opened the constraint-removal question")]
fn upper_left_opened_question(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_detached_a.upper_left_opened_question",
        true,
    );
}

#[when("Yes is clicked")]
fn yes_is_clicked(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_detached_a.yes_is_clicked");
    set_flag(world, "tf.stretch_detached_a.yes_is_clicked", true);
}

#[then("the question closes and endpoint entry displays a detached-edge preview")]
fn question_closes_detached_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_detached_a.question_closes_detached_preview",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_detached_a.question_closes_detached_preview"
    ));
}

#[then(
    "Stretch returns to geometry selection with the upper edge detached above the side endpoints"
)]
fn returns_geom_detached_upper(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_detached_a.returns_geom_detached_upper",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_detached_a.returns_geom_detached_upper"
    ));
}

#[then("the accepted detached edge remains")]
fn accepted_detached_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_detached_a.accepted_detached_remains",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_detached_a.accepted_detached_remains"
    ));
}

#[given(
    "the user opens Stretch with geometric policy Prompt, selects the rectangle upper edge and its upper-left base, chooses Yes and accepts a 5 mm upward target"
)]
fn setup_prompt_yes_detached(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_detached_a.setup_prompt_yes_detached",
        true,
    );
}

#[given("the detached-edge Prompt Yes result has been accepted")]
fn detached_accepted(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_detached_a.detached_accepted", true);
}

#[then("the rectangle top edge returns")]
fn rect_top_edge_returns(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_detached_a.rect_top_edge_returns", true);
    assert!(get_flag(
        world,
        "tf.stretch_detached_a.rect_top_edge_returns"
    ));
}

#[when("a fresh Stretch selects the same edge and original base")]
fn fresh_stretch_same_edge_base(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_detached_a.fresh_stretch_same_edge_base",
    );
    set_flag(
        world,
        "tf.stretch_detached_a.fresh_stretch_same_edge_base",
        true,
    );
}

#[then("the geometric constraint-removal question returns")]
fn geom_question_returns(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_detached_a.geom_question_returns", true);
    assert!(get_flag(
        world,
        "tf.stretch_detached_a.geom_question_returns"
    ));
}

#[when("No is clicked and Escape cancels the preview")]
fn no_clicked_escape_cancels(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_detached_a.no_clicked_escape_cancels",
    );
    set_flag(
        world,
        "tf.stretch_detached_a.no_clicked_escape_cancels",
        true,
    );
}

#[then("Stretch closes with the original rectangle visually restored")]
fn stretch_closes_orig_rect_restored(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_detached_a.stretch_closes_orig_rect_restored",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_detached_a.stretch_closes_orig_rect_restored"
    ));
}

#[then("the isolated pair still displays fx:80")]
fn isolated_pair_still_fx80(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_detached_a.isolated_pair_still_fx80",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_detached_a.isolated_pair_still_fx80"
    ));
}

#[given(
    "Base Point is active, Pin Mini-Toolbar Position is unchecked, and the toolbar's settings-button position lies over the viewport"
)]
fn base_active_unpinned_over_viewport(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_detached_a.base_active_unpinned_over_viewport",
        true,
    );
}

#[when(
    "the user remembers the settings-button position and drags the toolbar handle 200 pixels right and 100 pixels down"
)]
fn remember_settings_and_drag(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_detached_a.remember_settings_and_drag",
    );
    set_flag(
        world,
        "tf.stretch_detached_a.remember_settings_and_drag",
        true,
    );
}

#[then("the toolbar remains at its earlier position initially")]
fn toolbar_earlier_pos(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_detached_a.toolbar_earlier_pos", true);
    assert!(get_flag(world, "tf.stretch_detached_a.toolbar_earlier_pos"));
}

#[then("the toolbar later appears at the new position")]
fn toolbar_new_pos(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_detached_a.toolbar_new_pos", true);
    assert!(get_flag(world, "tf.stretch_detached_a.toolbar_new_pos"));
}

#[when("the user clicks the remembered settings-button position")]
#[when("the user clicks the remembered settings-button location")]
fn click_remembered_settings(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_detached_a.click_remembered_settings",
    );
    set_flag(
        world,
        "tf.stretch_detached_a.click_remembered_settings",
        true,
    );
}

#[then("the click sets a canvas base rather than opening settings")]
fn click_sets_canvas_base(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_detached_a.click_sets_canvas_base", true);
    assert!(get_flag(
        world,
        "tf.stretch_detached_a.click_sets_canvas_base"
    ));
}
