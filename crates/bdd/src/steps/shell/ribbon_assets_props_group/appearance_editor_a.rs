// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `appearance_editor_a` (#4307).

use crate::{
    steps::shell::helpers::{set_kv, step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("an applied ceramic appearance is open in the Appearance Editor")]
fn applied_ceramic(world: &mut BddWorld) {
    step_op(world, "appearance_editor", "applied_ceramic");
}

#[given("its type is Ceramic, its finish is Matte, and Wavy Finish Bumps are enabled")]
fn applied_wavy(world: &mut BddWorld) {
    step_op(world, "appearance_editor", "applied_wavy");
}

#[when("I choose Duplicate from the editor creation menu")]
fn choose_duplicate(world: &mut BddWorld) {
    step_op(world, "appearance_editor", "choose_duplicate");
}

#[when("I choose Duplicate as Generic from the editor creation menu")]
fn choose_generic_duplicate(world: &mut BddWorld) {
    step_op(world, "appearance_editor", "choose_generic_duplicate");
}

#[then("the editor switches to a new appearance with a distinct name")]
fn opens_duplicate(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "opens_duplicate");
}

#[then("the new appearance retains the visible type, finish and bump settings")]
fn duplicate_retains_settings(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "duplicate_retains_settings");
}

#[then("the editor shows Generic appearance controls")]
fn generic_controls(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "generic_controls");
}

#[then("the preview resembles the source appearance")]
fn preview_matches_source(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "preview_matches_source");
}

#[given("Finish Bumps is unchecked")]
fn bumps_disabled(world: &mut BddWorld) {
    step_op(world, "appearance_editor", "bumps_disabled");
}

#[when("I expand Finish Bumps")]
fn expand_bumps(world: &mut BddWorld) {
    step_op(world, "appearance_editor", "expand_bumps");
}

#[then("its Type and Amount controls are disabled")]
fn disabled_controls(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "disabled_controls");
}

#[when("I enable Finish Bumps")]
fn enable_bumps(world: &mut BddWorld) {
    step_op(world, "appearance_editor", "enable_bumps");
}

#[then("its Type and Amount controls become enabled")]
fn enabled_controls(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "enabled_controls");
}

#[then("Type offers Wavy and Custom")]
fn bump_type_choices(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "bump_type_choices");
}

#[when("I choose Custom for the bump type")]
fn choose_custom(world: &mut BddWorld) {
    step_op(world, "appearance_editor", "choose_custom");
}

#[then("an image file chooser opens")]
fn chooser_open(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "chooser_open");
}

#[when("I cancel the file chooser")]
fn cancel_chooser(world: &mut BddWorld) {
    step_op(world, "appearance_editor", "cancel_chooser");
}

#[then("the bump Type remains Wavy")]
fn wavy_remains(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "wavy_remains");
}

#[when("I choose Ceramic from the create-appearance menu")]
#[given("a newly created ceramic appearance is open in the Appearance Editor")]
#[given("a ceramic appearance is open in the Appearance Editor")]
fn create_ceramic(world: &mut BddWorld) {
    step_op(world, "appearance_editor", "create_ceramic");
}

#[then(expr = "a selected document appearance named {string} is created")]
fn selected_ceramic(world: &mut BddWorld, name: String) {
    set_kv(world, "appearance_editor.selected_ceramic", name);
    step_check(world, "appearance_editor", "selected_ceramic");
}

#[then("the Appearance Editor opens with a preview and an editable name")]
fn editor_preview(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "editor_preview");
}

#[then("the Ceramic section shows Type, Color and Finish")]
fn ceramic_fields(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "ceramic_fields");
}

#[then("Type offers Ceramic and Porcelain")]
fn types(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "types");
}

#[then("Finish offers High Gloss / Glazed, Satin and Matte")]
fn finishes(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "finishes");
}

#[then("Finish Bumps, Relief Pattern and Tint are separate optional sections")]
fn effects(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "effects");
}

#[when("I select Ceramic as its Type")]
fn choose_ceramic(world: &mut BddWorld) {
    step_op(world, "appearance_editor", "choose_ceramic");
}

#[when("I select Matte as its Finish")]
fn choose_matte(world: &mut BddWorld) {
    step_op(world, "appearance_editor", "choose_matte");
}

#[then("the selected Type and Finish are shown in their controls")]
fn selected_fields(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "selected_fields");
}

#[then("the preview displays the changed finish")]
fn changed_finish(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "changed_finish");
}

#[given("Relief Pattern is unchecked")]
fn relief_disabled(world: &mut BddWorld) {
    step_op(world, "appearance_editor", "relief_disabled");
}

#[when("I expand Relief Pattern")]
fn expand_relief(world: &mut BddWorld) {
    step_op(world, "appearance_editor", "expand_relief");
}

#[then("its Image slot and Amount control are disabled")]
fn disabled_relief_controls(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "disabled_relief_controls");
}

#[then("the Image slot reports that no image is selected")]
fn relief_has_no_image(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "relief_has_no_image");
}

#[when("I choose Concrete from the create-appearance menu")]
#[given("a new concrete appearance is open in the Appearance Editor")]
fn create_concrete(world: &mut BddWorld) {
    step_op(world, "appearance_editor", "create_concrete");
}

#[then(expr = "a document appearance named {string} opens in the Appearance Editor")]
fn concrete_open(world: &mut BddWorld, name: String) {
    set_kv(world, "appearance_editor.concrete_open", name);
    step_check(world, "appearance_editor", "concrete_open");
}

#[then("its Concrete section shows Color and Sealant")]
fn fields(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "fields");
}

#[then("Sealant offers None, Epoxy and Acrylic")]
fn sealant_choices(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "sealant_choices");
}

#[when("I select Epoxy as Sealant")]
fn choose_epoxy(world: &mut BddWorld) {
    step_op(world, "appearance_editor", "choose_epoxy");
}

#[then("the preview changes")]
fn changed_preview(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "changed_preview");
}

#[then("the editor stays open and shows Epoxy")]
fn applied_epoxy(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "applied_epoxy");
}

#[when("I expand Finish Bumps and open its Type list")]
fn open_finish_bumps(world: &mut BddWorld) {
    step_op(world, "appearance_editor", "open_finish_bumps");
}

#[then("it offers Broom Straight, Broom Curved, Smooth, Polished and Stamped/Custom")]
fn finish_choices(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "finish_choices");
}

#[then("Finish Bumps has no separate enable checkbox")]
fn no_finish_toggle(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "no_finish_toggle");
}

#[when("I expand Weathering and open its Type list")]
fn open_weathering(world: &mut BddWorld) {
    step_op(world, "appearance_editor", "open_weathering");
}

#[then("it offers Automatic and Custom Image")]
fn weathering_choices(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "weathering_choices");
}
