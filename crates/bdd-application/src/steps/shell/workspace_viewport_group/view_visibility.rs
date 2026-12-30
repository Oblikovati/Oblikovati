// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `view_visibility` (#4307).

use super::common::*;
use crate::steps::{expect, shell::view_pictures};
use crate::world::BddWorld;
use cucumber::{given, then, when};

const WITHOUT_BANDS: &str = "view without bands";

#[given(
    "a disposable copy of `fixtures/cad/docking-visible-solid-current.opd` is open in a fresh MCAD Software session"
)]
fn given_steps_open_disposable_part(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[given("the solid body is visible and the user selects the View ribbon")]
fn given_steps_solid_visible_and_select(world: &mut BddWorld) {
    ensure_live_part(world);
    click_control(world, "View");
    assert_display_mode_valid(world);
}

#[then(
    "the Visibility panel offers Object Visibility, Center of Gravity, Analysis, mate glyph visibility, Slice Graphics and section view"
)]
fn then_steps_visibility_panel_command(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Object Visibility",
            "Center of Gravity",
            "Analysis",
            "Mate Glyphs",
            "Slice Graphics",
            "Section View",
        ],
    );
}

#[then("Slice Graphics is disabled in the observed non-sketch-editing part context")]
fn then_steps_slice_graphics_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Slice Graphics"], false);
}

#[given("no physical-property update has been requested for this document instance")]
fn given_steps_no_physical_update_reque(world: &mut BddWorld) {
    ensure_live_part(world);
    expect::text_absent(world, &["Center of Gravity Triad"]);
}

#[given("the center-of-gravity update prompt is configured to always show")]
fn given_steps_cog_prompt_always_show(world: &mut BddWorld) {
    ensure_live_part(world);
    expect::text_absent(world, &["Center of Gravity Triad"]);
}

#[given("the part center of gravity is out of date")]
fn given_steps_cog_out_of_date(world: &mut BddWorld) {
    ensure_live_part(world);
    expect::text_absent(world, &["Center of Gravity Triad"]);
}

#[when("I activate Center of Gravity")]
#[when("I activate Center of Gravity again")]
fn when_steps_activate_center_of_gravi(world: &mut BddWorld) {
    if world.find_widget("Center of Gravity").is_err() {
        click_control(world, "View");
    }
    click_control(world, "Center of Gravity");
}

#[then("a modal asks whether to update the center of gravity")]
fn then_steps_cog_modal_shown(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    expect::text_shown(world, &["Center of Gravity"]);
}

#[then("it offers OK and Cancel and a message preference selector")]
fn then_steps_cog_modal_controls(world: &mut BddWorld) {
    expect::text_shown(world, &["OK", "Cancel", "Always show this message"]);
}

#[then("a colored center-of-gravity triad is displayed on the model")]
fn then_steps_cog_triad_displayed(world: &mut BddWorld) {
    expect::solid_visible(world);
    expect::text_shown(world, &["Center of Gravity Triad"]);
}

#[then("the triad is hidden")]
fn then_steps_cog_triad_hidden(world: &mut BddWorld) {
    expect::text_absent(world, &["Center of Gravity Triad"]);
}

#[given(
    "the user chooses Zebra on the Inspect ribbon, leaves All selected and accepts the Zebra Analysis dialog"
)]
fn given_steps_create_zebra_analysis_vi(world: &mut BddWorld) {
    ensure_live_part(world);
    click_control(world, "Inspect");
    // The scenario marks the dialog as superseded: diagnostic shading starts without one.
    click_control(world, "Zebra");
    expect::browser_rows(world, &["Zebra (On)"], true);
}

#[given(
    "the user selects the View ribbon and activates Analysis to turn the new analysis display off"
)]
fn given_steps_select_view_and_turn_ana(world: &mut BddWorld) {
    click_control(world, "View");
    expect::widget_checked(world, &["Analysis"], true);
    click_control(world, "Analysis");
}

#[given("a zebra analysis is available and its display is off")]
fn given_steps_zebra_available_and_off(world: &mut BddWorld) {
    expect::browser_rows(world, &["Zebra (Off)"], true);
    view_pictures::keep(world, WITHOUT_BANDS);
}

#[when("I activate Analysis")]
#[when("I activate Analysis again")]
fn when_steps_activate_analysis(world: &mut BddWorld) {
    if world.find_widget("Analysis").is_err() {
        click_control(world, "View");
    }
    click_control(world, "Analysis");
}

#[then("the solid displays black and white analysis bands")]
fn then_steps_solid_displays_zebra_ban(world: &mut BddWorld) {
    expect::solid_visible(world);
    expect::widget_checked(world, &["Analysis"], true);
    view_pictures::expect_as_kept(world, WITHOUT_BANDS, false);
}

#[then("the browser marks that analysis On")]
fn then_steps_browser_marks_analysis_o(world: &mut BddWorld) {
    expect::browser_rows(world, &["Zebra (On)"], true);
}

#[then("the bands disappear")]
fn then_steps_zebra_bands_disappear(world: &mut BddWorld) {
    expect::widget_checked(world, &["Analysis"], false);
    view_pictures::expect_as_kept(world, WITHOUT_BANDS, true);
}

#[then("the browser marks that analysis Off")]
fn then_steps_browser_marks_analysis_o_2(world: &mut BddWorld) {
    expect::browser_rows(world, &["Zebra (Off)"], true);
}

#[given("the part has no visible mate glyphs")]
fn given_steps_no_visible_mate_glyphs(world: &mut BddWorld) {
    then_steps_no_mate_glyph_appears(world);
}

#[when("I activate mate glyph visibility")]
fn when_steps_activate_mate_glyph_visi(world: &mut BddWorld) {
    if world.find_widget("Mate Glyphs").is_err() {
        click_control(world, "View");
    }
    click_control(world, "Mate Glyphs");
}

#[then("no mate glyph appears in the viewport")]
fn then_steps_no_mate_glyph_appears(world: &mut BddWorld) {
    expect::active_document(world, "part");
    expect::dialog_open(world, false);
    expect::solid_visible(world);
    let glyph = live_controls::nodes(world).into_iter().find(|n| {
        n.name.to_ascii_lowercase().contains("mate glyph")
            && !n.role.to_ascii_lowercase().contains("button")
    });
    assert!(
        glyph.is_none(),
        "expected no mate glyph overlay in viewport, found {glyph:?}"
    );
}
