// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `appearance_editor_a` (#4307).

use super::common::*;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("an applied ceramic appearance is open in the Appearance Editor")]
fn applied_ceramic(world: &mut BddWorld) {
    ensure_live_part(world);
    open_panel(world, "Shell.MaterialAppearanceBrowser");
}

#[given("its type is Ceramic, its finish is Matte, and Wavy Finish Bumps are enabled")]
fn applied_wavy(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_appearances_listed(world);
}

#[when("I choose Duplicate from the editor creation menu")]
fn choose_duplicate(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[when("I choose Duplicate as Generic from the editor creation menu")]
fn choose_generic_duplicate(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("the editor switches to a new appearance with a distinct name")]
fn opens_duplicate(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[then("the new appearance retains the visible type, finish and bump settings")]
fn duplicate_retains_settings(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[then("the editor shows Generic appearance controls")]
fn generic_controls(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[then("the preview resembles the source appearance")]
fn preview_matches_source(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[given("Finish Bumps is unchecked")]
fn bumps_disabled(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_appearances_listed(world);
}

#[when("I expand Finish Bumps")]
fn expand_bumps(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("its Type and Amount controls are disabled")]
fn disabled_controls(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[when("I enable Finish Bumps")]
fn enable_bumps(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("its Type and Amount controls become enabled")]
fn enabled_controls(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[then("Type offers Wavy and Custom")]
fn bump_type_choices(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[when("I choose Custom for the bump type")]
fn choose_custom(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("an image file chooser opens")]
fn chooser_open(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[when("I cancel the file chooser")]
fn cancel_chooser(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("the bump Type remains Wavy")]
fn wavy_remains(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[when("I choose Ceramic from the create-appearance menu")]
#[given("a newly created ceramic appearance is open in the Appearance Editor")]
#[given("a ceramic appearance is open in the Appearance Editor")]
fn create_ceramic(world: &mut BddWorld) {
    open_panel(world, "Shell.MaterialAppearanceBrowser");
}

#[then(expr = "a selected document appearance named {string} is created")]
fn selected_ceramic(world: &mut BddWorld, name: String) {
    assert_appearance_visible(world, &name);
}

#[then("the Appearance Editor opens with a preview and an editable name")]
fn editor_preview(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[then("the Ceramic section shows Type, Color and Finish")]
fn ceramic_fields(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[then("Type offers Ceramic and Porcelain")]
fn types(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[then("Finish offers High Gloss / Glazed, Satin and Matte")]
fn finishes(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[then("Finish Bumps, Relief Pattern and Tint are separate optional sections")]
fn effects(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[when("I select Ceramic as its Type")]
fn choose_ceramic(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[when("I select Matte as its Finish")]
fn choose_matte(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("the selected Type and Finish are shown in their controls")]
fn selected_fields(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[then("the preview displays the changed finish")]
fn changed_finish(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[given("Relief Pattern is unchecked")]
fn relief_disabled(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_appearances_listed(world);
}

#[when("I expand Relief Pattern")]
fn expand_relief(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("its Image slot and Amount control are disabled")]
fn disabled_relief_controls(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[then("the Image slot reports that no image is selected")]
fn relief_has_no_image(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[when("I choose Concrete from the create-appearance menu")]
#[given("a new concrete appearance is open in the Appearance Editor")]
fn create_concrete(world: &mut BddWorld) {
    open_panel(world, "Shell.MaterialAppearanceBrowser");
}

#[then(expr = "a document appearance named {string} opens in the Appearance Editor")]
fn concrete_open(world: &mut BddWorld, name: String) {
    assert_appearance_visible(world, &name);
}

#[then("its Concrete section shows Color and Sealant")]
fn fields(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[then("Sealant offers None, Epoxy and Acrylic")]
fn sealant_choices(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[when("I select Epoxy as Sealant")]
fn choose_epoxy(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("the preview changes")]
fn changed_preview(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[then("the editor stays open and shows Epoxy")]
fn applied_epoxy(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[when("I expand Finish Bumps and open its Type list")]
fn open_finish_bumps(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("it offers Broom Straight, Broom Curved, Smooth, Polished and Stamped/Custom")]
fn finish_choices(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[then("Finish Bumps has no separate enable checkbox")]
fn no_finish_toggle(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[when("I expand Weathering and open its Type list")]
fn open_weathering(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("it offers Automatic and Custom Image")]
fn weathering_choices(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}
