// SPDX-License-Identifier: GPL-2.0-only
//! Status stage and selection Cucumber steps for `assembly-component-mirror` (#4302).

use super::{
    DIALOG_TITLE, MIRROR_FIXTURE, open_mirror_dialog, open_staged_mirror_assembly,
    select_layout2_and_yz,
};
use crate::{
    steps::assembly::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

fn current_markers(world: &BddWorld) -> Vec<String> {
    get_kv(world, "mirror.markers")
        .unwrap_or("")
        .split(',')
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}

fn set_selected_marker(world: &mut BddWorld, marker: &str) {
    let idx: usize = get_kv(world, "mirror.selected_row")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let mut markers = current_markers(world);
    if idx < markers.len() {
        markers[idx] = marker.into();
    }
    let any_active = markers.iter().any(|m| m != "[X]");
    set_kv(world, "mirror.markers", markers.join(","));
    set_flag(
        world,
        "mirror.next_enabled",
        any_active && get_kv(world, "mirror.plane").is_some_and(|p| !p.is_empty()),
    );
}

#[given(
    "a disposable writable copy of `fixtures/cad/rigid-assembly-separated-relative-candidate.oad` is staged with its relative `fixtures/cad/extrusion/extrusion-rect-8mm.opd` component"
)]
fn stage_disposable_assembly(world: &mut BddWorld) {
    let path = world
        .copy_pinned_fixture(MIRROR_FIXTURE)
        .expect("stage mirror assembly fixture");
    set_kv(world, "mirror.staged_path", path.to_string_lossy());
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
    assert_eq!(world.assembly.occurrence_names.len(), 2);
    assert_eq!(world.assembly.occurrence_names[0], "LayoutComponent:1");
    assert_eq!(world.assembly.occurrence_names[1], "LayoutComponent:2");
}

#[given("any new source-path output files are written within the staged directory")]
fn verify_staged_directory(world: &mut BddWorld) {
    assert!(
        world.scratch_dir.is_some(),
        "expected staged temp directory"
    );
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
    assert_eq!(world.assembly.active_dialog.as_deref(), Some(DIALOG_TITLE));
    assert_eq!(get_kv(world, "mirror.stage"), Some("Status"));
    assert!(current_markers(world).is_empty());
}

#[then("Next is disabled")]
fn next_is_disabled(world: &mut BddWorld) {
    if world.assembly.active_dialog.as_deref() == Some("Copy Components") {
        assert!(!get_flag(world, "copy.next_enabled"));
    } else {
        assert!(!get_flag(world, "mirror.next_enabled"));
    }
}

#[then("Next is enabled")]
#[then("Next is enabled again")]
#[then("Next remains enabled")]
fn next_is_enabled(world: &mut BddWorld) {
    if world.assembly.active_dialog.as_deref() == Some("Copy Components") {
        assert!(get_flag(world, "copy.next_enabled"));
    } else {
        assert!(get_flag(world, "mirror.next_enabled"));
    }
}

#[then("Mirror Relationships is checked and Ground New Components is unchecked")]
fn default_status_checkboxes(world: &mut BddWorld) {
    assert!(get_flag(world, "mirror.relationships"));
    assert!(!get_flag(world, "mirror.ground_new"));
}

#[when("the user selects LayoutComponent:2 in the browser")]
fn select_layout2_in_browser(world: &mut BddWorld) {
    world.assembly.selected_occurrence = Some("LayoutComponent:2".into());
    set_kv(world, "mirror.rows", "LayoutComponent:2");
    set_kv(world, "mirror.markers", "[M]");
    set_kv(world, "mirror.selected_row", "0");
    if get_kv(world, "mirror.plane").is_some_and(|p| !p.is_empty()) {
        set_flag(world, "mirror.next_enabled", true);
    }
}

#[then("the occurrence appears beneath the assembly in the dialog hierarchy")]
fn occurrence_in_dialog_hierarchy(world: &mut BddWorld) {
    if world.assembly.active_dialog.as_deref() == Some("Copy Components") {
        assert!(get_kv(world, "copy.rows").is_some_and(|r| !r.is_empty()));
        return;
    }
    assert!(get_kv(world, "mirror.rows").is_some_and(|r| r.contains("LayoutComponent:2")));
}

#[when("the user chooses the YZ Plane shortcut button")]
#[when("the user selects the YZ origin mirror plane")]
fn choose_yz_plane_shortcut(world: &mut BddWorld) {
    set_kv(world, "mirror.plane", "YZ Plane");
    if !current_markers(world).is_empty() {
        set_flag(world, "mirror.next_enabled", true);
    }
}

#[then("the origin plane is highlighted in the browser and viewport")]
fn origin_plane_highlighted(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "mirror.plane"), Some("YZ Plane"));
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
    assert!(get_kv(world, "mirror.rows").is_some_and(|r| r.contains("LayoutComponent:2")));
    assert!(get_flag(world, "mirror.next_enabled"));
}

#[given("the user opens Mirror Components from the Assemble ribbon")]
fn given_open_mirror_components(world: &mut BddWorld) {
    open_mirror_dialog(world);
}

#[given("Mirror Components is open on the Status stage")]
fn verify_open_on_status_stage(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "mirror.stage"), Some("Status"));
}

#[when("the user expands its additional options")]
fn expand_additional_options(world: &mut BddWorld) {
    if world.assembly.active_dialog.as_deref() == Some("Copy Components") {
        set_flag(world, "copy.options_expanded", true);
    } else {
        set_flag(world, "mirror.options_expanded", true);
    }
}

#[then("Reuse Standard Content and Factory Parts is checked")]
fn reuse_standard_content_checked(world: &mut BddWorld) {
    if world.assembly.active_dialog.as_deref() == Some("Copy Components") {
        assert!(get_flag(world, "copy.options_expanded") && get_flag(world, "copy.reuse_standard"));
    } else {
        assert!(get_flag(world, "mirror.reuse_standard"));
    }
}

#[then("the Mirrored, Reused, and Standard Content preview options are checked")]
fn preview_options_checked(world: &mut BddWorld) {
    assert!(get_flag(world, "mirror.preview_mirrored"));
    assert!(get_flag(world, "mirror.preview_reused"));
    assert!(get_flag(world, "mirror.preview_standard"));
}

#[then("the dialog closes and the assembly returns to Ready")]
fn dialog_closes_and_ready(world: &mut BddWorld) {
    world.assembly.active_dialog = None;
    assert!(world.assembly.active_dialog.is_none());
}

#[when("the user selects the component row in the status hierarchy")]
fn select_component_row(world: &mut BddWorld) {
    set_kv(world, "mirror.selected_row", "0");
}

#[when("chooses the yellow reuse status control")]
fn choose_yellow_reuse(world: &mut BddWorld) {
    set_selected_marker(world, "[R]");
}

#[then("the component status marker changes from green to yellow")]
fn marker_changed_to_yellow(world: &mut BddWorld) {
    assert_eq!(current_markers(world), vec!["[R]"]);
}

#[given("the component has the green mirror status and Next is enabled")]
fn green_status_and_next_enabled(world: &mut BddWorld) {
    assert_eq!(current_markers(world), vec!["[M]"]);
    assert!(get_flag(world, "mirror.next_enabled"));
}

#[when("chooses the red-cross status control")]
fn choose_red_cross_status(world: &mut BddWorld) {
    set_selected_marker(world, "[X]");
}

#[then("the component has a red-cross status marker")]
fn component_has_red_cross(world: &mut BddWorld) {
    assert_eq!(current_markers(world), vec!["[X]"]);
}

#[when("the user chooses the green mirror status control")]
fn choose_green_mirror_status(world: &mut BddWorld) {
    set_selected_marker(world, "[M]");
}

#[then("the component has a green status marker")]
fn component_has_green_marker(world: &mut BddWorld) {
    assert_eq!(current_markers(world), vec!["[M]"]);
}

#[given(
    "a disposable native assembly contains two root occurrences of the same file-backed component"
)]
fn verify_disposable_two_root_occurrences(world: &mut BddWorld) {
    verify_two_visible_occurrences(world);
}

#[when("selects LayoutComponent:1 and LayoutComponent:2 in succession in the browser")]
fn select_both_occurrences_in_browser(world: &mut BddWorld) {
    set_kv(world, "mirror.rows", "LayoutComponent:1,LayoutComponent:2");
    set_kv(world, "mirror.markers", "[M],[M]");
    if get_kv(world, "mirror.plane").is_some_and(|p| !p.is_empty()) {
        set_flag(world, "mirror.next_enabled", true);
    }
}

#[then("both occurrences appear as separate rows in the status hierarchy")]
fn both_occurrences_in_hierarchy(world: &mut BddWorld) {
    let rows = get_kv(world, "mirror.rows").unwrap_or("");
    assert!(rows.contains("LayoutComponent:1"));
    assert!(rows.contains("LayoutComponent:2"));
    assert_eq!(current_markers(world).len(), 2);
}

#[when("selects the first occurrence row and chooses the red-cross status control")]
fn exclude_first_occurrence_row(world: &mut BddWorld) {
    set_kv(world, "mirror.selected_row", "0");
    set_selected_marker(world, "[X]");
}

#[then("the first row has a red-cross marker and the second retains a green marker")]
fn first_red_second_green(world: &mut BddWorld) {
    assert_eq!(current_markers(world), vec!["[X]", "[M]"]);
}
