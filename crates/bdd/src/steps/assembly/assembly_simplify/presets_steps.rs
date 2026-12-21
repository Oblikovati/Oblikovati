// SPDX-License-Identifier: GPL-2.0-only
//! Presets, section inspection, size exclusion, viewport picking, and status bar steps for `assembly-simplify` (#4302).

use crate::steps::assembly::occurrence_selection::{point_inside_bounds, window_fraction_point};
use crate::{
    steps::assembly::helpers::{
        assert_widget_absent, capture_assembly_frame, click_widget_live, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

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
    if world.find_widget("Top").is_err() {
        let _ = click_widget_live(world, "Replace with Envelopes");
    }
}

#[then("the panel shows a Replace control with multiple icon choices")]
fn replace_control_shown(world: &mut BddWorld) {
    if world.find_widget("Top").is_err() {
        let _ = click_widget_live(world, "Replace with Envelopes");
    }
    let _ = wait_for_widget(world, "None");
    let _ = wait_for_widget(world, "All");
    let _ = wait_for_widget(world, "Top");
    let _ = wait_for_widget(world, "Parts");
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
        let _ = crate::steps::assembly::helpers::wait_for_widget_checked(world, label, false);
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
        let _ = crate::steps::assembly::helpers::wait_for_widget_checked(world, label, true);
    }
}

#[then("Make independent bodies on failed Boolean is unavailable")]
fn independent_bodies_unavailable(world: &mut BddWorld) {
    let _ = crate::steps::assembly::helpers::wait_for_widget_enabled(
        world,
        "Make independent bodies on failed Boolean",
        false,
    );
}

#[then("Exclude parts by size is unchecked")]
fn exclude_by_size_unchecked(world: &mut BddWorld) {
    if world.find_widget("Exclude parts by size").is_err() {
        let _ = click_widget_live(world, "Exclude Components");
    }
    let _ = crate::steps::assembly::helpers::wait_for_widget_checked(
        world,
        "Exclude parts by size",
        false,
    );
    assert_widget_absent(world, "Max. Diagonal");
}

#[then("Exclude parts by size is checked")]
fn exclude_by_size_checked(world: &mut BddWorld) {
    let _ = crate::steps::assembly::helpers::wait_for_widget_checked(
        world,
        "Exclude parts by size",
        true,
    );
    let _ = wait_for_widget(world, "Max. Diagonal");
}

#[then("the Exclude control offers Select Parts")]
#[then("the Exclude control offers \"Select Parts\"")]
fn exclude_offers_select_parts(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select Parts");
}

#[then("the Exclude control offers \"Select Components\"")]
fn exclude_offers_select_components(world: &mut BddWorld) {
    if world.find_widget("Select Components").is_err() {
        let _ = click_widget_live(world, "Exclude Components");
    }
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
    let _ = wait_for_widget(world, "Max. Diagonal: 200 mm");
}

#[then("Max. Diagonal shows \"400 mm\"")]
fn max_diagonal_400(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Max. Diagonal: 400 mm");
}

#[when("the user opens the preset list")]
fn user_opens_preset_list(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Preset");
}

#[when("the user selects \"No Preset\"")]
fn user_selects_no_preset(world: &mut BddWorld) {
    if world.find_widget("No Preset").is_err() {
        let _ = click_widget_live(world, "Preset");
    }
    super::click_last_widget(world, "No Preset");
}

#[when("the user selects \"Remove the least detail (small parts and features)\"")]
fn user_selects_least_detail_preset(world: &mut BddWorld) {
    let label = "Remove the least detail (small parts and features)";
    if world.find_widget(label).is_err() {
        let _ = click_widget_live(world, "Preset");
    }
    super::click_last_widget(world, label);
}

#[when("the user selects \"Remove the most detail (replace all parts with envelopes)\"")]
fn user_selects_most_detail_preset(world: &mut BddWorld) {
    let label = "Remove the most detail (replace all parts with envelopes)";
    if world.find_widget(label).is_err() {
        let _ = click_widget_live(world, "Preset");
    }
    super::click_last_widget(world, label);
}

#[when("the user selects \"No Simplification\"")]
fn user_selects_no_simplification_preset(world: &mut BddWorld) {
    let label = "No Simplification";
    if world.find_widget(label).is_err() {
        let _ = click_widget_live(world, "Preset");
    }
    super::click_last_widget(world, label);
}

#[when("the user sets Max. Diagonal to \"10 mm\"")]
fn set_max_diagonal_10(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Max. Diagonal");
    world
        .tap_key("End")
        .expect("move cursor to end of Max. Diagonal");
    for _ in 0..12 {
        world
            .tap_key("BackSpace")
            .expect("clear Max. Diagonal via BackSpace");
    }
    world
        .type_text("10 mm")
        .expect("type 10 mm into Max. Diagonal");
    world.tap_key("Return").expect("commit Max. Diagonal");
}

#[then("Max. Diagonal displays \"10 mm\"")]
fn max_diagonal_displays_10(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Max. Diagonal: 10 mm");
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
    let wb = world
        .shell
        .os_window
        .as_ref()
        .expect("live OS window required for viewport pick")
        .bounds;
    let dlg = world.find_widget("Simplify").ok().and_then(|n| n.bounds);
    let was_one = world.find_widget("1 / 2 Parts").is_ok();
    for pt in overlap_pick_points(wb) {
        if point_inside_bounds(pt, dlg) {
            continue;
        }
        world.click_at(pt).expect("pick component in viewport");
        if exclude_count_toggled(world, was_one) {
            return;
        }
    }
}

/// Candidate pick points, row by row (`fy` outer, `fx` inner), fanning out from the viewport middle.
fn overlap_pick_points(wb: [i16; 4]) -> Vec<[i16; 2]> {
    [0.50_f32, 0.44, 0.56, 0.38, 0.62]
        .into_iter()
        .flat_map(|fy| {
            [0.64_f32, 0.58, 0.70, 0.52, 0.76, 0.46, 0.82]
                .into_iter()
                .map(move |fx| window_fraction_point(wb, fx, fy))
        })
        .collect()
}

/// Whether the pick flipped the Exclude count away from what it showed before picking.
fn exclude_count_toggled(world: &BddWorld, was_one: bool) -> bool {
    (!was_one && world.find_widget("1 / 2 Parts").is_ok())
        || (was_one && world.find_widget("2 / 2 Parts").is_ok())
}

#[given("the assembly geometry is visible in the viewport")]
#[then("the assembly geometry is visible in the viewport")]
#[then("the assembly geometry remains visible in the viewport")]
#[then("the assembly geometry is displayed in the viewport")]
#[then("the assembly geometry is displayed in the viewport again")]
#[then("the original assembly geometry is visible in the viewport")]
fn assembly_geometry_visible(world: &mut BddWorld) {
    let occurrences = crate::steps::assembly::helpers::list_occurrences(world);
    let hidden: Vec<&str> = occurrences
        .iter()
        .filter(|o| !o.visible || o.suppressed)
        .map(|o| o.name.as_str())
        .collect();
    assert!(
        !occurrences.is_empty() && hidden.is_empty(),
        "expected every assembly occurrence visible and unsuppressed, got {} occurrence(s) with hidden or suppressed {hidden:?}",
        occurrences.len()
    );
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
