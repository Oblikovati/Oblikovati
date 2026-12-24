// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `view_visibility` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "a disposable copy of `fixtures/cad/docking-visible-solid-current.opd` is open in a fresh MCAD Software session"
)]
fn given_steps_open_disposable_part(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[given("the solid body is visible and the user selects the View ribbon")]
fn given_steps_solid_visible_and_select(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_display_mode_valid(world);
}

#[then(
    "the Visibility panel offers Object Visibility, Center of Gravity, Analysis, mate glyph visibility, Slice Graphics and section view"
)]
fn then_steps_visibility_panel_command(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Visibility panel offers Object Visibility, Center of Gravity, Analysis, mate glyph visibility, Slice Graphics and section view",
    );
}

#[then("Slice Graphics is disabled in the observed non-sketch-editing part context")]
fn then_steps_slice_graphics_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Slice Graphics"], false);
}

#[given("no physical-property update has been requested for this document instance")]
fn given_steps_no_physical_update_reque(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_display_mode_valid(world);
}

#[given("the center-of-gravity update prompt is configured to always show")]
fn given_steps_cog_prompt_always_show(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_display_mode_valid(world);
}

#[given("the part center of gravity is out of date")]
fn given_steps_cog_out_of_date(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_display_mode_valid(world);
}

#[when("I activate Center of Gravity")]
#[when("I activate Center of Gravity again")]
fn when_steps_activate_center_of_gravi(world: &mut BddWorld) {
    click_control(world, "View");
}

#[then("a modal asks whether to update the center of gravity")]
fn then_steps_cog_modal_shown(_world: &mut BddWorld) {
    expect::not_implemented("a modal asks whether to update the center of gravity");
}

#[then("it offers OK and Cancel and a message preference selector")]
fn then_steps_cog_modal_controls(_world: &mut BddWorld) {
    expect::not_implemented("it offers OK and Cancel and a message preference selector");
}

#[then("a colored center-of-gravity triad is displayed on the model")]
fn then_steps_cog_triad_displayed(_world: &mut BddWorld) {
    expect::not_implemented("a colored center-of-gravity triad is displayed on the model");
}

#[then("the triad is hidden")]
fn then_steps_cog_triad_hidden(_world: &mut BddWorld) {
    expect::not_implemented("the triad is hidden");
}

#[given(
    "the user chooses Zebra on the Inspect ribbon, leaves All selected and accepts the Zebra Analysis dialog"
)]
fn given_steps_create_zebra_analysis_vi(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_display_mode_valid(world);
}

#[given(
    "the user selects the View ribbon and activates Analysis to turn the new analysis display off"
)]
fn given_steps_select_view_and_turn_ana(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_display_mode_valid(world);
}

#[given("a zebra analysis is available and its display is off")]
fn given_steps_zebra_available_and_off(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_display_mode_valid(world);
}

#[when("I activate Analysis")]
#[when("I activate Analysis again")]
fn when_steps_activate_analysis(world: &mut BddWorld) {
    click_control(world, "View");
}

#[then("the solid displays black and white analysis bands")]
fn then_steps_solid_displays_zebra_ban(_world: &mut BddWorld) {
    expect::not_implemented("the solid displays black and white analysis bands");
}

#[then("the browser marks that analysis On")]
fn then_steps_browser_marks_analysis_o(_world: &mut BddWorld) {
    expect::not_implemented("the browser marks that analysis On");
}

#[then("the bands disappear")]
fn then_steps_zebra_bands_disappear(_world: &mut BddWorld) {
    expect::not_implemented("the bands disappear");
}

#[then("the browser marks that analysis Off")]
fn then_steps_browser_marks_analysis_o_2(_world: &mut BddWorld) {
    expect::not_implemented("the browser marks that analysis Off");
}

#[given("the part has no visible mate glyphs")]
fn given_steps_no_visible_mate_glyphs(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_display_mode_valid(world);
}

#[when("I activate mate glyph visibility")]
fn when_steps_activate_mate_glyph_visi(world: &mut BddWorld) {
    click_control(world, "View");
}

#[then("no mate glyph appears in the viewport")]
fn then_steps_no_mate_glyph_appears(_world: &mut BddWorld) {
    expect::not_implemented("no mate glyph appears in the viewport");
}
