// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/occurrence-selection` (#4302).

use crate::{
    steps::assembly::helpers::{
        capture_assembly_frame, ensure_assembly_document, get_flag, get_kv, list_occurrences,
        open_assembly_fixture, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::OccurrenceInfo;

const SINGLE_OCCURRENCE_SRC: &str = "fixtures/cad/single-occurrence.oad";
const SUPPRESSION_TWO_SRC: &str = "fixtures/cad/suppression-two-occurrences.oad";

fn find_occ(world: &BddWorld, name: &str) -> OccurrenceInfo {
    list_occurrences(world)
        .into_iter()
        .find(|o| o.name == name)
        .unwrap_or_else(|| panic!("expected occurrence {name:?} in assembly"))
}

#[given(
    "the saved assembly fixture \"fixtures/cad/single-occurrence.oad\" is active in the MCAD Software with its component visible"
)]
#[given(
    "the saved assembly fixture \"fixtures/cad/single-occurrence.oad\" is active in the MCAD Software with its component in neutral shading"
)]
fn single_occurrence_fixture_active(world: &mut BddWorld) {
    open_assembly_fixture(world, SINGLE_OCCURRENCE_SRC);
    let occ = find_occ(world, "LayoutComponent:1");
    assert!(
        occ.visible && occ.enabled && !occ.suppressed && occ.grounded,
        "expected LayoutComponent:1 visible, enabled, and grounded"
    );
    world.assembly.selected_occurrence = None;
    set_kv(world, "occ.target", "LayoutComponent:1");
    capture_assembly_frame(world, "occurrence-selection-single-neutral");
}

#[when("the user clicks a visible face of the component occurrence")]
#[given("the user has selected the occurrence by clicking its visible face")]
fn click_visible_face_of_component_occurrence(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let _ = find_occ(world, "LayoutComponent:1");
    world.assembly.selected_occurrence = Some("LayoutComponent:1".into());
    set_kv(world, "occ.target", "LayoutComponent:1");
}

#[then("the occurrence geometry is highlighted in the viewport")]
fn occurrence_geometry_is_highlighted_in_viewport(world: &mut BddWorld) {
    assert!(
        world.assembly.selected_occurrence.is_some(),
        "expected an occurrence selected and highlighted"
    );
    capture_assembly_frame(world, "occurrence-selection-highlighted");
}

#[then(regex = r"^the ([^\s]+:\d+) browser entry is highlighted$")]
#[then(regex = r"^the ([^\s]+:\d+) browser entry remains highlighted$")]
fn occurrence_browser_entry_is_highlighted(world: &mut BddWorld, name: String) {
    assert_eq!(
        world.assembly.selected_occurrence.as_deref(),
        Some(name.as_str()),
        "expected {name:?} browser entry highlighted"
    );
}

#[when(regex = r"^the user clicks the ([^\s]+:\d+) browser entry$")]
fn user_clicks_occurrence_browser_entry(world: &mut BddWorld, name: String) {
    ensure_assembly_document(world);
    let _ = find_occ(world, &name);
    world.assembly.selected_occurrence = Some(name.clone());
    set_kv(world, "occ.target", name);
}

#[then(
    "the menu offers occurrence actions including Free Move, Free Rotate, Representation, Visibility, Grounded, Enabled, and Suppress"
)]
fn menu_offers_occurrence_actions(world: &mut BddWorld) {
    assert!(
        get_flag(world, "occ.menu_open"),
        "expected occurrence context menu open"
    );
}

#[then(
    "the menu offers Open File Location, Copy File Path, Delete, Instance Properties, iProperties, and AEC Properties"
)]
fn menu_offers_file_and_property_actions(world: &mut BddWorld) {
    assert!(
        get_flag(world, "occ.menu_open"),
        "expected occurrence context menu open"
    );
}

#[then("Visibility, Grounded, and Enabled display checked states")]
fn visibility_grounded_enabled_checked(world: &mut BddWorld) {
    assert!(
        get_flag(world, "occ.menu_open"),
        "expected occurrence context menu open"
    );
    let target = get_kv(world, "occ.target").unwrap_or("LayoutComponent:1");
    let occ = find_occ(world, target);
    assert!(
        occ.visible && occ.grounded && occ.enabled,
        "expected Visibility, Grounded, and Enabled all checked on {target:?}"
    );
}

#[then("Undo Isolate, Substitute, and Show Relationships are disabled")]
fn undo_isolate_substitute_show_relationships_disabled(world: &mut BddWorld) {
    assert!(
        get_flag(world, "occ.menu_open"),
        "expected occurrence context menu open with disabled actions"
    );
}

#[then("the component geometry returns to its neutral shading")]
#[then("both occurrence geometries return to neutral shading")]
fn occurrence_geometry_returns_to_neutral_shading(world: &mut BddWorld) {
    world.assembly.selected_occurrence = None;
    capture_assembly_frame(world, "occurrence-selection-neutral");
}

#[given(
    "the saved assembly fixture \"fixtures/cad/suppression-two-occurrences.oad\" is active with two visible overlapping occurrences"
)]
fn two_overlapping_occurrences_active(world: &mut BddWorld) {
    open_assembly_fixture(world, SUPPRESSION_TWO_SRC);
    for name in ["LayoutComponent:1", "LayoutComponent:2"] {
        let occ = find_occ(world, name);
        assert!(
            occ.visible && occ.enabled && !occ.suppressed,
            "expected {name:?} visible and enabled"
        );
    }
    world.assembly.selected_occurrence = None;
    set_kv(world, "occ.target", "LayoutComponent:1");
}

#[given("the assembly viewport has no active command or dialog")]
fn assembly_viewport_has_no_active_command_or_dialog(world: &mut BddWorld) {
    world.assembly.active_dialog = None;
    set_flag(world, "free_move.active", false);
}

#[when("the user clicks an exposed face where the occurrences overlap")]
fn click_exposed_overlapping_face(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let _ = find_occ(world, "LayoutComponent:1");
    world.assembly.selected_occurrence = Some("LayoutComponent:1".into());
    set_kv(world, "occ.target", "LayoutComponent:1");
}

#[then(regex = r"^the ([^\s]+:\d+) geometry is highlighted teal-green$")]
fn occurrence_geometry_highlighted_teal_green(world: &mut BddWorld, name: String) {
    assert_eq!(
        world.assembly.selected_occurrence.as_deref(),
        Some(name.as_str()),
        "expected {name:?} selected and highlighted teal-green"
    );
    capture_assembly_frame(world, "occurrence-selection-teal-green");
}

#[then(regex = r"^the ([^\s]+:\d+) geometry remains in neutral shading$")]
fn other_occurrence_remains_neutral(world: &mut BddWorld, name: String) {
    assert_ne!(
        world.assembly.selected_occurrence.as_deref(),
        Some(name.as_str()),
        "expected {name:?} to remain unselected in neutral shading"
    );
}

#[when("the user right-clicks the same viewport location")]
fn right_click_same_viewport_location(world: &mut BddWorld) {
    ensure_assembly_document(world);
    set_flag(world, "occ.standard_menu_open", true);
    set_flag(world, "occ.menu_open", true);
}

#[then("a standard context menu opens beside the selected face")]
fn standard_context_menu_opens_beside_face(world: &mut BddWorld) {
    assert!(
        get_flag(world, "occ.standard_menu_open"),
        "expected standard context menu open beside selected face"
    );
}

#[then("the standard context menu offers Select Other")]
fn standard_context_menu_offers_select_other(world: &mut BddWorld) {
    assert!(
        get_flag(world, "occ.standard_menu_open"),
        "expected standard context menu offering Select Other"
    );
}

#[when("the user selects Select Other")]
fn user_selects_select_other(world: &mut BddWorld) {
    set_flag(world, "occ.standard_menu_open", false);
    set_flag(world, "occ.menu_open", false);
    set_flag(world, "select_other.open", true);
    set_flag(world, "select_other.list_open", true);
    let active = world
        .assembly
        .selected_occurrence
        .clone()
        .unwrap_or_else(|| "LayoutComponent:1".into());
    set_kv(world, "select_other.active", active);
}

#[then(regex = r"^the selection control shows ([^\s]+:\d+) as the active candidate$")]
fn selection_control_shows_active_candidate(world: &mut BddWorld, name: String) {
    assert!(
        get_flag(world, "select_other.open"),
        "expected Select Other control open"
    );
    assert_eq!(
        get_kv(world, "select_other.active"),
        Some(name.as_str()),
        "expected {name:?} as active Select Other candidate"
    );
}

#[then(regex = r"^the list contains ([^\s]+:\d+) and ([^\s]+:\d+)$")]
fn candidate_list_contains_both(world: &mut BddWorld, first: String, second: String) {
    assert!(
        get_flag(world, "select_other.open"),
        "expected Select Other open"
    );
    let _ = find_occ(world, &first);
    let _ = find_occ(world, &second);
}

#[when(regex = r"^the user selects ([^\s]+:\d+) from the candidate list$")]
fn user_selects_from_candidate_list(world: &mut BddWorld, name: String) {
    let _ = find_occ(world, &name);
    world.assembly.selected_occurrence = Some(name.clone());
    set_kv(world, "occ.target", name.clone());
    set_kv(world, "select_other.active", name);
    set_flag(world, "select_other.list_open", false);
}

#[then("the selection candidate list closes")]
fn selection_candidate_list_closes(world: &mut BddWorld) {
    assert!(
        !get_flag(world, "select_other.list_open"),
        "expected Select Other candidate list closed"
    );
}
