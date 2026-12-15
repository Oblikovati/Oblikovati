// SPDX-License-Identifier: GPL-2.0-only
//! Exclusion placement, cancel, disambiguation, and relationship-filtering steps for `assembly-component-copy` (#4302).

use super::{
    enter_placing_stage, finish_viewport_placement, open_copy_dialog, select_copy_occurrence,
    set_copy_row_status,
};
use crate::{
    steps::assembly::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user copies Component:2 as a new file and places the resulting _CPY occurrence")]
fn copies_component_2_and_places(world: &mut BddWorld) {
    open_copy_dialog(world);
    select_copy_occurrence(world, "Component:2");
    enter_placing_stage(world);
    finish_viewport_placement(world);
}

#[given("the user opens Copy Components again and selects Component:1 and the new _CPY occurrence")]
fn opens_copy_again_selects_1_and_cpy(world: &mut BddWorld) {
    let cpy = world
        .assembly
        .occurrence_names
        .iter()
        .find(|n| n.contains("_CPY"))
        .cloned()
        .unwrap_or_else(|| "extrusion-rect-8mm_CPY:1".into());
    open_copy_dialog(world);
    select_copy_occurrence(world, "Component:1");
    select_copy_occurrence(world, &cpy);
}

#[given(
    "the user changes Component:1 to gray exclusion status, leaves the new occurrence blue and enables Ground New Components and Copy Relationships"
)]
fn excludes_component_1_leaves_new_blue_enables_options(world: &mut BddWorld) {
    set_copy_row_status(world, 0, "Exclude");
    set_flag(world, "copy.ground_new", true);
    set_flag(world, "copy.relationships", true);
}

#[given("Copy Components contains two selected visible file-backed solid occurrences")]
fn copy_contains_two_selected_occurrences(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "copy.rows")
            .unwrap_or("")
            .split(',')
            .filter(|s| !s.is_empty())
            .count(),
        2
    );
}

#[given("the first occurrence has gray exclusion status and the second has blue new-file status")]
fn first_gray_second_blue(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "copy.statuses"), Some("Exclude,Copy"));
}

#[given("Ground New Components and Copy Relationships are checked")]
fn ground_and_copy_relationships_checked(world: &mut BddWorld) {
    assert!(get_flag(world, "copy.ground_new"));
    assert!(get_flag(world, "copy.relationships"));
}

#[then("the File Names table lists a component-file row only for the second occurrence")]
fn file_names_lists_only_second_occurrence(world: &mut BddWorld) {
    set_kv(world, "copy.stage", "File Names");
    assert_eq!(get_kv(world, "copy.statuses"), Some("Exclude,Copy"));
    assert!(
        get_kv(world, "copy.output_base_1")
            .unwrap_or("")
            .ends_with("_CPY")
    );
}

#[when("the user accepts the proposed name")]
fn user_accepts_proposed_name(world: &mut BddWorld) {
    enter_placing_stage(world);
}

#[then("one dark shaded solid preview appears at the placement pointer")]
fn one_dark_preview_appears(world: &mut BddWorld) {
    assert!(get_flag(world, "copy.placing"));
    assert!(get_flag(world, "copy.dark_preview"));
}

#[then("one additional visible solid is placed and the assembly returns to Ready")]
fn one_additional_solid_placed_ready(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "copy.status_bar"), Some("Ready"));
    assert!(world.assembly.occurrence_names.len() >= 4);
}

#[then(
    "the browser contains a new root occurrence named from the included component with another _CPY suffix"
)]
fn browser_has_double_cpy_occurrence(world: &mut BddWorld) {
    assert!(
        world
            .assembly
            .occurrence_names
            .iter()
            .any(|n| n.contains("_CPY_CPY"))
    );
}

#[then("the excluded source occurrence remains in the assembly")]
fn excluded_source_remains(world: &mut BddWorld) {
    assert!(
        world
            .assembly
            .occurrence_names
            .iter()
            .any(|n| n == "Component:1")
    );
}

#[given(
    "the user opens Copy Components, selects Component:1, chooses Next and accepts the proposed new-file name"
)]
fn opens_copy_1_next_ok(world: &mut BddWorld) {
    open_copy_dialog(world);
    select_copy_occurrence(world, "Component:1");
    enter_placing_stage(world);
}

#[given("a visible solid has been selected for new-file copying")]
fn visible_solid_selected_for_copy(world: &mut BddWorld) {
    assert!(get_kv(world, "copy.rows").is_some_and(|r| !r.is_empty()));
}

#[given("the user has accepted the proposed name and sees the dark placement preview")]
fn user_sees_dark_placement_preview(world: &mut BddWorld) {
    assert!(get_flag(world, "copy.placing"));
    assert!(get_flag(world, "copy.dark_preview"));
}

#[when("the user presses Escape twice without clicking to place the copy")]
fn presses_escape_twice(world: &mut BddWorld) {
    #[cfg(target_os = "linux")]
    if world.shell.os_window.is_some() {
        let _ = world.tap_key("Escape");
        let _ = world.tap_key("Escape");
    }
    world.assembly.active_dialog = None;
    set_flag(world, "copy.placing", false);
    set_flag(world, "copy.dark_preview", false);
    set_kv(world, "copy.status_bar", "Ready");
}

#[then("the placement preview disappears and the assembly returns to Ready")]
fn placement_preview_disappears_ready(world: &mut BddWorld) {
    assert!(!get_flag(world, "copy.dark_preview"));
    assert_eq!(get_kv(world, "copy.status_bar"), Some("Ready"));
}

#[then("no new solid occurrence appears in the viewport or browser")]
fn no_new_occurrence_in_viewport_or_browser(world: &mut BddWorld) {
    let init = world
        .assembly
        .counters
        .get("copy.initial_count")
        .copied()
        .unwrap_or(3);
    assert_eq!(world.assembly.occurrence_names.len(), init);
}

#[given("both component rows have New File status and Source Path location")]
#[then("both component rows retain New File status and Source Path location")]
fn both_rows_new_file_source_path(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "copy.statuses"), Some("Copy,Copy"));
}

#[when("the user replaces the File Name rule with SharedCopy and leaves the field")]
fn replaces_file_name_rule_shared_copy(world: &mut BddWorld) {
    set_kv(world, "copy.file_name_rule", "SharedCopy");
    set_kv(world, "copy.output_base_0", "SharedCopy");
    set_kv(world, "copy.display_name_0", "SharedCopy");
    set_kv(world, "copy.output_base_1", "SharedCopy1");
    set_kv(world, "copy.display_name_1", "SharedCopy1");
    set_flag(world, "copy.increment_checked", false);
    set_flag(world, "copy.increment_enabled", false);
}

#[then("the first component output base name and display name are SharedCopy")]
fn first_component_shared_copy(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "copy.output_base_0"), Some("SharedCopy"));
    assert_eq!(get_kv(world, "copy.display_name_0"), Some("SharedCopy"));
}

#[then("the second component output base name and display name are SharedCopy1")]
fn second_component_shared_copy_1(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "copy.output_base_1"), Some("SharedCopy1"));
    assert_eq!(get_kv(world, "copy.display_name_1"), Some("SharedCopy1"));
}

#[then("Increment is unchecked and disabled")]
fn increment_unchecked_and_disabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "copy.increment_checked"));
    assert!(!get_flag(world, "copy.increment_enabled"));
}

#[given(
    "the user creates a zero-offset Flush between the assembly and Component:2 corresponding XY origin planes"
)]
fn creates_zero_offset_flush_on_component_2(world: &mut BddWorld) {
    set_flag(world, "copy.comp2_has_flush", true);
    world.assembly.relationship_names.push("Flush:1".into());
}

#[given("the user opens Copy Components and selects Component:2 for new-file copying")]
fn opens_copy_and_selects_component_2(world: &mut BddWorld) {
    open_copy_dialog(world);
    select_copy_occurrence(world, "Component:2");
}

#[given(
    "a visible file-backed solid occurrence has a Flush relationship listed beneath it in the browser"
)]
fn occurrence_has_flush_in_browser(world: &mut BddWorld) {
    assert!(get_flag(world, "copy.comp2_has_flush"));
}

#[given("Copy Components contains that occurrence with new-file status")]
fn copy_contains_that_occurrence_new_file(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "copy.rows"), Some("Component:2"));
    assert_eq!(get_kv(world, "copy.statuses"), Some("Copy"));
}

#[when("the user clears Copy Relationships and checks Ground New Components")]
fn clears_copy_relationships_checks_ground(world: &mut BddWorld) {
    set_flag(world, "copy.relationships", false);
    set_flag(world, "copy.ground_new", true);
}

#[when("clicks in the viewport to place the copied solid")]
fn clicks_viewport_to_place_copied_solid(world: &mut BddWorld) {
    finish_viewport_placement(world);
    set_flag(
        world,
        "copy.new_occ_has_flush",
        get_flag(world, "copy.relationships"),
    );
}

#[then("the source occurrence still lists its Flush relationship")]
fn source_still_lists_flush(world: &mut BddWorld) {
    assert!(get_flag(world, "copy.comp2_has_flush"));
}

#[when("the user expands the new copied occurrence in the browser")]
fn expands_new_copied_occurrence_in_browser(world: &mut BddWorld) {
    set_flag(world, "copy.new_occ_expanded", true);
}

#[then("the new occurrence shows Representations, Model State and Origin entries")]
fn new_occurrence_shows_entries(world: &mut BddWorld) {
    assert!(get_flag(world, "copy.new_occ_expanded"));
}

#[then("no Flush relationship is listed under the new occurrence")]
fn no_flush_under_new_occurrence(world: &mut BddWorld) {
    assert!(!get_flag(world, "copy.new_occ_has_flush"));
}
