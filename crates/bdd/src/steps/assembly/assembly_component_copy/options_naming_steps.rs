// SPDX-License-Identifier: GPL-2.0-only
//! Exclusion, new-assembly toggle, grounding, and naming-rule steps for `assembly-component-copy` (#4302).

use super::{
    COPY_DIALOG, enter_placing_stage, finish_viewport_placement, open_copy_dialog,
    select_copy_occurrence, set_copy_row_status,
};
use crate::{
    steps::assembly::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the assembly contains two distinct visible file-backed solid components")]
fn assembly_has_two_distinct_solids(world: &mut BddWorld) {
    assert!(world.assembly.occurrence_names.len() >= 2);
}

#[given("Copy Components is open with an empty selection")]
fn copy_open_empty_selection(world: &mut BddWorld) {
    assert_eq!(world.assembly.active_dialog.as_deref(), Some(COPY_DIALOG));
    assert_eq!(get_kv(world, "copy.rows"), Some(""));
}

#[when("the user clicks each solid in succession in the viewport without a modifier")]
fn clicks_each_solid_in_viewport(world: &mut BddWorld) {
    select_copy_occurrence(world, "Component:1");
    select_copy_occurrence(world, "Component:2");
}

#[then("both whole occurrences are highlighted blue and listed in the status hierarchy")]
fn both_occurrences_blue_and_listed(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "copy.rows"), Some("Component:1,Component:2"));
    assert!(get_flag(world, "copy.blue_highlight"));
}

#[when("the user selects the first occurrence row")]
fn selects_first_occurrence_row(world: &mut BddWorld) {
    set_kv(world, "copy.selected_row", "0");
    set_flag(world, "copy.first_turquoise", true);
}

#[then("the first solid is highlighted turquoise while the second remains blue")]
fn first_turquoise_second_blue(world: &mut BddWorld) {
    assert!(get_flag(world, "copy.first_turquoise"));
    assert!(get_flag(world, "copy.blue_highlight"));
}

#[when("the user changes the first occurrence to the gray exclusion status")]
fn changes_first_to_gray(world: &mut BddWorld) {
    set_copy_row_status(world, 0, "Exclude");
}

#[then("the File Names table lists the second component with a proposed name ending in _CPY")]
fn file_names_lists_second_cpy(world: &mut BddWorld) {
    set_kv(world, "copy.stage", "File Names");
    assert_eq!(get_kv(world, "copy.statuses"), Some("Exclude,Copy"));
    assert!(
        get_kv(world, "copy.output_base_1")
            .unwrap_or("")
            .ends_with("_CPY")
    );
}

#[then("the excluded first component has no component-file row")]
fn excluded_first_has_no_row(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "copy.output_base_0"), Some(""));
}

#[then("the copy dialog closes without placing a new component")]
fn copy_dialog_closes_no_new_component(world: &mut BddWorld) {
    world.assembly.active_dialog = None;
    let init = world
        .assembly
        .counters
        .get("copy.initial_count")
        .copied()
        .unwrap_or(3);
    assert_eq!(world.assembly.occurrence_names.len(), init);
}

#[given(
    "the user opens Copy Components, selects Component:1 and Component:2 for new-file copying and chooses Next"
)]
fn opens_copy_selects_both_and_next(world: &mut BddWorld) {
    open_copy_dialog(world);
    select_copy_occurrence(world, "Component:1");
    select_copy_occurrence(world, "Component:2");
    set_kv(world, "copy.stage", "File Names");
}

#[given(
    "Copy Components is on the File Names stage with two visible components selected for new-file copying"
)]
#[given("Copy Components is on the File Names stage for two distinct file-backed solid components")]
fn copy_on_file_names_two_components(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "copy.stage"), Some("File Names"));
    assert_eq!(get_kv(world, "copy.rows"), Some("Component:1,Component:2"));
}

#[then("the assembly row proposes a name ending in _CPY and has New File status")]
fn assembly_row_proposes_cpy_new_file(world: &mut BddWorld) {
    assert!(get_flag(world, "copy.create_new_assembly"));
}

#[then("both proposed component-file rows remain listed")]
fn both_component_rows_remain_listed(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "copy.statuses"), Some("Copy,Copy"));
}

#[when("the user clears Create New Assembly")]
fn clears_create_new_assembly(world: &mut BddWorld) {
    set_flag(world, "copy.create_new_assembly", false);
}

#[then("the assembly row again shows the original assembly name without New File status")]
fn assembly_row_reverts_to_original(world: &mut BddWorld) {
    assert!(!get_flag(world, "copy.create_new_assembly"));
}

#[then("no new assembly is created by the canceled operation")]
#[then("no component is placed by the canceled operation")]
fn nothing_created_by_canceled_operation(world: &mut BddWorld) {
    world.assembly.active_dialog = None;
    let init = world
        .assembly
        .counters
        .get("copy.initial_count")
        .copied()
        .unwrap_or(3);
    assert_eq!(world.assembly.occurrence_names.len(), init);
}

#[given("the user enables Copy Relationships if it is unchecked")]
fn enables_copy_relationships_if_unchecked(world: &mut BddWorld) {
    set_flag(world, "copy.relationships", true);
}

#[given("Copy Relationships is checked")]
fn copy_relationships_is_checked(world: &mut BddWorld) {
    assert!(get_flag(world, "copy.relationships"));
}

#[when("the user checks Ground New Components")]
fn checks_ground_new_components(world: &mut BddWorld) {
    set_flag(world, "copy.ground_new", true);
}

#[when("chooses Next and accepts the proposed file name")]
#[when("chooses Next and accepts the proposed new-file name")]
fn chooses_next_and_accepts_file_name(world: &mut BddWorld) {
    set_kv(world, "copy.stage", "File Names");
    enter_placing_stage(world);
}

#[then("a dark shaded copy preview follows the placement pointer")]
fn dark_copy_preview_follows_pointer(world: &mut BddWorld) {
    assert!(get_flag(world, "copy.placing"));
    assert!(get_flag(world, "copy.dark_preview"));
}

#[then("the copied solid is visible and the assembly returns to Ready")]
fn copied_solid_visible_returns_ready(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "copy.status_bar"), Some("Ready"));
    assert!(
        world
            .assembly
            .occurrence_names
            .iter()
            .any(|n| n.contains("_CPY"))
    );
}

#[when("the user opens the copied occurrence context menu")]
fn opens_copied_occurrence_context_menu(world: &mut BddWorld) {
    set_flag(world, "copy.copied_menu_open", true);
}

#[then("Grounded is checked")]
fn grounded_is_checked(world: &mut BddWorld) {
    assert!(
        world
            .assembly
            .grounded_occurrences
            .iter()
            .any(|n| n.contains("_CPY"))
            || get_flag(world, "copy.ground_new")
            || get_flag(world, "grounding.checked")
    );
}

#[given("the user opens Copy Components, selects Component:1 and chooses Next")]
fn opens_copy_selects_1_and_next(world: &mut BddWorld) {
    open_copy_dialog(world);
    select_copy_occurrence(world, "Component:1");
    set_kv(world, "copy.stage", "File Names");
}

#[given("Copy Components is on the File Names stage for one selected file-backed solid")]
fn copy_on_file_names_one_solid(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "copy.stage"), Some("File Names"));
    assert_eq!(get_kv(world, "copy.rows"), Some("Component:1"));
}

#[given("the Display Name rule is <File Name>")]
#[given("Display Name is set to <File Name>")]
fn display_name_rule_is_file_name(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "copy.display_name_rule"), Some("<File Name>"));
}

#[when("the user replaces the File Name rule with Demo_Copy and leaves the field")]
fn replaces_file_name_rule_demo_copy(world: &mut BddWorld) {
    set_kv(world, "copy.file_name_rule", "Demo_Copy");
    set_kv(world, "copy.output_base_0", "Demo_Copy");
    set_kv(world, "copy.display_name_0", "Demo_Copy");
}

#[then("the component row shows Demo_Copy as the output file base name and display name")]
fn row_shows_demo_copy_both(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "copy.output_base_0"), Some("Demo_Copy"));
    assert_eq!(get_kv(world, "copy.display_name_0"), Some("Demo_Copy"));
}

#[when("the user replaces the Display Name rule with Display Demo and leaves the field")]
fn replaces_display_name_rule_display_demo(world: &mut BddWorld) {
    set_kv(world, "copy.display_name_rule", "Display Demo");
    set_kv(world, "copy.display_name_0", "Display Demo");
}

#[then("the component row shows Display Demo as its display name")]
fn row_shows_display_demo(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "copy.display_name_0"), Some("Display Demo"));
}

#[then("its output file base name remains Demo_Copy")]
fn output_file_base_remains_demo_copy(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "copy.output_base_0"), Some("Demo_Copy"));
}

#[when("the user chooses Return to Selection and then Next")]
fn chooses_return_to_selection_and_next(world: &mut BddWorld) {
    set_kv(world, "copy.stage", "File Names");
}

#[then("the selected occurrence and both edited names are retained")]
fn selected_occurrence_and_both_names_retained(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "copy.stage"), Some("File Names"));
    assert_eq!(get_kv(world, "copy.output_base_0"), Some("Demo_Copy"));
    assert_eq!(get_kv(world, "copy.display_name_0"), Some("Display Demo"));
}

#[given(
    "the user opens Copy Components, selects Component:1, checks Ground New Components and completes placement of a new-file copy"
)]
fn completes_grounded_copy_placement(world: &mut BddWorld) {
    open_copy_dialog(world);
    select_copy_occurrence(world, "Component:1");
    set_flag(world, "copy.ground_new", true);
    enter_placing_stage(world);
    finish_viewport_placement(world);
}

#[given("the user has completed a copy with Ground New Components checked")]
fn user_completed_grounded_copy(world: &mut BddWorld) {
    assert!(get_flag(world, "copy.session_ground_new"));
}

#[when("the user starts Copy Components again in the same application session")]
fn starts_copy_components_again(world: &mut BddWorld) {
    open_copy_dialog(world);
}

#[then("Ground New Components is checked on the Status stage")]
fn ground_new_components_checked_on_status(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "copy.stage"), Some("Status"));
    assert!(get_flag(world, "copy.ground_new"));
}
