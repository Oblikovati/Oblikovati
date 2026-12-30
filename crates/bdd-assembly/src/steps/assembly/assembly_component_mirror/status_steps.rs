// SPDX-License-Identifier: GPL-2.0-only
//! Status stage and selection steps for `assembly-component-mirror` (#4302, #4433).

use super::MIRROR_FIXTURE;
use crate::{
    steps::{
        assembly::{
            component_copy_view::plane_is_highlighted,
            component_copy_window::{
                choose_row, nothing_is_selected, open, open_fixture_without_selection,
                plane_button, select_in_browser, selected_is_below_assembly, staged_file, statuses,
            },
            helpers::{click_widget_live, list_occurrences},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const FIRST: &str = "LayoutComponent:1";
const SECOND: &str = "LayoutComponent:2";

#[given(
    "a disposable writable copy of `fixtures/cad/rigid-assembly-separated-relative-candidate.oad` is staged with its relative `fixtures/cad/extrusion/extrusion-rect-8mm.opd` component"
)]
fn stage_disposable_assembly(world: &mut BddWorld) {
    let path = world.copy_pinned_fixture(MIRROR_FIXTURE);
    let path = path.expect("stage mirror assembly fixture");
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
    "the staged assembly is active in a fresh MCAD Software session with isolated default preferences"
)]
fn open_staged_assembly_session(world: &mut BddWorld) {
    world.require_fresh_profile();
    open_fixture_without_selection(world, MIRROR_FIXTURE);
    world.assembly.selected_occurrence = None;
}

#[given(
    "LayoutComponent:1 and LayoutComponent:2 are visible occurrences of the same file-backed solid"
)]
#[given(
    "a disposable native assembly contains two root occurrences of the same file-backed component"
)]
fn verify_two_visible_occurrences(world: &mut BddWorld) {
    let rows = list_occurrences(world);
    let names: Vec<&str> = rows.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(names, [FIRST, SECOND]);
    assert!(
        rows.iter().all(|row| row.visible),
        "expected visible: {rows:?}"
    );
}

#[given("any new source-path output files are written within the staged directory")]
fn verify_staged_directory(world: &mut BddWorld) {
    staged_file(world, MIRROR_FIXTURE);
}

#[given("no component is selected")]
fn verify_no_component_selected(world: &mut BddWorld) {
    nothing_is_selected(world);
}

#[when("the user chooses Mirror on the Assemble ribbon")]
#[when("the user opens Mirror on the Assemble ribbon")]
#[given("the user opens Mirror Components from the Assemble ribbon")]
fn choose_mirror_on_assemble_ribbon(world: &mut BddWorld) {
    open(world, "Mirror");
}

#[then("Mirror Components opens on the Status stage with an empty selection hierarchy")]
fn opens_on_status_stage_empty(world: &mut BddWorld) {
    expect::panel_open(world, &["Mirror Components"], true);
    expect::label_shown(world, "Select components in the view or in the browser");
}

#[then("Next is disabled")]
fn next_is_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Next"], false);
}

#[when("the user chooses Next")]
fn choose_next_button(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Next");
}

#[then("Next is enabled")]
#[then("Next is enabled again")]
#[then("Next remains enabled")]
fn next_is_enabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Next"], true);
}

#[then("Mirror Relationships is checked and Ground New Components is unchecked")]
fn default_status_checkboxes(world: &mut BddWorld) {
    expect::widget_checked(world, &["Mirror Relationships"], true);
    expect::widget_checked(world, &["Ground New Components"], false);
}

#[when("the user selects LayoutComponent:2 in the browser")]
fn select_layout2_in_browser(world: &mut BddWorld) {
    select_in_browser(world, SECOND);
}

#[then("the occurrence appears beneath the assembly in the dialog hierarchy")]
fn occurrence_in_dialog_hierarchy(world: &mut BddWorld) {
    selected_is_below_assembly(world);
}

#[when("the user chooses the YZ Plane shortcut button")]
#[when("the user selects the YZ origin mirror plane")]
fn choose_yz_plane_shortcut(world: &mut BddWorld) {
    plane_button(world, "YZ Plane");
    expect::label_shown(world, "Selected plane: YZ Plane");
}

#[then("the origin plane is highlighted in the browser and viewport")]
fn origin_plane_highlighted(world: &mut BddWorld) {
    plane_is_highlighted(world, "YZ Plane");
}

#[given(
    "the user opens Mirror Components, selects LayoutComponent:2 in the browser and chooses the YZ origin plane"
)]
#[given(
    "the user opens Mirror Components, selects LayoutComponent:2 in green mirror status and chooses the YZ origin plane"
)]
pub(super) fn select_layout2_and_yz(world: &mut BddWorld) {
    open(world, "Mirror");
    select_in_browser(world, SECOND);
    choose_yz_plane_shortcut(world);
}

#[given("Mirror Components has a selected component and YZ origin mirror plane")]
#[given("Mirror Components has one selected component and a selected mirror plane")]
#[given(
    "Mirror Components has a file-backed occurrence in green mirror status and the YZ origin plane selected"
)]
#[then("the Status stage shows the selected component and mirror plane")]
fn verify_selected_component_and_yz(world: &mut BddWorld) {
    statuses(world, &[(SECOND, "Mirrored")]);
    expect::label_shown(world, "Selected plane: YZ Plane");
}

#[given("Mirror Components is open on the Status stage")]
fn verify_open_on_status_stage(world: &mut BddWorld) {
    expect::panel_open(world, &["Mirror Components"], true);
    expect::label_shown(world, "Mirror Plane");
}

#[when("the user expands its additional options")]
fn expand_additional_options(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Additional Options");
}

#[then("Reuse Standard Content and Factory Parts is checked")]
fn reuse_standard_content_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Reuse Standard Content and Factory Parts"], true);
}

#[then("the Mirrored, Reused, and Standard Content preview options are checked")]
fn preview_options_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Mirrored", "Reused", "Standard Content"], true);
}

#[then("the dialog closes and the assembly returns to Ready")]
fn dialog_closes_and_ready(world: &mut BddWorld) {
    expect::dialog_absent(world, "Mirror Components");
    expect::status(world, &["Ready"]);
    world.assembly.active_dialog = None;
}

#[when("the user selects the component row in the status hierarchy")]
fn select_component_row(world: &mut BddWorld) {
    choose_row(world, SECOND);
}

#[when("chooses the yellow reuse status control")]
fn choose_yellow_reuse(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Reuse");
}

#[then("the component status marker changes from green to yellow")]
fn marker_changed_to_yellow(world: &mut BddWorld) {
    statuses(world, &[(SECOND, "Reused")]);
}

#[given("the component has the green mirror status and Next is enabled")]
fn green_status_and_next_enabled(world: &mut BddWorld) {
    component_has_green_marker(world);
    next_is_enabled(world);
}

#[when("chooses the red-cross status control")]
fn choose_red_cross_status(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Exclude");
}

#[then("the component has a red-cross status marker")]
fn component_has_red_cross(world: &mut BddWorld) {
    statuses(world, &[(SECOND, "Excluded")]);
}

#[when("the user chooses the green mirror status control")]
fn choose_green_mirror_status(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Mirror to New File");
}

#[then("the component has a green status marker")]
fn component_has_green_marker(world: &mut BddWorld) {
    statuses(world, &[(SECOND, "Mirrored")]);
}

#[when("selects LayoutComponent:1 and LayoutComponent:2 in succession in the browser")]
fn select_both_occurrences_in_browser(world: &mut BddWorld) {
    select_in_browser(world, FIRST);
    select_in_browser(world, SECOND);
}

#[then("both occurrences appear as separate rows in the status hierarchy")]
fn both_occurrences_in_hierarchy(world: &mut BddWorld) {
    statuses(world, &[(FIRST, "Mirrored"), (SECOND, "Mirrored")]);
}

#[when("selects the first occurrence row and chooses the red-cross status control")]
fn exclude_first_occurrence_row(world: &mut BddWorld) {
    choose_row(world, FIRST);
    choose_red_cross_status(world);
}

#[then("the first row has a red-cross marker and the second retains a green marker")]
fn first_red_second_green(world: &mut BddWorld) {
    statuses(world, &[(FIRST, "Excluded"), (SECOND, "Mirrored")]);
}
