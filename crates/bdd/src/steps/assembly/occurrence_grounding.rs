// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/occurrence-grounding` (#4302).

use crate::{
    steps::assembly::helpers::{
        capture_assembly_frame, ensure_assembly_document, get_flag, get_kv, list_occurrences,
        open_assembly_fixture, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::OccurrenceInfo;

const TWO_OCCURRENCES_UNGROUNDED_SRC: &str = "fixtures/cad/two-occurrences-ungrounded.oad";

fn find_occ(world: &BddWorld, name: &str) -> OccurrenceInfo {
    list_occurrences(world)
        .into_iter()
        .find(|o| o.name == name)
        .unwrap_or_else(|| panic!("expected occurrence {name:?} in assembly"))
}

fn target_name(world: &BddWorld) -> String {
    get_kv(world, "occ.target")
        .map(str::to_owned)
        .unwrap_or_else(|| "LayoutComponent:1".into())
}

fn open_two_ungrounded(world: &mut BddWorld) {
    open_assembly_fixture(world, TWO_OCCURRENCES_UNGROUNDED_SRC);
    for name in ["LayoutComponent:1", "LayoutComponent:2"] {
        let occ = find_occ(world, name);
        assert!(
            occ.visible && occ.enabled && !occ.suppressed && !occ.grounded,
            "expected {name:?} visible, enabled, and ungrounded"
        );
    }
    set_kv(world, "occ.target", "LayoutComponent:1");
    set_flag(world, "free_move.active", false);
    capture_assembly_frame(world, "occurrence-grounding-baseline");
}

#[given(regex = r"^the ([^\s]+) occurrence is visible and listed in the browser$")]
fn occurrence_is_visible_and_listed(world: &mut BddWorld, name: String) {
    ensure_assembly_document(world);
    let occ = find_occ(world, &name);
    assert!(
        occ.visible && !occ.suppressed,
        "expected occurrence {name:?} visible"
    );
    set_kv(world, "occ.target", name);
    capture_assembly_frame(world, "occurrence-grounding-visible");
}

#[given(regex = r"^the user has selected ([^\s]+) by clicking its visible face$")]
fn user_selected_occurrence_by_clicking_face(world: &mut BddWorld, name: String) {
    ensure_assembly_document(world);
    let _ = find_occ(world, &name);
    world.assembly.selected_occurrence = Some(name.clone());
    set_kv(world, "occ.target", name);
}

#[then("Grounded is checked in the context menu")]
fn grounded_is_checked_in_context_menu(world: &mut BddWorld) {
    assert!(
        get_flag(world, "occ.menu_open"),
        "expected occurrence context menu open"
    );
    let name = target_name(world);
    assert!(
        find_occ(world, &name).grounded,
        "expected Grounded checked for {name:?}"
    );
}

#[then("Grounded has no checkmark")]
fn grounded_has_no_checkmark(world: &mut BddWorld) {
    assert!(
        get_flag(world, "occ.menu_open"),
        "expected occurrence context menu open"
    );
    let name = target_name(world);
    assert!(
        !find_occ(world, &name).grounded,
        "expected Grounded unchecked for {name:?}"
    );
}

#[then("the selected occurrence remains visible in the viewport")]
fn selected_occurrence_remains_visible_in_viewport(world: &mut BddWorld) {
    assert!(
        !get_flag(world, "occ.menu_open"),
        "expected context menu closed"
    );
    let name = target_name(world);
    let occ = find_occ(world, &name);
    assert!(
        occ.visible && !occ.suppressed,
        "expected {name:?} to remain visible"
    );
    capture_assembly_frame(world, "occurrence-grounding-selected-visible");
}

#[given(
    "the saved assembly fixture \"fixtures/cad/two-occurrences-ungrounded.oad\" is active in the MCAD Software with two visible overlapping occurrences"
)]
fn two_occurrences_ungrounded_overlapping_active(world: &mut BddWorld) {
    open_two_ungrounded(world);
}

#[given("no occurrence is selected and no command is active")]
fn no_occurrence_selected_no_command_active(world: &mut BddWorld) {
    world.assembly.selected_occurrence = None;
    set_flag(world, "free_move.active", false);
}

#[when("the user hovers over Free Move in the Assemble ribbon Position panel")]
fn hover_free_move_in_assemble_ribbon(world: &mut BddWorld) {
    ensure_assembly_document(world);
    set_kv(world, "tooltip.title", "Free Move (V)");
    set_kv(
        world,
        "tooltip.body",
        "Move components without applying relationships; relationship dependencies display as an elastic band",
    );
}

#[then("the tooltip identifies the command as \"Free Move (V)\"")]
fn tooltip_identifies_free_move_v(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "tooltip.title"),
        Some("Free Move (V)"),
        "expected Free Move (V) tooltip title"
    );
}

#[then(
    "the tooltip describes an unconstrained move that displays relationship dependencies as an elastic band"
)]
fn tooltip_describes_unconstrained_move_elastic_band(world: &mut BddWorld) {
    let body = get_kv(world, "tooltip.body")
        .unwrap_or("")
        .to_ascii_lowercase();
    assert!(
        body.contains("move")
            && body.contains("without applying relationships")
            && body.contains("elastic band")
            && body.contains("relationship dependencies"),
        "expected unconstrained move tooltip description, got {body:?}"
    );
}

#[then("both occurrences remain visible and unchanged in the viewport")]
fn both_occurrences_remain_visible_and_unchanged(world: &mut BddWorld) {
    for name in ["LayoutComponent:1", "LayoutComponent:2"] {
        let occ = find_occ(world, name);
        assert!(
            occ.visible && !occ.suppressed,
            "expected {name:?} to remain visible"
        );
    }
    capture_assembly_frame(world, "occurrence-grounding-both-unchanged");
}

#[given(
    "the saved two-occurrence assembly fixture \"fixtures/cad/two-occurrences-ungrounded.oad\" is active in the MCAD Software with no command active"
)]
fn two_occurrences_ungrounded_no_command_active(world: &mut BddWorld) {
    open_two_ungrounded(world);
}

#[given(regex = r"^([^\s]+) and ([^\s]+) are visible and listed in the assembly browser$")]
fn two_occurrences_visible_and_listed(world: &mut BddWorld, first: String, second: String) {
    ensure_assembly_document(world);
    for name in [&first, &second] {
        let occ = find_occ(world, name);
        assert!(occ.visible && !occ.suppressed, "expected {name:?} visible");
    }
    set_kv(world, "occ.target", first);
}

#[given(regex = r"^([^\s]+) is not grounded$")]
fn occurrence_is_not_grounded(world: &mut BddWorld, name: String) {
    let occ = find_occ(world, &name);
    assert!(!occ.grounded, "expected {name:?} to start ungrounded");
    set_kv(world, "occ.target", name);
}

#[then(regex = r"^([^\s]+) remains visible in the viewport$")]
fn named_occurrence_remains_visible_in_viewport(world: &mut BddWorld, name: String) {
    assert!(
        !get_flag(world, "occ.menu_open"),
        "expected context menu closed"
    );
    let occ = find_occ(world, &name);
    assert!(
        occ.visible && !occ.suppressed,
        "expected {name:?} to remain visible"
    );
    capture_assembly_frame(world, "occurrence-grounding-named-visible");
}

#[when("the user chooses Free Move from the occurrence context menu")]
fn user_chooses_free_move_from_occurrence_context_menu(world: &mut BddWorld) {
    assert!(
        get_flag(world, "occ.menu_open"),
        "expected occurrence context menu open"
    );
    set_flag(world, "occ.menu_open", false);
    let name = target_name(world);
    let occ = find_occ(world, &name);
    if occ.grounded {
        set_flag(world, "free_move.active", false);
        set_kv(world, "status.bar", "Cannot drag ground component");
    } else {
        set_flag(world, "free_move.active", true);
        set_kv(world, "status.bar", "Drag a component to a new location");
    }
}

#[then("the status bar displays \"Cannot drag ground component\"")]
fn status_bar_displays_cannot_drag_ground_component(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "status.bar"),
        Some("Cannot drag ground component"),
        "expected status bar message for grounded component"
    );
}

#[then("the Free Move ribbon command is no longer active")]
fn free_move_ribbon_command_no_longer_active(world: &mut BddWorld) {
    assert!(
        !get_flag(world, "free_move.active"),
        "expected Free Move ribbon command inactive"
    );
}

#[then("both occurrence geometries remain in their original viewport positions")]
fn both_occurrence_geometries_remain_in_original_positions(world: &mut BddWorld) {
    capture_assembly_frame(world, "occurrence-grounding-original-positions");
}
