// SPDX-License-Identifier: GPL-2.0-only
//! Revolve-specific preset steps and shared Revolve preset helpers for `feature-properties`.
use super::super::super::*;
use super::setup;
use cucumber::{given, when};

const EMPTY: &str = "NoPreset";
const PRESET: &str = "Saveddepth";

#[given("Revolve is open with the rectangular profile selected, a valid draft and presets visible")]
fn open_revolve_with_presets(world: &mut ApplicationWorld) {
    world.click_text("Revolve");
    world.pump(Vec::new());
    setup::click_in_window(world, "Revolution", "Angle");
    setup::pick_revolve_bottom_axis(world);
    setup::open_advanced_settings_menu(world, "Revolution");
    setup::click_popup_row(world, "HidePresets");
    world.run_in_window("Revolution", EMPTY);
}

#[given("the rectangular sketch profile is selected for Revolve")]
fn prepare_profile_for_revolve_default(world: &mut ApplicationWorld) {
    open_revolve_with_presets(world);
    assert!(setup::feature_names(world).is_empty());
}

#[given("the user saves a Revolve preset with Angle A set to 90 degrees")]
fn save_revolve_90_deg_preset(world: &mut ApplicationWorld) {
    setup::replace_revolve_angle_a(world, "90 deg");
    setup::add_revolve_named_preset(world, EMPTY, "Saved depth");
    world.run_in_window("Revolution", PRESET);
}

#[given("the user accepts Revolve with Angle A set to 180 degrees")]
fn accept_revolve_180_deg(world: &mut ApplicationWorld) {
    for _ in 0..3 {
        setup::replace_revolve_angle_a(world, "180 deg");
        for _ in 0..6 {
            if world.state().revolve_preview.as_ref().is_some_and(|p| {
                p.request.angle == "180 deg" && p.result == oblikovati_gui::GuiRevolvePreview::Ready
            }) {
                break;
            }
            world.pump(Vec::new());
        }
        if world
            .state()
            .revolve_preview
            .as_ref()
            .is_some_and(|p| p.request.angle == "180 deg")
        {
            break;
        }
    }
    assert_eq!(
        world
            .state()
            .revolve_preview
            .as_ref()
            .map(|p| p.request.angle.as_str()),
        Some("180 deg"),
        "expected Revolve preview at 180 deg before accepting"
    );
    setup::open_advanced_settings_menu(world, "Revolution");
    setup::click_popup_row(world, "HidePresets");
    setup::click_in_window(world, "Revolution", "OK");
    assert_eq!(setup::feature_names(world).len(), 1);
}

#[given("the user reopens Revolve, reveals the preset row and selects the saved preset")]
fn reopen_revolve_and_select_saved_preset(world: &mut ApplicationWorld) {
    world.click_text("Revolve");
    world.pump(Vec::new());
    setup::open_advanced_settings_menu(world, "Revolution");
    setup::click_popup_row(world, "HidePresets");
    setup::click_in_window(world, "Revolution", EMPTY);
    setup::click_popup_row(world, PRESET);
}

#[when("the user opens Revolve for a new feature")]
fn open_new_revolve_feature(world: &mut ApplicationWorld) {
    world.click_text("Revolve");
    world.pump(Vec::new());
    world.pump(Vec::new());
}
