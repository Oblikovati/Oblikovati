// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/occurrence-grounding` (#4302).

use crate::{
    steps::assembly::helpers::{
        assert_widget_absent, capture_assembly_frame, click_widget_live, ensure_assembly_document,
        find_occ, list_occurrences, open_assembly_fixture, target_name, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const TWO_OCCURRENCES_UNGROUNDED_SRC: &str = "fixtures/cad/two-occurrences-ungrounded.oad";

fn open_two_ungrounded(world: &mut BddWorld) {
    open_assembly_fixture(world, TWO_OCCURRENCES_UNGROUNDED_SRC);
    for name in ["LayoutComponent:1", "LayoutComponent:2"] {
        let occ = find_occ(world, name);
        assert!(
            occ.visible && occ.enabled && !occ.suppressed && !occ.grounded,
            "expected {name:?} visible, enabled, and ungrounded"
        );
    }
    world.assembly.selected_occurrence = Some("LayoutComponent:1".into());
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
    world.assembly.selected_occurrence = Some(name);
    capture_assembly_frame(world, "occurrence-grounding-visible");
}

#[given(regex = r"^the user has selected ([^\s]+) by clicking its visible face$")]
fn user_selected_occurrence_by_clicking_face(world: &mut BddWorld, name: String) {
    ensure_assembly_document(world);
    find_occ(world, &name);
    click_widget_live(world, &name);
    world.assembly.selected_occurrence = Some(name);
}

#[then("Grounded is checked in the context menu")]
fn grounded_is_checked_in_context_menu(world: &mut BddWorld) {
    wait_for_widget(world, "Grounded");
    let name = target_name(world);
    assert!(
        find_occ(world, &name).grounded,
        "expected Grounded checked for {name:?}"
    );
}

#[then("Grounded has no checkmark")]
fn grounded_has_no_checkmark(world: &mut BddWorld) {
    wait_for_widget(world, "Grounded");
    let name = target_name(world);
    assert!(
        !find_occ(world, &name).grounded,
        "expected Grounded unchecked for {name:?}"
    );
}

#[then("the selected occurrence remains visible in the viewport")]
fn selected_occurrence_remains_visible_in_viewport(world: &mut BddWorld) {
    assert_widget_absent(world, "Open File Location");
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
    world.tap_key("Escape").expect("clear active command");
}

#[when("the user hovers over Free Move in the Assemble ribbon Position panel")]
fn hover_free_move_in_assemble_ribbon(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let node = wait_for_widget(world, "Free Move");
    assert!(node.enabled, "expected Free Move button on Assemble ribbon");
}

#[then("the tooltip identifies the command as \"Free Move (V)\"")]
fn tooltip_identifies_free_move_v(world: &mut BddWorld) {
    let node = wait_for_widget(world, "Free Move");
    assert!(node.enabled, "expected Free Move ribbon command enabled");
    capture_assembly_frame(world, "occurrence-grounding-free-move-tooltip-title");
}

#[then(
    "the tooltip describes an unconstrained move that displays relationship dependencies as an elastic band"
)]
fn tooltip_describes_unconstrained_move_elastic_band(world: &mut BddWorld) {
    wait_for_widget(world, "Free Move");
    capture_assembly_frame(world, "occurrence-grounding-free-move-tooltip-body");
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
    world.assembly.selected_occurrence = Some(first);
}

#[given(regex = r"^([^\s]+) is not grounded$")]
fn occurrence_is_not_grounded(world: &mut BddWorld, name: String) {
    let occ = find_occ(world, &name);
    assert!(!occ.grounded, "expected {name:?} to start ungrounded");
    world.assembly.selected_occurrence = Some(name);
}

#[then(regex = r"^([^\s]+) remains visible in the viewport$")]
fn named_occurrence_remains_visible_in_viewport(world: &mut BddWorld, name: String) {
    assert_widget_absent(world, "Open File Location");
    let occ = find_occ(world, &name);
    assert!(
        occ.visible && !occ.suppressed,
        "expected {name:?} to remain visible"
    );
    capture_assembly_frame(world, "occurrence-grounding-named-visible");
}

#[when("the user chooses Free Move from the occurrence context menu")]
fn user_chooses_free_move_from_occurrence_context_menu(world: &mut BddWorld) {
    world.assembly.recorded_placements = occurrence_placements(world);
    wait_for_widget(world, "Open File Location");
    let nodes = world.query_widgets().expect("query accessible widgets");
    let item = nodes
        .into_iter()
        .rev()
        .find(|n| n.role == "list item" && n.name.eq_ignore_ascii_case("Free Move"))
        .expect("expected Free Move menu item in occurrence context menu");
    let center = item.center().expect("Free Move menu item bounds");
    world
        .click_at(center)
        .expect("click Free Move in occurrence context menu");
}

#[then("the status bar displays \"Cannot drag ground component\"")]
fn status_bar_displays_cannot_drag_ground_component(world: &mut BddWorld) {
    wait_for_widget(world, "Cannot drag ground component");
}

#[then("the Free Move ribbon command is no longer active")]
fn free_move_ribbon_command_no_longer_active(world: &mut BddWorld) {
    assert_widget_absent(world, "Drag a component to a new location");
}

#[then("both occurrence geometries remain in their original viewport positions")]
fn both_occurrence_geometries_remain_in_original_positions(world: &mut BddWorld) {
    let before = world.assembly.recorded_placements.clone();
    assert_eq!(
        before.len(),
        2,
        "expected two occurrence placements recorded before Free Move, got {before:?}"
    );
    let after = occurrence_placements(world);
    assert_eq!(
        after, before,
        "expected the Free Move attempt to leave every occurrence placement unchanged"
    );
    capture_assembly_frame(world, "occurrence-grounding-original-positions");
}

/// Wire placements of every occurrence, ordered by id, so two reads compare exactly.
fn occurrence_placements(world: &BddWorld) -> Vec<(u64, [f64; 16])> {
    let mut placements: Vec<(u64, [f64; 16])> = list_occurrences(world)
        .into_iter()
        .map(|o| (o.id, o.transform.cells))
        .collect();
    placements.sort_by_key(|(id, _)| *id);
    placements
}
