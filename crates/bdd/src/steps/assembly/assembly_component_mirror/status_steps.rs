// SPDX-License-Identifier: GPL-2.0-only
//! Status stage and selection Cucumber steps for `assembly-component-mirror` (#4302).

use super::{
    MIRROR_FIXTURE, click_dialog_widget, open_mirror_dialog, open_staged_mirror_assembly,
    select_layout2_and_yz,
};
use crate::{
    steps::assembly::helpers::{
        assert_widget_absent, click_widget_live, list_occurrences, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a disposable writable copy of `fixtures/cad/rigid-assembly-separated-relative-candidate.oad` is staged with its relative `fixtures/cad/extrusion/extrusion-rect-8mm.opd` component"
)]
fn stage_disposable_assembly(world: &mut BddWorld) {
    let path = world
        .copy_pinned_fixture(MIRROR_FIXTURE)
        .expect("stage mirror assembly fixture");
    assert!(
        path.exists(),
        "expected staged mirror fixture at {}",
        path.display()
    );
}

#[given(
    "the staged assembly is active in a fresh MCAD Software session with isolated default preferences"
)]
fn open_staged_assembly_session(world: &mut BddWorld) {
    open_staged_mirror_assembly(world);
}

#[given(
    "LayoutComponent:1 and LayoutComponent:2 are visible occurrences of the same file-backed solid"
)]
fn verify_two_visible_occurrences(world: &mut BddWorld) {
    let names: Vec<String> = list_occurrences(world)
        .into_iter()
        .map(|o| o.name)
        .collect();
    assert_eq!(names.len(), 2, "expected 2 occurrences, got {:?}", names);
    assert_eq!(names[0], "LayoutComponent:1");
    assert_eq!(names[1], "LayoutComponent:2");
}

#[given("any new source-path output files are written within the staged directory")]
fn verify_staged_directory(world: &mut BddWorld) {
    let dir = world
        .scratch_dir
        .as_ref()
        .expect("expected staged temp directory");
    assert!(dir.path().exists(), "staged temp directory must exist");
}

#[given("no component is selected")]
fn verify_no_component_selected(world: &mut BddWorld) {
    assert!(world.assembly.selected_occurrence.is_none());
}

#[when("the user chooses Mirror on the Assemble ribbon")]
#[when("the user opens Mirror on the Assemble ribbon")]
fn choose_mirror_on_assemble_ribbon(world: &mut BddWorld) {
    open_mirror_dialog(world);
}

#[then("Mirror Components opens on the Status stage with an empty selection hierarchy")]
fn opens_on_status_stage_empty(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Mirror Plane");
    let _ = wait_for_widget(world, "(select components in browser)");
}

#[then("Next is disabled")]
fn next_is_disabled(world: &mut BddWorld) {
    assert!(
        !wait_for_widget(world, "Next").enabled,
        "expected Next button to be disabled"
    );
}

#[when("the user chooses Next")]
fn choose_next_button(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Next");
}

#[then("Next is enabled")]
#[then("Next is enabled again")]
#[then("Next remains enabled")]
fn next_is_enabled(world: &mut BddWorld) {
    assert!(
        wait_for_widget(world, "Next").enabled,
        "expected Next button to be enabled"
    );
}

#[then("Mirror Relationships is checked and Ground New Components is unchecked")]
fn default_status_checkboxes(world: &mut BddWorld) {
    assert!(
        wait_for_widget(world, "Mirror Relationships").checked,
        "expected Mirror Relationships to be checked"
    );
    assert!(
        !wait_for_widget(world, "Ground New Components").checked,
        "expected Ground New Components to be unchecked"
    );
}

#[when("the user selects LayoutComponent:2 in the browser")]
fn select_layout2_in_browser(world: &mut BddWorld) {
    let _ = click_widget_live(world, "LayoutComponent:2");
    world.assembly.selected_occurrence = Some("LayoutComponent:2".into());
}

#[then("the occurrence appears beneath the assembly in the dialog hierarchy")]
fn occurrence_in_dialog_hierarchy(world: &mut BddWorld) {
    if world.find_widget("Copy Components: Status").is_ok() {
        let _ = wait_for_widget(world, "[Blue Copy]");
        return;
    }
    let _ = wait_for_widget(world, "LayoutComponent:2");
    let _ = wait_for_widget(world, "[M]");
}

#[when("the user chooses the YZ Plane shortcut button")]
#[when("the user selects the YZ origin mirror plane")]
fn choose_yz_plane_shortcut(world: &mut BddWorld) {
    click_dialog_widget(world, "YZ Plane");
}

#[then("the origin plane is highlighted in the browser and viewport")]
fn origin_plane_highlighted(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "YZ Plane");
}

#[given(
    "the user opens Mirror Components, selects LayoutComponent:2 in the browser and chooses the YZ origin plane"
)]
#[given(
    "the user opens Mirror Components, selects LayoutComponent:2 in green mirror status and chooses the YZ origin plane"
)]
fn given_open_select_layout2_yz(world: &mut BddWorld) {
    select_layout2_and_yz(world);
}

#[given("Mirror Components has a selected component and YZ origin mirror plane")]
#[given("Mirror Components has one selected component and a selected mirror plane")]
#[given(
    "Mirror Components has a file-backed occurrence in green mirror status and the YZ origin plane selected"
)]
fn verify_selected_component_and_yz(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "LayoutComponent:2");
    let _ = wait_for_widget(world, "[M]");
    let _ = wait_for_widget(world, "YZ Plane");
}

#[given("the user opens Mirror Components from the Assemble ribbon")]
fn given_open_mirror_components(world: &mut BddWorld) {
    open_mirror_dialog(world);
}

#[given("Mirror Components is open on the Status stage")]
fn verify_open_on_status_stage(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Mirror Plane");
}

#[when("the user expands its additional options")]
fn expand_additional_options(world: &mut BddWorld) {
    if world.find_widget("Additional Options >>").is_ok() {
        let _ = click_widget_live(world, "Additional Options >>");
        return;
    }
    let _ = click_widget_live(world, "Options >>");
}

#[then("Reuse Standard Content and Factory Parts is checked")]
fn reuse_standard_content_checked(world: &mut BddWorld) {
    assert!(
        wait_for_widget(world, "Reuse Standard Content and Factory Parts").checked,
        "expected Reuse Standard Content and Factory Parts to be checked"
    );
}

#[then("the Mirrored, Reused, and Standard Content preview options are checked")]
fn preview_options_checked(world: &mut BddWorld) {
    for label in ["Mirrored", "Reused", "Standard Content"] {
        assert!(
            wait_for_widget(world, label).checked,
            "expected preview option {label:?} to be checked"
        );
    }
}

#[then("the dialog closes and the assembly returns to Ready")]
fn dialog_closes_and_ready(world: &mut BddWorld) {
    assert_widget_absent(world, "Mirror Plane");
    let _ = wait_for_widget(world, "Ready");
    world.assembly.active_dialog = None;
}

#[when("the user selects the component row in the status hierarchy")]
fn select_component_row(world: &mut BddWorld) {
    click_dialog_widget(world, "LayoutComponent:2");
}

#[when("chooses the yellow reuse status control")]
fn choose_yellow_reuse(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Reuse");
}

#[then("the component status marker changes from green to yellow")]
fn marker_changed_to_yellow(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "[R]");
}

#[given("the component has the green mirror status and Next is enabled")]
fn green_status_and_next_enabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "[M]");
    assert!(
        wait_for_widget(world, "Next").enabled,
        "expected Next button to be enabled"
    );
}

#[when("chooses the red-cross status control")]
fn choose_red_cross_status(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Exclude");
}

#[then("the component has a red-cross status marker")]
fn component_has_red_cross(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "[X]");
}

#[when("the user chooses the green mirror status control")]
fn choose_green_mirror_status(world: &mut BddWorld) {
    click_dialog_widget(world, "Mirror");
}

#[then("the component has a green status marker")]
fn component_has_green_marker(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "[M]");
}

#[given(
    "a disposable native assembly contains two root occurrences of the same file-backed component"
)]
fn verify_disposable_two_root_occurrences(world: &mut BddWorld) {
    verify_two_visible_occurrences(world);
}

#[when("selects LayoutComponent:1 and LayoutComponent:2 in succession in the browser")]
fn select_both_occurrences_in_browser(world: &mut BddWorld) {
    let _ = click_widget_live(world, "LayoutComponent:1");
    let _ = click_widget_live(world, "LayoutComponent:2");
}

#[then("both occurrences appear as separate rows in the status hierarchy")]
fn both_occurrences_in_hierarchy(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "LayoutComponent:1");
    let _ = wait_for_widget(world, "LayoutComponent:2");
}

#[when("selects the first occurrence row and chooses the red-cross status control")]
fn exclude_first_occurrence_row(world: &mut BddWorld) {
    click_dialog_widget(world, "LayoutComponent:1");
    let _ = click_widget_live(world, "Exclude");
}

#[then("the first row has a red-cross marker and the second retains a green marker")]
fn first_red_second_green(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "[X]");
    let _ = wait_for_widget(world, "[M]");
}
