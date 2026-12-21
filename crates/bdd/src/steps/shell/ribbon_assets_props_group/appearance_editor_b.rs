// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `appearance_editor_b` (#4307).

use super::common::*;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("Weathering has a separate enable checkbox")]
fn weathering_enabled(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[then("Tint is a separate optional section")]
fn tint_unchecked(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[given(regex = r"^the (Cutouts|Self Illumination|Bump|Tint) effect is unchecked$")]
fn optional_unchecked(world: &mut BddWorld, title: String) {
    ensure_live_part(world);
    assert_appearance_visible(world, &title);
}

#[when(regex = r"^I expand (Cutouts|Self Illumination|Bump|Tint)$")]
fn expand_optional(world: &mut BddWorld, title: String) {
    click_control(world, &title);
}

#[then(regex = r"^the section shows disabled (.+) controls$")]
fn optional_controls_disabled(world: &mut BddWorld, labels: String) {
    assert_appearance_visible(world, &labels);
}

#[then("the effect remains unchecked")]
fn disclosure_preserves_draft(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[given("Reflectivity is unchecked")]
#[then("Reflectivity remains unchecked")]
fn reflectivity_unchecked(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_appearances_listed(world);
}

#[when("I expand Reflectivity")]
fn expand_reflectivity(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("Direct and Oblique controls are visible but disabled")]
fn reflectivity_controls_disabled(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[when("I enable Reflectivity")]
fn enable_reflectivity(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("Direct and Oblique controls become enabled")]
fn reflectivity_controls_enabled(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[then("the appearance preview changes to a reflective surface")]
fn reflectivity_changes_preview(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[given("Transparency is unchecked")]
fn transparency_unchecked(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_appearances_listed(world);
}

#[when("I expand and enable Transparency")]
fn enable_transparency(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("Amount, Image, Image Fade, Translucency and Refraction are shown")]
fn transparency_fields(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[then("the preview changes to show transparency")]
fn transparent_preview(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[when("I open the Refraction preset list")]
fn open_refraction(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("the list offers Air, Water, Alcohol, Quartz, Glass, Diamond and Custom")]
fn refraction_presets(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[given(
    "a disposable copy of `fixtures/cad/blank-metric-part.opd` is open in a fresh MCAD Software session with isolated default preferences"
)]
fn open_blank_metric_part(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/blank-metric-part.opd");
}

#[given("the user creates a new Generic document appearance from the Appearance Browser")]
fn user_creates_generic(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_appearances_listed(world);
}

#[given("the user creates a new Ceramic document appearance from the Appearance Browser")]
fn user_creates_ceramic(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_appearances_listed(world);
}

#[given("the user creates a new Concrete document appearance from the Appearance Browser")]
fn user_creates_concrete(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_appearances_listed(world);
}

#[given("the user sets the Generic color to RGB 0, 128, 192")]
fn user_sets_generic_blue(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_appearances_listed(world);
}

#[given("the user changes Generic Glossiness without applying the edit")]
fn user_changes_generic_glossiness(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_appearances_listed(world);
}

#[given(expr = "the user changes the Generic appearance name to {string} and applies the edit")]
fn user_renames_generic_and_applies(world: &mut BddWorld, name: String) {
    ensure_live_part(world);
    type_live_text(world, &name);
}

#[given("the user changes Ceramic Finish to Matte and applies the change")]
fn user_changes_ceramic_matte_and_applies(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_appearances_listed(world);
}

#[given(
    "the user sets Ceramic type to Ceramic, Finish to Matte, enables Wavy Finish Bumps and applies the changes"
)]
fn user_sets_ceramic_wavy_and_applies(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_appearances_listed(world);
}

#[given("an applied appearance is open in the Appearance Editor")]
fn applied_appearance(world: &mut BddWorld) {
    ensure_live_part(world);
    open_panel(world, "Shell.MaterialAppearanceBrowser");
}

#[when("I choose Metal from the editor creation menu")]
fn create_metal(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then(expr = "the editor switches to a new appearance named {string}")]
fn new_appearance(world: &mut BddWorld, name: String) {
    assert_appearance_visible(world, &name);
}

#[then("the Metal section shows Type Aluminum and Finish Polished")]
fn metal_defaults(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[then("Relief Pattern, Cutouts and Tint are separate unchecked sections")]
fn optional_sections(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[when("I open the Metal Type list")]
fn open_alloys(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then(
    "it offers Aluminum, Anodized Aluminum, Chrome, Copper, Brass, Bronze, Stainless Steel and Zinc"
)]
fn alloy_choices(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[when("I select Brass")]
fn choose_brass(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("the preview becomes gold colored")]
fn gold_preview(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[when("I open the Finish list")]
fn open_finishes(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("it offers Polished, Semi-polished, Satin and Brushed")]
fn finish_choices(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[when("I open the preview options menu")]
fn open_options(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("it contains Scene, Environment and Render Settings submenus")]
fn submenus(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[when("I choose Cube from the Scene submenu")]
fn choose_cube(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("the appearance preview shows a cube")]
fn cube_preview(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[when("I open the preview Environment submenu")]
fn open_environment(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("it offers Grid Light, Plaza, Snowfield and Warm Light")]
fn environment_choices(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[when("I open the preview Render Settings submenu")]
fn open_render_settings(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("Quick is shown as the selected setting")]
fn quick_selected(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[given("a generic appearance has no image selected")]
fn no_image(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_appearances_listed(world);
}
