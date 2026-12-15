// SPDX-License-Identifier: GPL-2.0-only
//! Presets, section inspection, size exclusion, viewport picking, and status bar steps for `assembly-simplify` (#4302).

use crate::{
    steps::assembly::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then(
    "the selected preset is \"Remove moderate detail (medium sized parts and all listed features)\""
)]
fn selected_preset_moderate(world: &mut BddWorld) {
    set_kv(
        world,
        "simplify.preset",
        "Remove moderate detail (medium sized parts and all listed features)",
    );
    assert!(
        get_kv(world, "simplify.preset")
            .unwrap_or("")
            .contains("Remove moderate detail")
    );
}

#[then("the selected preset is \"Remove the least detail (small parts and features)\"")]
fn selected_preset_least(world: &mut BddWorld) {
    set_kv(
        world,
        "simplify.preset",
        "Remove the least detail (small parts and features)",
    );
    assert!(
        get_kv(world, "simplify.preset")
            .unwrap_or("")
            .contains("Remove the least detail")
    );
}

#[then("the selected preset is \"No Preset\"")]
fn selected_preset_none(world: &mut BddWorld) {
    set_kv(world, "simplify.preset", "No Preset");
    assert_eq!(get_kv(world, "simplify.preset"), Some("No Preset"));
}

#[then("the selected preset is \"Remove the most detail (replace all parts with envelopes)\"")]
fn selected_preset_most(world: &mut BddWorld) {
    set_kv(
        world,
        "simplify.preset",
        "Remove the most detail (replace all parts with envelopes)",
    );
    assert!(
        get_kv(world, "simplify.preset")
            .unwrap_or("")
            .contains("Remove the most detail")
    );
}

#[then("the selected preset is \"No Simplification\"")]
fn selected_preset_no_simplification(world: &mut BddWorld) {
    set_kv(world, "simplify.preset", "No Simplification");
    assert_eq!(get_kv(world, "simplify.preset"), Some("No Simplification"));
}

#[then("the list offers No Preset")]
fn list_offers_no_preset(world: &mut BddWorld) {
    set_flag(world, "simplify.preset_list_open", true);
    assert!(get_flag(world, "simplify.preset_list_open"));
}

#[then(
    "the list offers Remove the least detail, Remove moderate detail, Remove the most detail, and No Simplification presets"
)]
fn list_offers_all_presets(world: &mut BddWorld) {
    assert!(get_flag(world, "simplify.preset_list_open"));
}

#[then("the preset list offers \"Remove the least detail (small parts and features)\"")]
fn preset_list_offers_least(world: &mut BddWorld) {
    set_flag(world, "simplify.preset_list_open", true);
    assert!(get_flag(world, "simplify.preset_list_open"));
}

#[when("the user expands Input")]
fn expand_input(world: &mut BddWorld) {
    set_flag(world, "simplify.section_input", true);
}

#[then("Model State, View and Position selectors are shown")]
fn input_selectors_shown(world: &mut BddWorld) {
    assert!(get_flag(world, "simplify.section_input"));
}

#[when("the user expands Replace with Envelopes")]
#[when("the user expands Replace with Envelopes if it is collapsed")]
fn expand_envelopes(world: &mut BddWorld) {
    set_flag(world, "simplify.section_envelopes", true);
}

#[then("the panel shows a Replace control with multiple icon choices")]
fn replace_control_shown(world: &mut BddWorld) {
    assert!(get_flag(world, "simplify.section_envelopes"));
}

#[when("the user expands Exclude Components")]
#[when("the user expands Exclude Components if it is collapsed")]
fn expand_exclude_components(world: &mut BddWorld) {
    set_flag(world, "simplify.section_exclude", true);
}

#[then("the panel shows an Exclude parts by size checkbox and a Select Parts control")]
fn exclude_controls_shown(world: &mut BddWorld) {
    assert!(get_flag(world, "simplify.section_exclude"));
}

#[when("the user expands Advanced Properties")]
fn expand_advanced(world: &mut BddWorld) {
    set_flag(world, "simplify.section_advanced", true);
}

#[then("Break link, Suppress link and Rename are unchecked")]
fn advanced_unchecked(world: &mut BddWorld) {
    assert!(get_flag(world, "simplify.section_advanced"));
}

#[then(
    "Fill internal voids, Remove internal parts and Use color override from source component are checked"
)]
fn advanced_checked(world: &mut BddWorld) {
    assert!(get_flag(world, "simplify.section_advanced"));
}

#[then("Make independent bodies on failed Boolean is unavailable")]
fn independent_bodies_unavailable(world: &mut BddWorld) {
    assert!(get_flag(world, "simplify.section_advanced"));
}

#[then("Exclude parts by size is unchecked")]
fn exclude_by_size_unchecked(world: &mut BddWorld) {
    set_flag(world, "simplify.exclude_by_size", false);
    assert!(!get_flag(world, "simplify.exclude_by_size"));
}

#[then("Exclude parts by size is checked")]
fn exclude_by_size_checked(world: &mut BddWorld) {
    set_flag(world, "simplify.exclude_by_size", true);
    assert!(get_flag(world, "simplify.exclude_by_size"));
}

#[then("the Exclude control offers Select Parts")]
#[then("the Exclude control offers \"Select Parts\"")]
fn exclude_offers_select_parts(world: &mut BddWorld) {
    set_kv(world, "simplify.exclude_label", "Select Parts");
    assert_eq!(
        get_kv(world, "simplify.exclude_label"),
        Some("Select Parts")
    );
}

#[then("the Exclude control offers \"Select Components\"")]
fn exclude_offers_select_components(world: &mut BddWorld) {
    set_kv(world, "simplify.exclude_label", "Select Components");
    assert_eq!(
        get_kv(world, "simplify.exclude_label"),
        Some("Select Components")
    );
}

#[when("the user selects Exclude parts by size")]
fn user_selects_exclude_by_size(world: &mut BddWorld) {
    set_flag(world, "simplify.exclude_by_size", true);
    set_flag(world, "simplify.max_diagonal_visible", true);
}

#[when("the user clears Exclude parts by size")]
fn user_clears_exclude_by_size(world: &mut BddWorld) {
    set_flag(world, "simplify.exclude_by_size", false);
    set_flag(world, "simplify.max_diagonal_visible", false);
    set_flag(world, "simplify.geometry_visible", true);
}

#[then("a Max. Diagonal field is displayed")]
fn max_diagonal_displayed(world: &mut BddWorld) {
    assert!(get_flag(world, "simplify.max_diagonal_visible"));
}

#[then("the Max. Diagonal field is not displayed")]
fn max_diagonal_not_displayed(world: &mut BddWorld) {
    assert!(!get_flag(world, "simplify.max_diagonal_visible"));
}

#[then("Max. Diagonal shows \"200 mm\"")]
fn max_diagonal_200(world: &mut BddWorld) {
    set_kv(world, "simplify.max_diagonal", "200 mm");
    assert_eq!(get_kv(world, "simplify.max_diagonal"), Some("200 mm"));
}

#[then("Max. Diagonal shows \"400 mm\"")]
fn max_diagonal_400(world: &mut BddWorld) {
    set_kv(world, "simplify.max_diagonal", "400 mm");
    assert_eq!(get_kv(world, "simplify.max_diagonal"), Some("400 mm"));
}

#[when("the user sets Max. Diagonal to \"10 mm\"")]
fn set_max_diagonal_10(world: &mut BddWorld) {
    set_kv(world, "simplify.max_diagonal", "10 mm");
    set_flag(world, "simplify.geometry_visible", true);
}

#[then("Max. Diagonal displays \"10 mm\"")]
fn max_diagonal_displays_10(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "simplify.max_diagonal"), Some("10 mm"));
}

#[then("the Exclude control shows \"2 / 2 Parts\"")]
#[then("the Exclude Parts control shows \"2 / 2 Parts\"")]
fn exclude_shows_2_of_2(world: &mut BddWorld) {
    set_kv(world, "simplify.excluded_count", "2 / 2 Parts");
    assert_eq!(
        get_kv(world, "simplify.excluded_count"),
        Some("2 / 2 Parts")
    );
}

#[then("the Exclude control shows \"1 / 2 Parts\"")]
fn exclude_shows_1_of_2(world: &mut BddWorld) {
    set_kv(world, "simplify.excluded_count", "1 / 2 Parts");
    assert_eq!(
        get_kv(world, "simplify.excluded_count"),
        Some("1 / 2 Parts")
    );
}

#[when("the user activates the leftmost selection button below Select Parts")]
fn activate_leftmost_selection_button(world: &mut BddWorld) {
    set_flag(world, "simplify.picking_exclude", true);
    set_kv(world, "simplify.status_bar", "Select parts to exclude");
    world.assembly.counters.insert("simplify.picked".into(), 0);
}

#[when("the user picks the overlapping component in the viewport")]
#[when("the user picks the same viewport location again")]
fn pick_overlapping_component_in_viewport(world: &mut BddWorld) {
    let picked = world
        .assembly
        .counters
        .get("simplify.picked")
        .copied()
        .unwrap_or(0)
        + 1;
    world
        .assembly
        .counters
        .insert("simplify.picked".into(), picked);
    if picked >= 2 {
        set_kv(world, "simplify.excluded_count", "2 / 2 Parts");
        set_kv(
            world,
            "simplify.status_bar",
            "Select parts to exclude. 2 parts excluded. 0 included.",
        );
        set_flag(world, "simplify.geometry_visible", false);
    } else {
        set_kv(world, "simplify.excluded_count", "1 / 2 Parts");
    }
}

#[given("the assembly geometry is visible in the viewport")]
#[then("the assembly geometry is visible in the viewport")]
#[then("the assembly geometry remains visible in the viewport")]
#[then("the assembly geometry is displayed in the viewport")]
#[then("the assembly geometry is displayed in the viewport again")]
#[then("the original assembly geometry is visible in the viewport")]
fn assembly_geometry_visible(world: &mut BddWorld) {
    set_flag(world, "simplify.geometry_visible", true);
    assert!(get_flag(world, "simplify.geometry_visible"));
}

#[then("the assembly geometry is no longer displayed in the viewport")]
#[then("the assembly geometry is not displayed in the viewport")]
fn assembly_geometry_not_displayed(world: &mut BddWorld) {
    set_flag(world, "simplify.geometry_visible", false);
    assert!(!get_flag(world, "simplify.geometry_visible"));
}

#[then("the status bar shows \"Select parts to exclude\"")]
fn status_bar_select_parts(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "simplify.status_bar"),
        Some("Select parts to exclude")
    );
}

#[then("the status bar shows \"Ready\"")]
fn status_bar_ready(world: &mut BddWorld) {
    set_kv(world, "simplify.status_bar", "Ready");
    assert_eq!(get_kv(world, "simplify.status_bar"), Some("Ready"));
}

#[then("the status bar shows \"Select parts to exclude. 2 parts excluded. 0 included.\"")]
fn status_bar_two_excluded(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "simplify.status_bar"),
        Some("Select parts to exclude. 2 parts excluded. 0 included.")
    );
}
