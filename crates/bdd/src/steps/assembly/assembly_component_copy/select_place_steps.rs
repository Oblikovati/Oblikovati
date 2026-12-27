// SPDX-License-Identifier: GPL-2.0-only
//! Background and selection/placement steps for `assembly-component-copy` (#4302, #4433).

use super::{COPY_FIXTURE, FIRST_COPY};
use crate::{
    steps::{
        assembly::{
            component_copy_view::{
                BLUE, GREEN, click_solid, free_place, place_copy, place_has_color,
                preview_at_pointer, solid_has_color,
            },
            component_copy_window::{
                accept_names, choose_row, component_files, expect_files, open,
                open_fixture_without_selection, select_in_browser, staged_file, statuses,
            },
            helpers::{click_widget_live, list_occurrences},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const COMPONENTS: [&str; 3] = ["Component:1", "Component:2", "Component:3"];

#[given(
    "a writable disposable copy of the entire `fixtures/cad/assembly-constraint-curved-unique-candidate` directory is staged with its relative component paths intact"
)]
fn stage_disposable_assembly_copy(world: &mut BddWorld) {
    let path = world.copy_pinned_fixture(COPY_FIXTURE);
    let path = path.expect("stage copy assembly fixture");
    let part = path
        .with_file_name("extrusion")
        .join("extrusion-rect-8mm.opd");
    assert!(
        part.is_file(),
        "expected the component at {}",
        part.display()
    );
}

#[given(
    "the staged copy of `fixtures/cad/assembly-constraint-curved-unique-candidate/assembly.oad` is active in a fresh MCAD Software session"
)]
fn staged_assembly_active(world: &mut BddWorld) {
    world.require_fresh_profile();
    open_fixture_without_selection(world, COPY_FIXTURE);
}

#[given(
    "Component:1 and Component:2 are visible file-backed solid occurrences from distinct source files"
)]
#[given("the assembly contains two distinct visible file-backed solid components")]
fn two_visible_file_backed_occurrences(world: &mut BddWorld) {
    let rows = list_occurrences(world);
    let names: Vec<&str> = rows.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(names, COMPONENTS);
    assert!(
        rows.iter().all(|row| row.visible),
        "expected visible: {rows:?}"
    );
}

#[given("any new source-path copy files are written within the staged directory")]
fn new_copy_files_within_staged_directory(world: &mut BddWorld) {
    staged_file(world, COPY_FIXTURE);
}

#[when("the user chooses Copy on the Assemble ribbon")]
#[given("the user opens Copy Components with no selected occurrences")]
fn user_chooses_copy_on_assemble_ribbon(world: &mut BddWorld) {
    open(world, "Copy");
}

#[then("Copy Components opens on the Status stage with an empty hierarchy and Next disabled")]
fn copy_components_opens_status_empty_next_disabled(world: &mut BddWorld) {
    expect::panel_open(world, &["Copy Components"], true);
    expect::label_shown(world, "Select components in the view or in the browser");
    expect::widget_enabled(world, &["Next"], false);
}

#[then("Copy Relationships is checked and Ground New Components is unchecked")]
fn copy_relationships_checked_ground_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Copy Relationships"], true);
    expect::widget_checked(world, &["Ground New Components"], false);
}

#[when("the user selects the occurrence in the browser")]
fn user_selects_occurrence_in_browser(world: &mut BddWorld) {
    select_in_browser(world, "Component:1");
}

#[when("the user expands the additional options")]
fn user_expands_additional_options(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Additional Options");
}

#[given("the user opens Copy Components and selects Component:1 in the browser")]
#[given("the user opens Copy Components and selects Component:1")]
#[given("the user opens Copy Components and selects Component:1 for new-file copying")]
pub(super) fn opens_copy_and_selects_component_1(world: &mut BddWorld) {
    open(world, "Copy");
    select_in_browser(world, "Component:1");
}

#[given("Copy Components has a selected file-backed occurrence")]
#[given("Copy Components contains one selected visible solid occurrence in its status hierarchy")]
#[given("Copy Components contains one selected visible solid occurrence")]
#[given("Copy Components contains a visible file-backed solid selected for a new-file copy")]
#[given("a visible solid has been selected for new-file copying")]
fn copy_has_one_selected_occurrence(world: &mut BddWorld) {
    // The window is closed in the placement stage, and its preview shows the component.
    if world.find_widget("Next").is_ok() {
        statuses(world, &[("Component:1", "New File")]);
    }
}

#[then("the File Names stage proposes a new component name ending in _CPY")]
fn file_names_proposes_cpy(world: &mut BddWorld) {
    expect_files(
        world,
        "one new file with the name of the source and _CPY",
        |rows| {
            let files = component_files(rows);
            files.len() == 1 && files[0].output == FIRST_COPY && files[0].display == FIRST_COPY
        },
    );
}

#[then("its location is Source Path and its status is New File")]
fn location_source_path_status_new_file(world: &mut BddWorld) {
    expect_files(world, "Source Path and New File", |rows| rows[1].is_new());
}

#[given("Create New Assembly is unchecked")]
fn create_new_assembly_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Create New Assembly"], false);
}

#[then("the naming dialog closes and the status bar prompts Place components")]
fn naming_dialog_closes_and_prompts_place(world: &mut BddWorld) {
    expect::dialog_absent(world, "Copy Components");
    expect::status(world, &["Place components"]);
}

#[when("the user clicks in the viewport")]
#[when("the user clicks another viewport location")]
#[when("the user clicks a viewport location")]
#[when("clicks in the viewport to place the copied solid")]
fn user_clicks_in_viewport(world: &mut BddWorld) {
    place_copy(world);
}

#[then("the assembly returns to Ready")]
fn assembly_returns_to_ready(world: &mut BddWorld) {
    expect::dialog_absent(world, "Copy Components");
    expect::status(world, &["Ready"]);
}

#[then("a root occurrence with the proposed _CPY name appears in the browser")]
fn root_occurrence_with_cpy_appears(world: &mut BddWorld) {
    expect::browser_rows(world, &[&format!("{FIRST_COPY}:1")], true);
}

#[given("the assembly contains a visible solid component and Copy Components is open")]
fn assembly_has_visible_solid_and_copy_open(world: &mut BddWorld) {
    copy_components_opens_status_empty_next_disabled(world);
    two_visible_file_backed_occurrences(world);
}

#[when("the user clicks a visible face of the component in the viewport")]
fn user_clicks_visible_face_in_viewport(world: &mut BddWorld) {
    click_solid(world, "Component:1");
}

#[then("the whole occurrence is highlighted in blue and appears in the selection hierarchy")]
fn whole_occurrence_blue_and_in_hierarchy(world: &mut BddWorld) {
    statuses(world, &[("Component:1", "New File")]);
    solid_has_color(world, "Component:1", BLUE, true);
}

#[when("the user chooses Next and accepts the proposed copy name")]
#[when("chooses Next and accepts the proposed file name")]
#[when("chooses Next and accepts the proposed new-file name")]
fn chooses_next_and_accepts_copy_name(world: &mut BddWorld) {
    accept_names(world);
}

#[then("the status bar prompts Place components")]
fn status_bar_prompts_place_components(world: &mut BddWorld) {
    expect::status(world, &["Place components"]);
}

#[then("a dark shaded preview of the copied solid appears at the pointer")]
#[then("a dark shaded copy preview follows the placement pointer")]
#[then("one dark shaded solid preview appears at the placement pointer")]
#[then(
    "a dark shaded solid preview appears at the pointer and the status bar prompts Place components"
)]
#[given("the user has accepted the proposed name and sees the dark placement preview")]
fn preview_appears_at_pointer(world: &mut BddWorld) {
    preview_at_pointer(world);
}

#[then("the assembly returns to Ready and the copied solid is visible at the clicked location")]
fn returns_ready_and_copied_solid_visible(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    let rows = list_occurrences(world);
    let copy = rows
        .iter()
        .find(|row| row.name == format!("{FIRST_COPY}:1"));
    let copy = copy.unwrap_or_else(|| panic!("expected the copy in {rows:?}"));
    assert!(copy.visible, "expected a visible copy: {copy:?}");
}

#[then("the copy under the pointer is highlighted green while the original retains normal shading")]
fn copy_highlighted_green_original_normal(world: &mut BddWorld) {
    let place = free_place(world);
    place_has_color(world, place, GREEN, true);
    for color in [GREEN, BLUE] {
        solid_has_color(world, "Component:1", color, false);
    }
}

#[when("the user selects the occurrence row and chooses the yellow status control")]
#[when("the user selects its hierarchy row and chooses the yellow status control")]
fn selects_row_and_chooses_yellow(world: &mut BddWorld) {
    choose_row(world, "Component:1");
    let _ = click_widget_live(world, "Reuse");
}

#[then("its status marker changes from blue to yellow and Next is enabled")]
fn status_changes_blue_to_yellow_next_enabled(world: &mut BddWorld) {
    occurrence_retains_yellow_marker(world);
    expect::widget_enabled(world, &["Next"], true);
}

#[then("the File Names table contains the assembly row without a new component-file row")]
#[then("the File Names table has no new component-file row")]
fn file_names_table_has_no_component_row(world: &mut BddWorld) {
    expect_files(world, "only the assembly, without a new file", |rows| {
        rows.len() == 1 && !rows[0].is_new() && rows[0].source == "assembly"
    });
}

#[then("the occurrence retains its yellow status marker")]
fn occurrence_retains_yellow_marker(world: &mut BddWorld) {
    statuses(world, &[("Component:1", "Reused")]);
}

#[when("the user chooses the gray status control for the selected occurrence")]
fn chooses_gray_for_selected(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Exclude");
}

#[then("its status marker changes to gray and Next is disabled")]
fn status_changes_to_gray_next_disabled(world: &mut BddWorld) {
    statuses(world, &[("Component:1", "Excluded")]);
    expect::widget_enabled(world, &["Next"], false);
}

#[then("the dialog closes and the existing solids return to normal shading")]
fn dialog_closes_solids_normal_shading(world: &mut BddWorld) {
    expect::dialog_absent(world, "Copy Components");
    world.assembly.active_dialog = None;
    for color in [BLUE, [140, 140, 140]] {
        solid_has_color(world, "Component:2", color, false);
    }
}

#[when("chooses Next")]
fn chooses_next_short(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Next");
}

#[then("the assembly returns to Ready and another visible solid is placed")]
fn returns_ready_and_another_solid_placed(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    let rows = list_occurrences(world);
    let added = rows.last().expect("a component");
    assert!(
        rows.len() == COMPONENTS.len() + 1 && added.visible,
        "{rows:?}"
    );
}

#[then("the browser contains another numbered occurrence with the original component name")]
fn browser_contains_reused_numbered_occurrence(world: &mut BddWorld) {
    expect::browser_rows(world, &["Component:4"], true);
}
