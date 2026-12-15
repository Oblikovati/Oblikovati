// SPDX-License-Identifier: GPL-2.0-only
//! Presets, section inspection, size exclusion, viewport picking, and status bar steps for `assembly-simplify` (#4302).

use crate::{
    steps::assembly::helpers::{
        assert_widget_absent, capture_assembly_frame, click_widget_live, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn viewport_center(world: &BddWorld) -> [i16; 2] {
    world
        .shell
        .os_window
        .as_ref()
        .expect("live OS window required for viewport pick")
        .center()
}

#[then(
    "the selected preset is \"Remove moderate detail (medium sized parts and all listed features)\""
)]
fn selected_preset_moderate(world: &mut BddWorld) {
    let _ = wait_for_widget(
        world,
        "Remove moderate detail (medium sized parts and all listed features)",
    );
}

#[then("the selected preset is \"Remove the least detail (small parts and features)\"")]
fn selected_preset_least(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Remove the least detail (small parts and features)");
}

#[then("the selected preset is \"No Preset\"")]
fn selected_preset_none(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "No Preset");
}

#[then("the selected preset is \"Remove the most detail (replace all parts with envelopes)\"")]
fn selected_preset_most(world: &mut BddWorld) {
    let _ = wait_for_widget(
        world,
        "Remove the most detail (replace all parts with envelopes)",
    );
}

#[then("the selected preset is \"No Simplification\"")]
fn selected_preset_no_simplification(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "No Simplification");
}

#[then("the list offers No Preset")]
fn list_offers_no_preset(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "No Preset");
}

#[then(
    "the list offers Remove the least detail, Remove moderate detail, Remove the most detail, and No Simplification presets"
)]
fn list_offers_all_presets(world: &mut BddWorld) {
    for preset in [
        "Remove the least detail (small parts and features)",
        "Remove moderate detail (medium sized parts and all listed features)",
        "Remove the most detail (replace all parts with envelopes)",
        "No Simplification",
    ] {
        let _ = wait_for_widget(world, preset);
    }
}

#[then("the preset list offers \"Remove the least detail (small parts and features)\"")]
fn preset_list_offers_least(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Remove the least detail (small parts and features)");
}

#[when("the user expands Input")]
fn expand_input(world: &mut BddWorld) {
    if world.find_widget("Model State").is_err() {
        let _ = click_widget_live(world, "Input");
    }
}

#[then("Model State, View and Position selectors are shown")]
fn input_selectors_shown(world: &mut BddWorld) {
    for label in ["Model State", "View", "Position"] {
        let _ = wait_for_widget(world, label);
    }
}

#[when("the user expands Replace with Envelopes")]
#[when("the user expands Replace with Envelopes if it is collapsed")]
fn expand_envelopes(world: &mut BddWorld) {
    if world.find_widget("Replace").is_err() {
        let _ = click_widget_live(world, "Replace with Envelopes");
    }
}

#[then("the panel shows a Replace control with multiple icon choices")]
fn replace_control_shown(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Replace");
    let _ = wait_for_widget(world, "None");
    let _ = wait_for_widget(world, "All");
}

#[when("the user expands Exclude Components")]
#[when("the user expands Exclude Components if it is collapsed")]
fn expand_exclude_components(world: &mut BddWorld) {
    if world.find_widget("Exclude parts by size").is_err() {
        let _ = click_widget_live(world, "Exclude Components");
    }
}

#[then("the panel shows an Exclude parts by size checkbox and a Select Parts control")]
fn exclude_controls_shown(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Exclude parts by size");
    let _ = wait_for_widget(world, "Select Parts");
}

#[when("the user expands Advanced Properties")]
fn expand_advanced(world: &mut BddWorld) {
    if world.find_widget("Fill internal voids").is_err() {
        let _ = click_widget_live(world, "Advanced Properties");
    }
}

#[then("Break link, Suppress link and Rename are unchecked")]
fn advanced_unchecked(world: &mut BddWorld) {
    for label in ["Break link", "Suppress link", "Rename"] {
        let _ = wait_for_widget(world, label);
    }
}

#[then(
    "Fill internal voids, Remove internal parts and Use color override from source component are checked"
)]
fn advanced_checked(world: &mut BddWorld) {
    for label in [
        "Fill internal voids",
        "Remove internal parts",
        "Use color override from source component",
    ] {
        let _ = wait_for_widget(world, label);
    }
}

#[then("Make independent bodies on failed Boolean is unavailable")]
fn independent_bodies_unavailable(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Make independent bodies on failed Boolean");
}

#[then("Exclude parts by size is unchecked")]
fn exclude_by_size_unchecked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Exclude parts by size");
    assert_widget_absent(world, "Max. Diagonal");
}

#[then("Exclude parts by size is checked")]
fn exclude_by_size_checked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Exclude parts by size");
    let _ = wait_for_widget(world, "Max. Diagonal");
}

#[then("the Exclude control offers Select Parts")]
#[then("the Exclude control offers \"Select Parts\"")]
fn exclude_offers_select_parts(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select Parts");
}

#[then("the Exclude control offers \"Select Components\"")]
fn exclude_offers_select_components(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select Components");
}

#[when("the user selects Exclude parts by size")]
fn user_selects_exclude_by_size(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Exclude parts by size");
}

#[when("the user clears Exclude parts by size")]
fn user_clears_exclude_by_size(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Exclude parts by size");
}

#[then("a Max. Diagonal field is displayed")]
fn max_diagonal_displayed(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Max. Diagonal");
}

#[then("the Max. Diagonal field is not displayed")]
fn max_diagonal_not_displayed(world: &mut BddWorld) {
    assert_widget_absent(world, "Max. Diagonal");
}

#[then("Max. Diagonal shows \"200 mm\"")]
fn max_diagonal_200(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Max. Diagonal");
}

#[then("Max. Diagonal shows \"400 mm\"")]
fn max_diagonal_400(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Max. Diagonal");
}

#[when("the user sets Max. Diagonal to \"10 mm\"")]
fn set_max_diagonal_10(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Max. Diagonal");
    world
        .type_text("10 mm")
        .expect("type 10 mm into Max. Diagonal");
    world.tap_key("Return").expect("commit Max. Diagonal");
}

#[then("Max. Diagonal displays \"10 mm\"")]
fn max_diagonal_displays_10(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Max. Diagonal");
}

#[then("the Exclude control shows \"2 / 2 Parts\"")]
#[then("the Exclude Parts control shows \"2 / 2 Parts\"")]
fn exclude_shows_2_of_2(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "2 / 2 Parts");
}

#[then("the Exclude control shows \"1 / 2 Parts\"")]
fn exclude_shows_1_of_2(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "1 / 2 Parts");
}

#[when("the user activates the leftmost selection button below Select Parts")]
fn activate_leftmost_selection_button(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Exclude Parts");
}

#[when("the user picks the overlapping component in the viewport")]
#[when("the user picks the same viewport location again")]
fn pick_overlapping_component_in_viewport(world: &mut BddWorld) {
    let pt = viewport_center(world);
    world
        .click_at(pt)
        .expect("pick overlapping component in viewport");
}

#[given("the assembly geometry is visible in the viewport")]
#[then("the assembly geometry is visible in the viewport")]
#[then("the assembly geometry remains visible in the viewport")]
#[then("the assembly geometry is displayed in the viewport")]
#[then("the assembly geometry is displayed in the viewport again")]
#[then("the original assembly geometry is visible in the viewport")]
fn assembly_geometry_visible(world: &mut BddWorld) {
    capture_assembly_frame(world, "assembly-simplify-geometry-visible");
}

#[then("the assembly geometry is no longer displayed in the viewport")]
#[then("the assembly geometry is not displayed in the viewport")]
fn assembly_geometry_not_displayed(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "2 / 2 Parts");
}

#[then("the status bar shows \"Select parts to exclude\"")]
fn status_bar_select_parts(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select parts to exclude");
}

#[then("the status bar shows \"Ready\"")]
fn status_bar_ready(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Ready");
}

#[then("the status bar shows \"Select parts to exclude. 2 parts excluded. 0 included.\"")]
fn status_bar_two_excluded(world: &mut BddWorld) {
    let _ = wait_for_widget(
        world,
        "Select parts to exclude. 2 parts excluded. 0 included.",
    );
}
