// SPDX-License-Identifier: GPL-2.0-only
//! Preset, section-inspection, size-exclusion, manual viewport picking, and status bar steps.
use super::super::*;
use super::{
    click_simplify_control, expand_section, find_run_in_simplify_scrolling, settle,
    simplify_panel_text, try_run_in_simplify, visible_assembly_pixels,
};
use cucumber::{given, then, when};

#[then(
    "the selected preset is \"Remove moderate detail (medium sized parts and all listed features)\""
)]
fn selected_preset_moderate(world: &mut ApplicationWorld) {
    let text = simplify_panel_text(world);
    assert!(
        text.contains("Removemoderatedetail"),
        "expected Moderate Detail preset selected, saw {text}"
    );
}

#[then("the selected preset is \"Remove the least detail (small parts and features)\"")]
fn selected_preset_least(world: &mut ApplicationWorld) {
    let text = simplify_panel_text(world);
    assert!(
        text.contains("Removetheleastdetail"),
        "expected Least Detail preset selected, saw {text}"
    );
}

#[then("the selected preset is \"No Preset\"")]
fn selected_preset_none(world: &mut ApplicationWorld) {
    let text = simplify_panel_text(world);
    assert!(
        text.contains("NoPreset"),
        "expected No Preset selected, saw {text}"
    );
}

#[then("the selected preset is \"Remove the most detail (replace all parts with envelopes)\"")]
fn selected_preset_most(world: &mut ApplicationWorld) {
    let text = simplify_panel_text(world);
    assert!(
        text.contains("Removethemostdetail"),
        "expected Most Detail preset selected, saw {text}"
    );
}

#[then("the selected preset is \"No Simplification\"")]
fn selected_preset_no_simplification(world: &mut ApplicationWorld) {
    let text = simplify_panel_text(world);
    assert!(
        text.contains("NoSimplification"),
        "expected No Simplification preset selected, saw {text}"
    );
}

#[then("the list offers No Preset")]
fn list_offers_no_preset(world: &mut ApplicationWorld) {
    world.expect_text("No Preset");
}

#[then(
    "the list offers Remove the least detail, Remove moderate detail, Remove the most detail, and No Simplification presets"
)]
fn list_offers_all_presets(world: &mut ApplicationWorld) {
    for label in [
        "Remove the least detail (small parts and features)",
        "Remove moderate detail (medium sized parts and all listed features)",
        "Remove the most detail (replace all parts with envelopes)",
        "No Simplification",
    ] {
        world.expect_text(label);
    }
    world.escape();
    settle(world);
}

#[then("the preset list offers \"Remove the least detail (small parts and features)\"")]
fn preset_list_offers_least(world: &mut ApplicationWorld) {
    world.expect_text("Remove the least detail (small parts and features)");
}

#[when("the user expands Input")]
fn expand_input(world: &mut ApplicationWorld) {
    expand_section(world, "Input");
}

#[then("Model State, View and Position selectors are shown")]
fn input_selectors_shown(world: &mut ApplicationWorld) {
    for label in ["Model State", "View", "Position"] {
        let _ = find_run_in_simplify_scrolling(world, label);
    }
}

#[when("the user expands Replace with Envelopes")]
#[when("the user expands Replace with Envelopes if it is collapsed")]
fn expand_envelopes(world: &mut ApplicationWorld) {
    expand_section(world, "Replace with Envelopes");
}

#[then("the panel shows a Replace control with multiple icon choices")]
fn replace_control_shown(world: &mut ApplicationWorld) {
    for label in ["Replace", "None", "All", "Top", "Parts"] {
        let _ = find_run_in_simplify_scrolling(world, label);
    }
}

#[when("the user expands Exclude Components")]
#[when("the user expands Exclude Components if it is collapsed")]
fn expand_exclude_components(world: &mut ApplicationWorld) {
    expand_section(world, "Exclude Components");
}

#[then("the panel shows an Exclude parts by size checkbox and a Select Parts control")]
fn exclude_controls_shown(world: &mut ApplicationWorld) {
    let _ = find_run_in_simplify_scrolling(world, "Exclude parts by size");
    let _ = find_run_in_simplify_scrolling(world, "Select Parts");
}

#[when("the user expands Advanced Properties")]
fn expand_advanced(world: &mut ApplicationWorld) {
    expand_section(world, "Advanced Properties");
}

#[then("Break link, Suppress link and Rename are unchecked")]
fn advanced_unchecked(world: &mut ApplicationWorld) {
    for label in ["Break link", "Suppress link", "Rename"] {
        let _ = find_run_in_simplify_scrolling(world, label);
        assert!(!world.checked(label), "expected {label:?} unchecked");
    }
}

#[then(
    "Fill internal voids, Remove internal parts and Use color override from source component are checked"
)]
fn advanced_checked(world: &mut ApplicationWorld) {
    for label in [
        "Fill internal voids",
        "Remove internal parts",
        "Use color override from source component",
    ] {
        let _ = find_run_in_simplify_scrolling(world, label);
        assert!(world.checked(label), "expected {label:?} checked");
    }
}

#[then("Make independent bodies on failed Boolean is unavailable")]
fn independent_bodies_unavailable(world: &mut ApplicationWorld) {
    let label = "Make independent bodies on failed Boolean";
    let _ = find_run_in_simplify_scrolling(world, label);
    assert!(
        !world.run_is_enabled(label),
        "expected {label:?} to be disabled"
    );
}

#[then("Exclude parts by size is unchecked")]
fn exclude_by_size_unchecked(world: &mut ApplicationWorld) {
    expand_section(world, "Exclude Components");
    let _ = find_run_in_simplify_scrolling(world, "Exclude parts by size");
    assert!(!world.checked("Exclude parts by size"));
}

#[then("Exclude parts by size is checked")]
fn exclude_by_size_checked(world: &mut ApplicationWorld) {
    expand_section(world, "Exclude Components");
    let _ = find_run_in_simplify_scrolling(world, "Exclude parts by size");
    assert!(world.checked("Exclude parts by size"));
}

#[then("the Exclude control offers Select Parts")]
#[then("the Exclude control offers \"Select Parts\"")]
fn exclude_offers_select_parts(world: &mut ApplicationWorld) {
    expand_section(world, "Exclude Components");
    let _ = find_run_in_simplify_scrolling(world, "Select Parts");
}

#[then("the Exclude control offers \"Select Components\"")]
fn exclude_offers_select_components(world: &mut ApplicationWorld) {
    expand_section(world, "Exclude Components");
    let _ = find_run_in_simplify_scrolling(world, "Select Components");
}

#[when("the user selects Exclude parts by size")]
fn user_selects_exclude_by_size(world: &mut ApplicationWorld) {
    expand_section(world, "Exclude Components");
    if !world.checked("Exclude parts by size") {
        click_simplify_control(world, "Exclude parts by size");
    }
    assert!(world.checked("Exclude parts by size"));
}

#[when("the user clears Exclude parts by size")]
fn user_clears_exclude_by_size(world: &mut ApplicationWorld) {
    expand_section(world, "Exclude Components");
    if world.checked("Exclude parts by size") {
        click_simplify_control(world, "Exclude parts by size");
    }
    assert!(!world.checked("Exclude parts by size"));
}

#[then("a Max. Diagonal field is displayed")]
fn max_diagonal_displayed(world: &mut ApplicationWorld) {
    let _ = find_run_in_simplify_scrolling(world, "Max. Diagonal");
}

#[then("the Max. Diagonal field is not displayed")]
fn max_diagonal_not_displayed(world: &mut ApplicationWorld) {
    assert!(try_run_in_simplify(world, "Max. Diagonal").is_none());
}

#[then("Max. Diagonal shows \"200 mm\"")]
fn max_diagonal_200(world: &mut ApplicationWorld) {
    expand_section(world, "Exclude Components");
    let _ = find_run_in_simplify_scrolling(world, "Max. Diagonal");
    let text = simplify_panel_text(world);
    assert!(
        text.contains("200mm"),
        "expected Max. Diagonal 200 mm, saw {text}"
    );
}

#[then("Max. Diagonal shows \"400 mm\"")]
fn max_diagonal_400(world: &mut ApplicationWorld) {
    expand_section(world, "Exclude Components");
    let _ = find_run_in_simplify_scrolling(world, "Max. Diagonal");
    let text = simplify_panel_text(world);
    assert!(
        text.contains("400mm"),
        "expected Max. Diagonal 400 mm, saw {text}"
    );
}

#[when("the user sets Max. Diagonal to \"10 mm\"")]
fn set_max_diagonal_10(world: &mut ApplicationWorld) {
    use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportPhysicalKey};
    expand_section(world, "Exclude Components");
    let label = find_run_in_simplify_scrolling(world, "Max. Diagonal");
    let input_pos = diagnostics::pointer_pixels([label.minimum[0] + 150.0, label.center()[1]]);
    world.click(input_pos);
    world.key(ViewportPhysicalKey::End, false);
    for _ in 0..16 {
        world.key(ViewportPhysicalKey::Backspace, false);
    }
    let chars: Vec<_> = "10 mm"
        .chars()
        .map(|ch| ViewportEvent::Input(ViewportInput::Text(ch)))
        .collect();
    world.pump(chars);
    world.key(ViewportPhysicalKey::Enter, false);
    settle(world);
}

#[then("Max. Diagonal displays \"10 mm\"")]
fn max_diagonal_displays_10(world: &mut ApplicationWorld) {
    let _ = find_run_in_simplify_scrolling(world, "Max. Diagonal");
    let text = simplify_panel_text(world);
    assert!(
        text.contains("10mm"),
        "expected Max. Diagonal 10 mm, saw {text}"
    );
}

#[then("the Exclude control shows \"2 / 2 Parts\"")]
#[then("the Exclude Parts control shows \"2 / 2 Parts\"")]
fn exclude_shows_2_of_2(world: &mut ApplicationWorld) {
    expand_section(world, "Exclude Components");
    let _ = find_run_in_simplify_scrolling(world, "2 / 2 Parts");
}

#[then("the Exclude control shows \"1 / 2 Parts\"")]
fn exclude_shows_1_of_2(world: &mut ApplicationWorld) {
    expand_section(world, "Exclude Components");
    let _ = find_run_in_simplify_scrolling(world, "1 / 2 Parts");
}

#[when("the user activates the leftmost selection button below Select Parts")]
fn activate_leftmost_selection_button(world: &mut ApplicationWorld) {
    expand_section(world, "Exclude Components");
    click_simplify_control(world, "Exclude Parts");
}

#[when("the user picks the overlapping component in the viewport")]
#[when("the user picks the same viewport location again")]
fn pick_overlapping_component_in_viewport(world: &mut ApplicationWorld) {
    let capture = capture_framebuffer(&mut world.app().window.native);
    let (low, high) =
        solid_visibility::visible_fixture_bounds(&capture, &diagnostics::window_occlusions())
            .expect("expected visible assembly component in viewport to pick");
    let center = [
        ((low[0] + high[0]) / 2) as i32,
        ((low[1] + high[1]) / 2) as i32,
    ];
    world.click(center);
    settle(world);
}

#[given("the assembly geometry is visible in the viewport")]
#[then("the assembly geometry is visible in the viewport")]
#[then("the assembly geometry remains visible in the viewport")]
#[then("the assembly geometry is displayed in the viewport")]
#[then("the assembly geometry is displayed in the viewport again")]
#[then("the original assembly geometry is visible in the viewport")]
fn assembly_geometry_visible(world: &mut ApplicationWorld) {
    let pixels = visible_assembly_pixels(world);
    assert!(
        pixels > 100,
        "expected visible assembly geometry in viewport, saw {pixels} pixels"
    );
}

#[then("the assembly geometry is no longer displayed in the viewport")]
#[then("the assembly geometry is not displayed in the viewport")]
fn assembly_geometry_not_displayed(world: &mut ApplicationWorld) {
    let pixels = visible_assembly_pixels(world);
    assert_eq!(
        pixels, 0,
        "expected assembly geometry not displayed in viewport, saw {pixels} pixels"
    );
}

#[then("the status bar shows \"Select parts to exclude\"")]
fn status_bar_select_parts(world: &mut ApplicationWorld) {
    let text = world::squeezed(&world.window_text("##status-bar"));
    assert!(
        text.contains("Selectpartstoexclude"),
        "expected status bar 'Select parts to exclude', saw {text:?}"
    );
}

#[then("the status bar shows \"Ready\"")]
fn status_bar_ready(world: &mut ApplicationWorld) {
    let text = world::squeezed(&world.window_text("##status-bar"));
    assert!(
        text.contains("Ready"),
        "expected status bar 'Ready', saw {text:?}"
    );
}

#[then("the status bar shows \"Select parts to exclude. 2 parts excluded. 0 included.\"")]
fn status_bar_two_excluded(world: &mut ApplicationWorld) {
    let text = world::squeezed(&world.window_text("##status-bar"));
    assert!(
        text.contains(&world::squeezed(
            "Select parts to exclude. 2 parts excluded. 0 included."
        )),
        "expected status bar count summary, saw {text:?}"
    );
}
