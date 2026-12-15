// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `view_visibility` (#4307).

use crate::steps::shell::helpers::{step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "a disposable copy of `fixtures/cad/docking-visible-solid-current.opd` is open in a fresh MCAD Software session"
)]
fn given_steps_open_disposable_part(world: &mut BddWorld) {
    step_op(world, "view_visibility", "steps.open_disposable_part");
}

#[given("the solid body is visible and the user selects the View ribbon")]
fn given_steps_solid_visible_and_select(world: &mut BddWorld) {
    step_op(
        world,
        "view_visibility",
        "steps.solid_visible_and_select_view",
    );
}

#[then(
    "the Visibility panel offers Object Visibility, Center of Gravity, Analysis, mate glyph visibility, Slice Graphics and section view"
)]
fn then_steps_visibility_panel_command(world: &mut BddWorld) {
    step_check(
        world,
        "view_visibility",
        "steps.visibility_panel_commands_grouped",
    );
}

#[then("Slice Graphics is disabled in the observed non-sketch-editing part context")]
fn then_steps_slice_graphics_disabled(world: &mut BddWorld) {
    step_check(world, "view_visibility", "steps.slice_graphics_disabled");
}

#[given("no physical-property update has been requested for this document instance")]
fn given_steps_no_physical_update_reque(world: &mut BddWorld) {
    step_op(
        world,
        "view_visibility",
        "steps.no_physical_update_requested",
    );
}

#[given("the center-of-gravity update prompt is configured to always show")]
fn given_steps_cog_prompt_always_show(world: &mut BddWorld) {
    step_op(world, "view_visibility", "steps.cog_prompt_always_show");
}

#[given("the part center of gravity is out of date")]
fn given_steps_cog_out_of_date(world: &mut BddWorld) {
    step_op(world, "view_visibility", "steps.cog_out_of_date");
}

#[when("I activate Center of Gravity")]
#[when("I activate Center of Gravity again")]
fn when_steps_activate_center_of_gravi(world: &mut BddWorld) {
    step_op(world, "view_visibility", "steps.activate_center_of_gravity");
}

#[then("a modal asks whether to update the center of gravity")]
fn then_steps_cog_modal_shown(world: &mut BddWorld) {
    step_check(world, "view_visibility", "steps.cog_modal_shown");
}

#[then("it offers OK and Cancel and a message preference selector")]
fn then_steps_cog_modal_controls(world: &mut BddWorld) {
    step_check(world, "view_visibility", "steps.cog_modal_controls");
}

#[then("a colored center-of-gravity triad is displayed on the model")]
fn then_steps_cog_triad_displayed(world: &mut BddWorld) {
    step_check(world, "view_visibility", "steps.cog_triad_displayed");
}

#[then("the triad is hidden")]
fn then_steps_cog_triad_hidden(world: &mut BddWorld) {
    step_check(world, "view_visibility", "steps.cog_triad_hidden");
}

#[given(
    "the user chooses Zebra on the Inspect ribbon, leaves All selected and accepts the Zebra Analysis dialog"
)]
fn given_steps_create_zebra_analysis_vi(world: &mut BddWorld) {
    step_op(
        world,
        "view_visibility",
        "steps.create_zebra_analysis_via_inspect",
    );
}

#[given(
    "the user selects the View ribbon and activates Analysis to turn the new analysis display off"
)]
fn given_steps_select_view_and_turn_ana(world: &mut BddWorld) {
    step_op(
        world,
        "view_visibility",
        "steps.select_view_and_turn_analysis_off",
    );
}

#[given("a zebra analysis is available and its display is off")]
fn given_steps_zebra_available_and_off(world: &mut BddWorld) {
    step_op(world, "view_visibility", "steps.zebra_available_and_off");
}

#[when("I activate Analysis")]
#[when("I activate Analysis again")]
fn when_steps_activate_analysis(world: &mut BddWorld) {
    step_op(world, "view_visibility", "steps.activate_analysis");
}

#[then("the solid displays black and white analysis bands")]
fn then_steps_solid_displays_zebra_ban(world: &mut BddWorld) {
    step_check(world, "view_visibility", "steps.solid_displays_zebra_bands");
}

#[then("the browser marks that analysis On")]
fn then_steps_browser_marks_analysis_o(world: &mut BddWorld) {
    step_check(world, "view_visibility", "steps.browser_marks_analysis_on");
}

#[then("the bands disappear")]
fn then_steps_zebra_bands_disappear(world: &mut BddWorld) {
    step_check(world, "view_visibility", "steps.zebra_bands_disappear");
}

#[then("the browser marks that analysis Off")]
fn then_steps_browser_marks_analysis_o_2(world: &mut BddWorld) {
    step_check(
        world,
        "view_visibility",
        "steps.browser_marks_analysis_off_2",
    );
}

#[given("the part has no visible mate glyphs")]
fn given_steps_no_visible_mate_glyphs(world: &mut BddWorld) {
    step_op(world, "view_visibility", "steps.no_visible_mate_glyphs");
}

#[when("I activate mate glyph visibility")]
fn when_steps_activate_mate_glyph_visi(world: &mut BddWorld) {
    step_op(
        world,
        "view_visibility",
        "steps.activate_mate_glyph_visibility",
    );
}

#[then("no mate glyph appears in the viewport")]
fn then_steps_no_mate_glyph_appears(world: &mut BddWorld) {
    step_check(world, "view_visibility", "steps.no_mate_glyph_appears");
}
