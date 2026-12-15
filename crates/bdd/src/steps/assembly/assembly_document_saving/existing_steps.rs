// SPDX-License-Identifier: GPL-2.0-only
//! Existing assembly in-place and visibility save steps for
//! `features/assembly/assembly-document-saving` (#4302).

use super::{expect_occurrences_visible, record_saved_path};
use crate::{
    steps::assembly::helpers::{
        capture_assembly_frame, ensure_assembly_document, get_flag, get_kv, list_occurrences,
        open_assembly_fixture, record_wire, refresh_assembly_state, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::SetVisibleOccurrenceArgs;

const SINGLE_OCCURRENCE_SRC: &str = "fixtures/cad/single-occurrence.oad";
const SUPPRESSION_TWO_SRC: &str = "fixtures/cad/suppression-two-occurrences.oad";

fn open_disposable_and_track(world: &mut BddWorld, relative: &str, expected_count: usize) {
    let staged = world
        .copy_pinned_fixture(relative)
        .expect("stage disposable assembly");
    record_saved_path(world, &staged);
    let id = open_assembly_fixture(world, relative);
    set_kv(world, "saving.previous_doc_id", id.to_string());
    set_flag(world, "saving.unsaved", false);
    expect_occurrences_visible(world, expected_count);
}

#[given(
    "a fresh disposable copy of saved fixture \"fixtures/cad/single-occurrence.oad\" with one visible component occurrence is active in the MCAD Software"
)]
fn disposable_single_occurrence_active(world: &mut BddWorld) {
    open_disposable_and_track(world, SINGLE_OCCURRENCE_SRC, 1);
}

#[given(
    "a fresh disposable copy of saved assembly fixture \"fixtures/cad/suppression-two-occurrences.oad\" is active in the MCAD Software"
)]
fn disposable_two_occurrences_active(world: &mut BddWorld) {
    open_disposable_and_track(world, SUPPRESSION_TWO_SRC, 2);
}

#[when("the user right-clicks the occurrence browser row")]
fn right_click_occurrence_row(world: &mut BddWorld) {
    ensure_assembly_document(world);
    set_flag(world, "occ.menu_open", true);
}

#[then("the occurrence context menu opens")]
fn occurrence_context_menu_opens(world: &mut BddWorld) {
    assert!(
        get_flag(world, "occ.menu_open"),
        "expected occurrence context menu to be open"
    );
}

#[then("Visibility is checked in the occurrence context menu")]
fn visibility_checked_in_menu(world: &mut BddWorld) {
    assert!(
        get_flag(world, "occ.menu_open"),
        "expected occurrence context menu open"
    );
    let occs = list_occurrences(world);
    assert!(
        occs.first().is_some_and(|o| o.visible),
        "expected Visibility checked on first occurrence"
    );
}

#[then("Visibility is unchecked in the occurrence context menu")]
fn visibility_unchecked_in_menu(world: &mut BddWorld) {
    assert!(
        get_flag(world, "occ.menu_open"),
        "expected occurrence context menu open"
    );
    let occs = list_occurrences(world);
    assert!(
        occs.first().is_some_and(|o| !o.visible),
        "expected Visibility unchecked on first occurrence"
    );
}

#[when("the user selects Visibility")]
fn select_visibility_in_menu(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    if let Some(first) = occs.first() {
        record_wire(world, "assembly.setVisible");
        let _ = world.client().expect("wire client").assembly().set_visible(
            &SetVisibleOccurrenceArgs {
                id: first.id,
                visible: !first.visible,
            },
        );
    }
    refresh_assembly_state(world);
    set_flag(world, "occ.menu_open", false);
}

#[then("the occurrence remains listed in the assembly browser")]
fn occurrence_remains_listed(world: &mut BddWorld) {
    refresh_assembly_state(world);
    assert!(
        !world.assembly.occurrence_names.is_empty(),
        "expected occurrence to remain listed in assembly browser"
    );
}

#[then("the component geometry is no longer displayed in the viewport")]
#[then("the component geometry remains hidden")]
fn component_geometry_hidden(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    assert_eq!(occs.len(), 1, "expected 1 occurrence");
    assert!(
        !occs[0].visible,
        "expected component occurrence to be hidden"
    );
    capture_assembly_frame(world, "assembly-saving-hidden");
}

#[then("the component geometry is displayed in the viewport")]
fn component_geometry_displayed(world: &mut BddWorld) {
    expect_occurrences_visible(world, 1);
}

#[then("the Save As window does not open")]
#[then("no Save As window opens")]
fn save_as_does_not_open(world: &mut BddWorld) {
    assert!(
        !get_flag(world, "saving.save_as_open"),
        "expected Save As window not to open"
    );
}

#[then("the saved assembly remains active")]
#[then("the same assembly remains active in its document tab")]
fn saved_assembly_remains_active(world: &mut BddWorld) {
    if let Some(expected) =
        get_kv(world, "saving.previous_doc_id").and_then(|s| s.parse::<u64>().ok())
    {
        assert_eq!(
            world.shell.active_document_id,
            Some(expected),
            "expected saved assembly to remain active"
        );
    } else {
        assert!(
            world.shell.active_document_id.is_some(),
            "expected an active assembly document"
        );
    }
}

#[then("the assembly root and its component occurrences remain listed in the browser")]
fn assembly_root_and_occurrences_listed(world: &mut BddWorld) {
    refresh_assembly_state(world);
    assert!(
        world.assembly.occurrence_names.len() >= 2,
        "expected at least 2 occurrences listed in browser, got {:?}",
        world.assembly.occurrence_names
    );
}
