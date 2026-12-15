// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `material_editor_b` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("Comments contains the value saved from the prompt")]
fn comments_contains_saved_value(world: &mut BddWorld) {
    step_check(world, "material_editor", "comments_contains_saved_value");
}

#[given("the editor is open for the captured generic appearance asset")]
fn assert_open_for_generic_appearance(world: &mut BddWorld) {
    step_op(
        world,
        "material_editor",
        "assert_open_for_generic_appearance",
    );
}

#[when("I choose Appearance")]
fn choose_appearance_tab(world: &mut BddWorld) {
    step_op(world, "material_editor", "choose_appearance_tab");
}

#[then("a shaded preview and preview-options control appear")]
fn appearance_preview_and_options(world: &mut BddWorld) {
    step_check(world, "material_editor", "appearance_preview_and_options");
}

#[then("Generic shows Color, Image, Image Fade, Glossiness and Highlights")]
fn appearance_generic_fields(world: &mut BddWorld) {
    step_check(world, "material_editor", "appearance_generic_fields");
}

#[then(
    "the editor offers expandable Reflectivity, Transparency, Cutouts, Self Illumination, Bump and Tint sections"
)]
fn appearance_effect_sections(world: &mut BddWorld) {
    step_check(world, "material_editor", "appearance_effect_sections");
}

#[then("those effect sections have enable checkboxes")]
fn appearance_effect_checkboxes(world: &mut BddWorld) {
    step_check(world, "material_editor", "appearance_effect_checkboxes");
}
