// SPDX-License-Identifier: GPL-2.0-only
//! Exclusion placement, cancel, and relationship-filtering steps for `assembly-component-copy`
//! (#4302, #4433).

use super::{FIRST_COPY, SECOND_COPY, select_place_steps::opens_copy_and_selects_component_1};
use crate::{
    steps::{
        assembly::{
            component_copy_view::{PREVIEW, free_place, place_copy, place_has_color},
            component_copy_window::{
                accept_names, children_of_row, choose_row, component_files, expand_browser_row,
                expect_files, open, select_in_browser, statuses,
            },
            helpers::{click_widget_live, find_occ, list_occurrences, record_wire},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{
    AddFlushArgs, ConstraintGeomRef, METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH,
};

#[given("the user copies Component:2 as a new file and places the resulting _CPY occurrence")]
fn copies_component_2_and_places(world: &mut BddWorld) {
    opens_copy_and_selects_component_2(world);
    accept_names(world);
    place_copy(world);
    expect::browser_rows(world, &[&format!("{SECOND_COPY}:1")], true);
}

#[given("the user opens Copy Components again and selects Component:1 and the new _CPY occurrence")]
fn opens_copy_again_selects_1_and_cpy(world: &mut BddWorld) {
    opens_copy_and_selects_component_1(world);
    select_in_browser(world, &format!("{SECOND_COPY}:1"));
}

#[given(
    "the user changes Component:1 to gray exclusion status, leaves the new occurrence blue and enables Ground New Components and Copy Relationships"
)]
fn excludes_component_1_leaves_new_blue_enables_options(world: &mut BddWorld) {
    choose_row(world, "Component:1");
    let _ = click_widget_live(world, "Exclude");
    let _ = click_widget_live(world, "Ground New Components");
}

#[given("Copy Components contains two selected visible file-backed solid occurrences")]
#[given("the first occurrence has gray exclusion status and the second has blue new-file status")]
fn first_gray_second_blue(world: &mut BddWorld) {
    let copy = format!("{SECOND_COPY}:1");
    statuses(world, &[("Component:1", "Excluded"), (&copy, "New File")]);
}

#[given("Ground New Components and Copy Relationships are checked")]
fn ground_and_copy_relationships_checked(world: &mut BddWorld) {
    let options = ["Ground New Components", "Copy Relationships"];
    expect::widget_checked(world, &options, true);
}

#[then("the File Names table lists a component-file row only for the second occurrence")]
fn file_names_lists_only_second_occurrence(world: &mut BddWorld) {
    expect_files(world, "a new file for the second component only", |rows| {
        let files = component_files(rows);
        files.len() == 1 && files[0].output == format!("{SECOND_COPY}_CPY")
    });
}

#[when("the user accepts the proposed name")]
fn user_accepts_proposed_name(world: &mut BddWorld) {
    let _ = click_widget_live(world, "OK");
}

#[then("one additional visible solid is placed and the assembly returns to Ready")]
fn one_additional_solid_placed_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    let rows = list_occurrences(world);
    let added = rows.last().expect("a component");
    assert!(
        rows.len() == 5 && added.visible,
        "expected 5 components: {rows:?}"
    );
}

#[then(
    "the browser contains a new root occurrence named from the included component with another _CPY suffix"
)]
fn browser_has_double_cpy_occurrence(world: &mut BddWorld) {
    expect::browser_rows(world, &[&format!("{SECOND_COPY}_CPY:1")], true);
}

#[then("the excluded source occurrence remains in the assembly")]
fn excluded_source_remains(world: &mut BddWorld) {
    expect::browser_rows(world, &["Component:1"], true);
}

#[given(
    "the user opens Copy Components, selects Component:1, chooses Next and accepts the proposed new-file name"
)]
fn opens_copy_1_next_ok(world: &mut BddWorld) {
    opens_copy_and_selects_component_1(world);
    accept_names(world);
}

#[when("the user presses Escape twice without clicking to place the copy")]
fn presses_escape_twice(world: &mut BddWorld) {
    for _ in 0..2 {
        world.tap_key("Escape").expect("press Escape");
    }
    world.assembly.active_dialog = None;
}

#[then("the placement preview disappears and the assembly returns to Ready")]
fn placement_preview_disappears_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    let place = free_place(world);
    place_has_color(world, place, PREVIEW, false);
}

#[then("no new solid occurrence appears in the viewport or browser")]
fn no_new_occurrence_in_viewport_or_browser(world: &mut BddWorld) {
    let rows = list_occurrences(world);
    assert_eq!(rows.len(), 3, "components after Escape: {rows:?}");
    expect::browser_rows(world, &[&format!("{FIRST_COPY}:1"), "Component:4"], false);
}

#[when("the user cancels the dialog")]
fn user_cancels_dialog(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Cancel");
}

#[given(
    "the user creates a zero-offset Flush between the assembly and Component:2 corresponding XY origin planes"
)]
fn creates_zero_offset_flush_on_component_2(world: &mut BddWorld) {
    let component = find_occ(world, "Component:2").id;
    record_wire(world, METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH);
    // Occurrence 0 is the assembly.
    let plane = |occurrence: u64| ConstraintGeomRef {
        occurrence,
        entity: "XY Plane".into(),
    };
    let args = AddFlushArgs {
        a: plane(0),
        b: plane(component),
        offset: 0.0,
    };
    let client = world.client().expect("wire client");
    let added = client.assembly_constraints().add_flush(&args);
    let name = added.expect("add the Flush").constraint.name;
    world.assembly.relationship_names.push(name);
}

#[given("the user opens Copy Components and selects Component:2 for new-file copying")]
fn opens_copy_and_selects_component_2(world: &mut BddWorld) {
    open(world, "Copy");
    select_in_browser(world, "Component:2");
}

fn flush_name(world: &BddWorld) -> String {
    let name = world.assembly.relationship_names.last();
    name.expect("a step that makes the Flush").clone()
}

#[given(
    "a visible file-backed solid occurrence has a Flush relationship listed beneath it in the browser"
)]
#[then("the source occurrence still lists its Flush relationship")]
fn source_lists_flush(world: &mut BddWorld) {
    let flush = flush_name(world);
    expand_browser_row(world, "Component:2");
    let children = children_of_row(world, "Component:2");
    assert!(
        children.contains(&flush),
        "{flush:?}: expected below Component:2 in {children:?}"
    );
}

#[given("Copy Components contains that occurrence with new-file status")]
fn copy_contains_that_occurrence_new_file(world: &mut BddWorld) {
    statuses(world, &[("Component:2", "New File")]);
}

#[when("the user clears Copy Relationships and checks Ground New Components")]
fn clears_copy_relationships_checks_ground(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Copy Relationships");
    expect::widget_checked(world, &["Copy Relationships"], false);
    let _ = click_widget_live(world, "Ground New Components");
    expect::widget_checked(world, &["Ground New Components"], true);
}

#[when("the user expands the new copied occurrence in the browser")]
fn expands_new_copied_occurrence_in_browser(world: &mut BddWorld) {
    expand_browser_row(world, &format!("{SECOND_COPY}:1"));
}

#[then("the new occurrence shows Representations, Model State and Origin entries")]
fn new_occurrence_shows_entries(world: &mut BddWorld) {
    let children = children_of_row(world, &format!("{SECOND_COPY}:1"));
    for entry in ["Representations", "Model State", "Origin"] {
        let is_shown = children.iter().any(|name| name.starts_with(entry));
        assert!(
            is_shown,
            "{entry:?}: expected below the copy in {children:?}"
        );
    }
}

#[then("no Flush relationship is listed under the new occurrence")]
fn no_flush_under_new_occurrence(world: &mut BddWorld) {
    let children = children_of_row(world, &format!("{SECOND_COPY}:1"));
    let flush = children.iter().find(|name| name.starts_with("Flush"));
    assert_eq!(flush, None, "relationships below the copy");
}
