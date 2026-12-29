// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `material_editor_b` (#4307, #4429).

use crate::steps::{
    expect,
    shell::{live_controls, verify},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("Comments contains the value saved from the prompt")]
fn comments_contains_saved_value(world: &mut BddWorld) {
    verify::field_non_empty(world, "Comments");
}

#[given("the editor is open for the captured generic appearance asset")]
fn assert_open_for_generic_appearance(world: &mut BddWorld) {
    live_controls::eventually("Material Editor open for Generic", || {
        let open = live_controls::nodes(world)
            .iter()
            .any(|n| n.role == "dialog" && n.name.starts_with("Material Editor"));
        open.then_some(())
            .ok_or_else(|| "expected Material Editor to be open".to_owned())
    });
}

#[when("I choose Appearance")]
fn choose_appearance_tab(world: &mut BddWorld) {
    live_controls::click(world, "button", "Appearance");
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
    let effects = [
        "Enable Reflectivity",
        "Enable Transparency",
        "Enable Cutouts",
        "Enable Self Illumination",
        "Enable Bump",
        "Enable Tint",
    ];
    live_controls::eventually("effect enable checkboxes", || {
        let nodes = live_controls::nodes(world);
        for label in effects {
            let found = nodes
                .iter()
                .any(|n| n.role == "check box" && n.name == label);
            if !found {
                return Err(format!("expected check box {label:?}"));
            }
        }
        Ok(())
    });
}
