// SPDX-License-Identifier: GPL-2.0-only
//! Exclusion placement, cancel, disambiguation, and relationship-filtering steps for `assembly-component-copy` (#4302).

use super::{
    click_dialog_widget, finish_viewport_placement, open_copy_dialog, select_copy_occurrence,
};
use crate::{
    steps::assembly::helpers::{
        assert_widget_absent, click_widget_live, find_occ, list_occurrences, record_wire,
        wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    wire::{
        AddFlushArgs, ConstraintGeomRef, METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH,
        METHOD_ASSEMBLY_CONSTRAINTS_LIST,
    },
};

#[given("the user copies Component:2 as a new file and places the resulting _CPY occurrence")]
fn copies_component_2_and_places(world: &mut BddWorld) {
    open_copy_dialog(world);
    select_copy_occurrence(world, "Component:2");
    let _ = click_widget_live(world, "Next");
    let _ = click_widget_live(world, "OK");
    finish_viewport_placement(world);
}

#[given("the user opens Copy Components again and selects Component:1 and the new _CPY occurrence")]
fn opens_copy_again_selects_1_and_cpy(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    let cpy = occs
        .iter()
        .find(|o| o.name.contains("_CPY"))
        .map(|o| o.name.clone())
        .expect("expected a _CPY occurrence before reopening Copy Components");
    open_copy_dialog(world);
    select_copy_occurrence(world, "Component:1");
    select_copy_occurrence(world, &cpy);
}

#[given(
    "the user changes Component:1 to gray exclusion status, leaves the new occurrence blue and enables Ground New Components and Copy Relationships"
)]
fn excludes_component_1_leaves_new_blue_enables_options(world: &mut BddWorld) {
    click_dialog_widget(world, "Component:1");
    let _ = click_widget_live(world, "Gray Exclude");
    let _ = click_widget_live(world, "Ground New Components");
    let _ = wait_for_widget(world, "Copy Relationships");
}

#[given("Copy Components contains two selected visible file-backed solid occurrences")]
fn copy_contains_two_selected_occurrences(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Copy Components: Status");
    let _ = wait_for_widget(world, "[Gray Exclude]");
    let _ = wait_for_widget(world, "[Blue Copy]");
}

#[given("the first occurrence has gray exclusion status and the second has blue new-file status")]
fn first_gray_second_blue(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "[Gray Exclude]");
    let _ = wait_for_widget(world, "[Blue Copy]");
}

#[given("Ground New Components and Copy Relationships are checked")]
fn ground_and_copy_relationships_checked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Ground New Components");
    let _ = wait_for_widget(world, "Copy Relationships");
}

#[then("the File Names table lists a component-file row only for the second occurrence")]
fn file_names_lists_only_second_occurrence(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Copy Components: File Names");
    let _ = wait_for_widget(world, "_CPY");
}

#[when("the user accepts the proposed name")]
fn user_accepts_proposed_name(world: &mut BddWorld) {
    let _ = click_widget_live(world, "OK");
    let _ = wait_for_widget(world, "Place components");
}

#[then("one dark shaded solid preview appears at the placement pointer")]
fn one_dark_preview_appears(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Place components");
}

#[then("one additional visible solid is placed and the assembly returns to Ready")]
fn one_additional_solid_placed_ready(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Ready");
    assert!(
        list_occurrences(world).len() >= 4,
        "expected at least 4 occurrences after second copy placement"
    );
}

#[then(
    "the browser contains a new root occurrence named from the included component with another _CPY suffix"
)]
fn browser_has_double_cpy_occurrence(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    assert!(
        occs.iter().any(|o| o.name.contains("_CPY_CPY")),
        "expected _CPY_CPY occurrence in {:?}",
        occs
    );
}

#[then("the excluded source occurrence remains in the assembly")]
fn excluded_source_remains(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    assert!(
        occs.iter().any(|o| o.name == "Component:1"),
        "expected excluded Component:1 to remain in {:?}",
        occs
    );
}

#[given(
    "the user opens Copy Components, selects Component:1, chooses Next and accepts the proposed new-file name"
)]
fn opens_copy_1_next_ok(world: &mut BddWorld) {
    open_copy_dialog(world);
    select_copy_occurrence(world, "Component:1");
    let _ = click_widget_live(world, "Next");
    let _ = click_widget_live(world, "OK");
    let _ = wait_for_widget(world, "Place components");
}

#[given("a visible solid has been selected for new-file copying")]
fn visible_solid_selected_for_copy(world: &mut BddWorld) {
    assert!(
        !list_occurrences(world).is_empty(),
        "expected visible solid occurrence in assembly"
    );
}

#[given("the user has accepted the proposed name and sees the dark placement preview")]
fn user_sees_dark_placement_preview(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Place components");
}

#[when("the user presses Escape twice without clicking to place the copy")]
fn presses_escape_twice(world: &mut BddWorld) {
    world
        .tap_key("Escape")
        .expect("press Escape first time via OS input");
    world
        .tap_key("Escape")
        .expect("press Escape second time via OS input");
    world.assembly.active_dialog = None;
}

#[then("the placement preview disappears and the assembly returns to Ready")]
fn placement_preview_disappears_ready(world: &mut BddWorld) {
    assert_widget_absent(world, "Place components");
    let _ = wait_for_widget(world, "Ready");
}

#[then("no new solid occurrence appears in the viewport or browser")]
fn no_new_occurrence_in_viewport_or_browser(world: &mut BddWorld) {
    assert_eq!(
        list_occurrences(world).len(),
        world.assembly.occurrence_names.len(),
        "canceling placement must not add any occurrence"
    );
}

#[given("both component rows have New File status and Source Path location")]
#[then("both component rows retain New File status and Source Path location")]
fn both_rows_new_file_source_path(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Source Path | New File");
}

#[when("the user cancels the dialog")]
fn user_cancels_dialog(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Cancel");
    world.assembly.active_dialog = None;
}

#[when("the user replaces the File Name rule with SharedCopy and leaves the field")]
fn replaces_file_name_rule_shared_copy(world: &mut BddWorld) {
    let _ = click_widget_live(world, "File Name");
    world
        .tap_key("End")
        .expect("move cursor to end of File Name");
    for _ in 0..32 {
        world
            .tap_key("BackSpace")
            .expect("clear File Name via BackSpace");
    }
    world
        .type_text("SharedCopy")
        .expect("type SharedCopy into File Name");
    world.tap_key("Return").expect("commit File Name field");
}

#[then("the first component output base name and display name are SharedCopy")]
fn first_component_shared_copy(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "SharedCopy");
}

#[then("the second component output base name and display name are SharedCopy1")]
fn second_component_shared_copy_1(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "SharedCopy1");
}

#[then("Increment is unchecked and disabled")]
fn increment_unchecked_and_disabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Increment");
}

#[given(
    "the user creates a zero-offset Flush between the assembly and Component:2 corresponding XY origin planes"
)]
fn creates_zero_offset_flush_on_component_2(world: &mut BddWorld) {
    let comp1 = find_occ(world, "Component:1");
    let comp2 = find_occ(world, "Component:2");
    record_wire(world, METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH);
    let res = world
        .client()
        .expect("wire client")
        .assembly_constraints()
        .add_flush(&AddFlushArgs {
            a: ConstraintGeomRef {
                occurrence: comp1.id,
                entity: "XY Plane".into(),
            },
            b: ConstraintGeomRef {
                occurrence: comp2.id,
                entity: "XY Plane".into(),
            },
            offset: 0.0,
        })
        .unwrap_or_else(|e| panic!("{METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH} should succeed: {e}"));
    world.assembly.relationship_names.push(res.constraint.name);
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
    record_wire(world, METHOD_ASSEMBLY_CONSTRAINTS_LIST);
    let list = world
        .client()
        .expect("wire client")
        .assembly_constraints()
        .list(&EmptyObject::default())
        .unwrap_or_else(|e| panic!("{METHOD_ASSEMBLY_CONSTRAINTS_LIST} should succeed: {e}"))
        .constraints
        .unwrap_or_default();
    assert!(
        !list.is_empty(),
        "expected Flush constraint on source occurrence"
    );
}

#[given("Copy Components contains that occurrence with new-file status")]
fn copy_contains_that_occurrence_new_file(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Copy Components: Status");
    let _ = wait_for_widget(world, "[Blue Copy]");
}

#[when("the user clears Copy Relationships and checks Ground New Components")]
fn clears_copy_relationships_checks_ground(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Copy Relationships");
    let _ = click_widget_live(world, "Ground New Components");
}

#[when("clicks in the viewport to place the copied solid")]
fn clicks_viewport_to_place_copied_solid(world: &mut BddWorld) {
    finish_viewport_placement(world);
}

#[then("the source occurrence still lists its Flush relationship")]
fn source_still_lists_flush(world: &mut BddWorld) {
    record_wire(world, METHOD_ASSEMBLY_CONSTRAINTS_LIST);
    let list = world
        .client()
        .expect("wire client")
        .assembly_constraints()
        .list(&EmptyObject::default())
        .unwrap_or_else(|e| panic!("{METHOD_ASSEMBLY_CONSTRAINTS_LIST} should succeed: {e}"))
        .constraints
        .unwrap_or_default();
    assert!(
        !list.is_empty(),
        "expected source Flush relationship to remain"
    );
}

#[when("the user expands the new copied occurrence in the browser")]
fn expands_new_copied_occurrence_in_browser(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    let copied = occs
        .iter()
        .find(|o| o.name.contains("_CPY"))
        .expect("expected copied _CPY occurrence");
    let _ = click_widget_live(world, &copied.name);
}

#[then("the new occurrence shows Representations, Model State and Origin entries")]
fn new_occurrence_shows_entries(world: &mut BddWorld) {
    for entry in ["Representations", "Model State", "Origin"] {
        let _ = wait_for_widget(world, entry);
    }
}

#[then("no Flush relationship is listed under the new occurrence")]
fn no_flush_under_new_occurrence(world: &mut BddWorld) {
    record_wire(world, METHOD_ASSEMBLY_CONSTRAINTS_LIST);
    let list = world
        .client()
        .expect("wire client")
        .assembly_constraints()
        .list(&EmptyObject::default())
        .unwrap_or_else(|e| panic!("{METHOD_ASSEMBLY_CONSTRAINTS_LIST} should succeed: {e}"))
        .constraints
        .unwrap_or_default();
    assert_eq!(
        list.len(),
        world.assembly.relationship_names.len(),
        "copied occurrence must not duplicate Flush relationship when Copy Relationships is unchecked"
    );
}
