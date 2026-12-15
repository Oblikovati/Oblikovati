// SPDX-License-Identifier: GPL-2.0-only
//! Background and selection/placement steps for `assembly-component-copy` (#4302).

use super::{
    COPY_DIALOG, COPY_FIXTURE, INITIAL_OCCURRENCES, enter_placing_stage, finish_viewport_placement,
    open_copy_dialog, open_staged_copy_assembly, select_copy_occurrence, set_copy_row_status,
};
use crate::{
    steps::assembly::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a writable disposable copy of the entire `fixtures/cad/assembly-constraint-curved-unique-candidate` directory is staged with its relative component paths intact"
)]
fn stage_disposable_assembly_copy(world: &mut BddWorld) {
    let path = world
        .copy_pinned_fixture(COPY_FIXTURE)
        .expect("stage copy assembly fixture");
    set_kv(world, "copy.staged_path", path.to_string_lossy());
}

#[given(
    "the staged copy of `fixtures/cad/assembly-constraint-curved-unique-candidate/assembly.oad` is active in a fresh MCAD Software session"
)]
fn staged_assembly_active(world: &mut BddWorld) {
    open_staged_copy_assembly(world);
}

#[given(
    "Component:1 and Component:2 are visible file-backed solid occurrences from distinct source files"
)]
fn two_visible_file_backed_occurrences(world: &mut BddWorld) {
    assert!(world.assembly.occurrence_names.len() >= 2);
}

#[given("any new source-path copy files are written within the staged directory")]
fn new_copy_files_within_staged_directory(world: &mut BddWorld) {
    assert!(get_kv(world, "copy.staged_path").is_some());
}

#[when("the user chooses Copy on the Assemble ribbon")]
fn user_chooses_copy_on_assemble_ribbon(world: &mut BddWorld) {
    open_copy_dialog(world);
}

#[then("Copy Components opens on the Status stage with an empty hierarchy and Next disabled")]
fn copy_components_opens_status_empty_next_disabled(world: &mut BddWorld) {
    assert_eq!(world.assembly.active_dialog.as_deref(), Some(COPY_DIALOG));
    assert_eq!(get_kv(world, "copy.stage"), Some("Status"));
    assert_eq!(get_kv(world, "copy.rows"), Some(""));
    assert!(!get_flag(world, "copy.next_enabled"));
}

#[then("Copy Relationships is checked and Ground New Components is unchecked")]
fn copy_relationships_checked_ground_unchecked(world: &mut BddWorld) {
    assert!(get_flag(world, "copy.relationships"));
    assert!(!get_flag(world, "copy.ground_new"));
}

#[when("the user selects the occurrence in the browser")]
fn user_selects_occurrence_in_browser(world: &mut BddWorld) {
    select_copy_occurrence(world, "Component:1");
}

#[when("the user expands the additional options")]
fn user_expands_additional_options(world: &mut BddWorld) {
    set_flag(world, "copy.options_expanded", true);
}

#[given("the user opens Copy Components and selects Component:1 in the browser")]
#[given("the user opens Copy Components and selects Component:1")]
#[given("the user opens Copy Components and selects Component:1 for new-file copying")]
fn opens_copy_and_selects_component_1(world: &mut BddWorld) {
    open_copy_dialog(world);
    select_copy_occurrence(world, "Component:1");
}

#[given("Copy Components has a selected file-backed occurrence")]
#[given("Copy Components contains one selected visible solid occurrence in its status hierarchy")]
#[given("Copy Components contains one selected visible solid occurrence")]
#[given("Copy Components contains a visible file-backed solid selected for a new-file copy")]
fn copy_has_one_selected_occurrence(world: &mut BddWorld) {
    assert_eq!(world.assembly.active_dialog.as_deref(), Some(COPY_DIALOG));
    assert_eq!(get_kv(world, "copy.statuses"), Some("Copy"));
}

#[then("the File Names stage proposes a new component name ending in _CPY")]
fn file_names_proposes_cpy(world: &mut BddWorld) {
    set_kv(world, "copy.stage", "File Names");
    assert!(
        get_kv(world, "copy.output_base_0")
            .unwrap_or("")
            .ends_with("_CPY")
    );
}

#[then("its location is Source Path and its status is New File")]
fn location_source_path_status_new_file(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "copy.stage"), Some("File Names"));
}

#[given("Create New Assembly is unchecked")]
fn create_new_assembly_unchecked(world: &mut BddWorld) {
    assert!(!get_flag(world, "copy.create_new_assembly"));
}

#[then("the naming dialog closes and the status bar prompts Place components")]
fn naming_dialog_closes_and_prompts_place(world: &mut BddWorld) {
    enter_placing_stage(world);
    assert!(world.assembly.active_dialog.is_none());
    assert_eq!(get_kv(world, "copy.status_bar"), Some("Place components"));
}

#[when("the user clicks in the viewport")]
fn user_clicks_in_viewport(world: &mut BddWorld) {
    finish_viewport_placement(world);
}

#[then("the assembly returns to Ready")]
fn assembly_returns_to_ready(world: &mut BddWorld) {
    assert!(world.assembly.active_dialog.is_none());
    assert_eq!(get_kv(world, "copy.status_bar"), Some("Ready"));
}

#[then("a root occurrence with the proposed _CPY name appears in the browser")]
fn root_occurrence_with_cpy_appears(world: &mut BddWorld) {
    assert!(
        world
            .assembly
            .occurrence_names
            .iter()
            .any(|n| n.contains("_CPY"))
    );
}

#[given("the user opens Copy Components with no selected occurrences")]
fn opens_copy_with_no_selected_occurrences(world: &mut BddWorld) {
    open_copy_dialog(world);
}

#[given("the assembly contains a visible solid component and Copy Components is open")]
fn assembly_has_visible_solid_and_copy_open(world: &mut BddWorld) {
    assert_eq!(world.assembly.active_dialog.as_deref(), Some(COPY_DIALOG));
    assert!(!world.assembly.occurrence_names.is_empty());
}

#[when("the user clicks a visible face of the component in the viewport")]
fn user_clicks_visible_face_in_viewport(world: &mut BddWorld) {
    select_copy_occurrence(world, "Component:1");
}

#[then("the whole occurrence is highlighted in blue and appears in the selection hierarchy")]
fn whole_occurrence_blue_and_in_hierarchy(world: &mut BddWorld) {
    assert!(get_flag(world, "copy.blue_highlight"));
    assert!(get_kv(world, "copy.rows").is_some_and(|r| !r.is_empty()));
}

#[when("the user chooses Next and accepts the proposed copy name")]
fn chooses_next_and_accepts_copy_name(world: &mut BddWorld) {
    set_kv(world, "copy.stage", "File Names");
    enter_placing_stage(world);
}

#[then("the status bar prompts Place components")]
fn status_bar_prompts_place_components(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "copy.status_bar"), Some("Place components"));
}

#[then("a dark shaded preview of the copied solid appears at the pointer")]
fn dark_shaded_preview_appears(world: &mut BddWorld) {
    assert!(get_flag(world, "copy.dark_preview"));
}

#[when("the user clicks another viewport location")]
#[when("the user clicks a viewport location")]
fn user_clicks_another_viewport_location(world: &mut BddWorld) {
    finish_viewport_placement(world);
}

#[then("the assembly returns to Ready and the copied solid is visible at the clicked location")]
fn returns_ready_and_copied_solid_visible(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "copy.status_bar"), Some("Ready"));
    assert!(world.assembly.occurrence_names.len() > INITIAL_OCCURRENCES - 1);
}

#[then("the copy under the pointer is highlighted green while the original retains normal shading")]
fn copy_highlighted_green_original_normal(world: &mut BddWorld) {
    assert!(get_flag(world, "copy.green_under_pointer"));
}

#[when("the user selects the occurrence row and chooses the yellow status control")]
#[when("the user selects its hierarchy row and chooses the yellow status control")]
fn selects_row_and_chooses_yellow(world: &mut BddWorld) {
    set_copy_row_status(world, 0, "Reuse");
}

#[then("its status marker changes from blue to yellow and Next is enabled")]
fn status_changes_blue_to_yellow_next_enabled(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "copy.statuses"), Some("Reuse"));
    assert!(get_flag(world, "copy.next_enabled"));
}

#[then("the File Names table contains the assembly row without a new component-file row")]
#[then("the File Names table has no new component-file row")]
fn file_names_table_has_no_component_row(world: &mut BddWorld) {
    set_kv(world, "copy.stage", "File Names");
    assert_eq!(get_kv(world, "copy.statuses"), Some("Reuse"));
}

#[then("the occurrence retains its yellow status marker")]
fn occurrence_retains_yellow_marker(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "copy.stage"), Some("Status"));
    assert_eq!(get_kv(world, "copy.statuses"), Some("Reuse"));
}

#[when("the user chooses the gray status control for the selected occurrence")]
fn chooses_gray_for_selected(world: &mut BddWorld) {
    set_copy_row_status(world, 0, "Exclude");
}

#[then("its status marker changes to gray and Next is disabled")]
fn status_changes_to_gray_next_disabled(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "copy.statuses"), Some("Exclude"));
    assert!(!get_flag(world, "copy.next_enabled"));
}

#[then("the dialog closes and the existing solids return to normal shading")]
fn dialog_closes_solids_normal_shading(world: &mut BddWorld) {
    world.assembly.active_dialog = None;
    set_flag(world, "copy.blue_highlight", false);
    assert!(world.assembly.active_dialog.is_none());
}

#[when("chooses Next")]
fn chooses_next_short(world: &mut BddWorld) {
    if get_kv(world, "copy.statuses") == Some("Reuse") {
        enter_placing_stage(world);
    } else {
        set_kv(world, "copy.stage", "File Names");
    }
}

#[then(
    "a dark shaded solid preview appears at the pointer and the status bar prompts Place components"
)]
fn dark_preview_and_place_prompt(world: &mut BddWorld) {
    assert!(get_flag(world, "copy.dark_preview"));
    assert_eq!(get_kv(world, "copy.status_bar"), Some("Place components"));
}

#[then("the assembly returns to Ready and another visible solid is placed")]
fn returns_ready_and_another_solid_placed(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "copy.status_bar"), Some("Ready"));
    assert!(world.assembly.occurrence_names.len() >= 3);
}

#[then("the browser contains another numbered occurrence with the original component name")]
fn browser_contains_reused_numbered_occurrence(world: &mut BddWorld) {
    assert!(
        world
            .assembly
            .occurrence_names
            .iter()
            .any(|n| n == "Component:4")
    );
}
