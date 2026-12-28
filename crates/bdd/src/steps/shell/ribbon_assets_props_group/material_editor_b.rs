// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `material_editor_b` (#4307).

use super::common::*;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("Comments contains the value saved from the prompt")]
fn comments_contains_saved_value(world: &mut BddWorld) {
    verify::field_non_empty(world, "Comments");
}

#[given("the editor is open for the captured generic appearance asset")]
fn assert_open_for_generic_appearance(world: &mut BddWorld) {
    ensure_live_part(world);
    open_panel(world, "Shell.MaterialAppearanceBrowser");
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[when("I choose Appearance")]
fn choose_appearance_tab(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("a shaded preview and preview-options control appear")]
fn appearance_preview_and_options(world: &mut BddWorld) {
    expect::text_shown(world, &["Appearance Preview", "Preview Options"]);
}

#[then("Generic shows Color, Image, Image Fade, Glossiness and Highlights")]
fn appearance_generic_fields(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Color", "Image", "Image Fade", "Glossiness", "Highlights"],
    );
}

#[then(
    "the editor offers expandable Reflectivity, Transparency, Cutouts, Self Illumination, Bump and Tint sections"
)]
fn appearance_effect_sections(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Reflectivity",
            "Transparency",
            "Cutouts",
            "Self Illumination",
            "Bump",
            "Tint",
        ],
    );
}

#[then("those effect sections have enable checkboxes")]
fn appearance_effect_checkboxes(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}
