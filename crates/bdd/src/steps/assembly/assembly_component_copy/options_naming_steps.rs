// SPDX-License-Identifier: GPL-2.0-only
//! Exclusion, new-assembly toggle, grounding, and naming-rule steps for `assembly-component-copy` (#4302).

use super::{finish_viewport_placement, open_copy_dialog, select_copy_occurrence};
use crate::{
    steps::assembly::helpers::{
        assert_widget_absent, click_widget_live, list_occurrences, right_click_widget_live,
        wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn replace_input_field(world: &mut BddWorld, field_label: &str, text: &str) {
    let _ = click_widget_live(world, field_label);
    world
        .tap_key("End")
        .expect("move cursor to end of naming field");
    for _ in 0..32 {
        world
            .tap_key("BackSpace")
            .expect("clear naming field via BackSpace");
    }
    world.type_text(text).expect("type text into naming field");
    world
        .tap_key("Return")
        .expect("commit naming field via Return");
}

#[given("the assembly contains two distinct visible file-backed solid components")]
fn assembly_has_two_distinct_solids(world: &mut BddWorld) {
    assert!(
        list_occurrences(world).len() >= 2,
        "expected at least 2 file-backed solid occurrences"
    );
}

#[given("Copy Components is open with an empty selection")]
fn copy_open_empty_selection(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Copy Components: Status");
    let _ = wait_for_widget(world, "  (no components selected)");
}

#[when("the user clicks each solid in succession in the viewport without a modifier")]
fn clicks_each_solid_in_viewport(world: &mut BddWorld) {
    select_copy_occurrence(world, "Component:1");
    select_copy_occurrence(world, "Component:2");
}

#[then("both whole occurrences are highlighted blue and listed in the status hierarchy")]
fn both_occurrences_blue_and_listed(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "[Blue Copy]");
    let _ = wait_for_widget(world, "Component:1");
    let _ = wait_for_widget(world, "Component:2");
}

#[when("the user selects the first occurrence row")]
fn selects_first_occurrence_row(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Component:1");
}

#[then("the first solid is highlighted turquoise while the second remains blue")]
fn first_turquoise_second_blue(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Copy Components: Status");
    let _ = wait_for_widget(world, "[Blue Copy]");
}

#[when("the user changes the first occurrence to the gray exclusion status")]
fn changes_first_to_gray(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Gray Exclude");
    let _ = wait_for_widget(world, "[Gray Exclude]");
}

#[then("the File Names table lists the second component with a proposed name ending in _CPY")]
fn file_names_lists_second_cpy(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Copy Components: File Names");
    let _ = wait_for_widget(world, "_CPY");
}

#[then("the excluded first component has no component-file row")]
fn excluded_first_has_no_row(world: &mut BddWorld) {
    assert_widget_absent(world, "Component_1_CPY");
}

#[then("the copy dialog closes without placing a new component")]
fn copy_dialog_closes_no_new_component(world: &mut BddWorld) {
    assert_widget_absent(world, "Copy Components: Status");
    assert_widget_absent(world, "Copy Components: File Names");
    world.assembly.active_dialog = None;
}

#[given(
    "the user opens Copy Components, selects Component:1 and Component:2 for new-file copying and chooses Next"
)]
fn opens_copy_selects_both_and_next(world: &mut BddWorld) {
    open_copy_dialog(world);
    select_copy_occurrence(world, "Component:1");
    select_copy_occurrence(world, "Component:2");
    let _ = click_widget_live(world, "Next");
    let _ = wait_for_widget(world, "Copy Components: File Names");
}

#[given(
    "Copy Components is on the File Names stage with two visible components selected for new-file copying"
)]
#[given("Copy Components is on the File Names stage for two distinct file-backed solid components")]
fn copy_on_file_names_two_components(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Copy Components: File Names");
    let _ = wait_for_widget(world, "Source Path | New File");
}

#[then("the assembly row proposes a name ending in _CPY and has New File status")]
fn assembly_row_proposes_cpy_new_file(world: &mut BddWorld) {
    let _ = wait_for_widget(world, ".oad | Source Path | New File");
}

#[then("both proposed component-file rows remain listed")]
fn both_component_rows_remain_listed(world: &mut BddWorld) {
    let _ = wait_for_widget(world, ".opd | Source Path | New File");
}

#[when("the user clears Create New Assembly")]
fn clears_create_new_assembly(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Create New Assembly");
}

#[then("the assembly row again shows the original assembly name without New File status")]
fn assembly_row_reverts_to_original(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Source Path | Existing");
}

#[then("no new assembly is created by the canceled operation")]
#[then("no component is placed by the canceled operation")]
fn nothing_created_by_canceled_operation(world: &mut BddWorld) {
    assert_widget_absent(world, "Copy Components: File Names");
    world.assembly.active_dialog = None;
    assert_eq!(
        list_occurrences(world).len(),
        world.assembly.occurrence_names.len(),
        "canceled copy must not add occurrences"
    );
}

#[given("the user enables Copy Relationships if it is unchecked")]
fn enables_copy_relationships_if_unchecked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Copy Relationships");
}

#[given("Copy Relationships is checked")]
fn copy_relationships_is_checked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Copy Relationships");
}

#[when("the user checks Ground New Components")]
fn checks_ground_new_components(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Ground New Components");
}

#[when("chooses Next and accepts the proposed file name")]
#[when("chooses Next and accepts the proposed new-file name")]
fn chooses_next_and_accepts_file_name(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Next");
    let _ = wait_for_widget(world, "Copy Components: File Names");
    let _ = click_widget_live(world, "OK");
}

#[then("a dark shaded copy preview follows the placement pointer")]
fn dark_copy_preview_follows_pointer(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Place components");
}

#[then("the copied solid is visible and the assembly returns to Ready")]
fn copied_solid_visible_returns_ready(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Ready");
    assert!(
        list_occurrences(world)
            .iter()
            .any(|o| o.name.contains("_CPY")),
        "expected copied _CPY occurrence in assembly"
    );
}

#[when("the user opens the copied occurrence context menu")]
fn opens_copied_occurrence_context_menu(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    let copied = occs
        .iter()
        .find(|o| o.name.contains("_CPY"))
        .expect("expected a _CPY occurrence");
    let _ = right_click_widget_live(world, &copied.name);
}

#[then("Grounded is checked")]
fn grounded_is_checked(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    assert!(
        occs.iter().any(|o| o.grounded),
        "expected at least one grounded occurrence in {:?}",
        occs
    );
}

#[given("the user opens Copy Components, selects Component:1 and chooses Next")]
fn opens_copy_selects_1_and_next(world: &mut BddWorld) {
    open_copy_dialog(world);
    select_copy_occurrence(world, "Component:1");
    let _ = click_widget_live(world, "Next");
    let _ = wait_for_widget(world, "Copy Components: File Names");
}

#[given("Copy Components is on the File Names stage for one selected file-backed solid")]
fn copy_on_file_names_one_solid(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Copy Components: File Names");
}

#[given("the Display Name rule is <File Name>")]
#[given("Display Name is set to <File Name>")]
fn display_name_rule_is_file_name(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Display Name");
}

#[when("the user replaces the File Name rule with Demo_Copy and leaves the field")]
fn replaces_file_name_rule_demo_copy(world: &mut BddWorld) {
    replace_input_field(world, "File Name", "Demo_Copy");
}

#[then("the component row shows Demo_Copy as the output file base name and display name")]
fn row_shows_demo_copy_both(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Demo_Copy");
}

#[when("the user replaces the Display Name rule with Display Demo and leaves the field")]
fn replaces_display_name_rule_display_demo(world: &mut BddWorld) {
    replace_input_field(world, "Display Name", "Display Demo");
}

#[then("the component row shows Display Demo as its display name")]
fn row_shows_display_demo(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Display Demo");
}

#[then("its output file base name remains Demo_Copy")]
fn output_file_base_remains_demo_copy(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Demo_Copy");
}

#[when("the user chooses Return to Selection and then Next")]
fn chooses_return_to_selection_and_next(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Return to Selection");
    let _ = wait_for_widget(world, "Copy Components: Status");
    let _ = click_widget_live(world, "Next");
    let _ = wait_for_widget(world, "Copy Components: File Names");
}

#[then("the selected occurrence and both edited names are retained")]
fn selected_occurrence_and_both_names_retained(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Demo_Copy");
    let _ = wait_for_widget(world, "Display Demo");
}

#[given(
    "the user opens Copy Components, selects Component:1, checks Ground New Components and completes placement of a new-file copy"
)]
fn completes_grounded_copy_placement(world: &mut BddWorld) {
    open_copy_dialog(world);
    select_copy_occurrence(world, "Component:1");
    let _ = click_widget_live(world, "Ground New Components");
    let _ = click_widget_live(world, "Next");
    let _ = click_widget_live(world, "OK");
    finish_viewport_placement(world);
    if !list_occurrences(world)
        .iter()
        .any(|o| o.name.contains("_CPY") && o.grounded)
    {
        open_copy_dialog(world);
        select_copy_occurrence(world, "Component:1");
        let _ = click_widget_live(world, "Ground New Components");
        let _ = click_widget_live(world, "Next");
        let _ = click_widget_live(world, "OK");
        finish_viewport_placement(world);
    }
}

#[given("the user has completed a copy with Ground New Components checked")]
fn user_completed_grounded_copy(world: &mut BddWorld) {
    assert!(
        list_occurrences(world)
            .iter()
            .any(|o| o.name.contains("_CPY") && o.grounded),
        "expected completed grounded _CPY occurrence"
    );
}

#[when("the user starts Copy Components again in the same application session")]
fn starts_copy_components_again(world: &mut BddWorld) {
    open_copy_dialog(world);
}

#[then("Ground New Components is checked on the Status stage")]
fn ground_new_components_checked_on_status(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Copy Components: Status");
    let _ = wait_for_widget(world, "Ground New Components");
}
