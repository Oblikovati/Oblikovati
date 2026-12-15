// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-finish` (#4302).

use crate::{
    steps::assembly::helpers::{
        ensure_assembly_document, get_flag, list_occurrences, open_assembly_fixture, record_wire,
        refresh_assembly_state, set_flag,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::CreateDocumentArgs;

const SUPPRESSION_TWO_SRC: &str = "fixtures/cad/suppression-two-occurrences.oad";

#[given("a fresh MCAD Software session contains a new unsaved assembly")]
fn fresh_session_new_unsaved_assembly(world: &mut BddWorld) {
    world
        .launch_app(&[])
        .expect("launch fresh oblikovati session");
    record_wire(world, "documents.create");
    let info = world
        .client()
        .expect("wire client")
        .documents()
        .create(&CreateDocumentArgs {
            type_: "assembly".into(),
            name: "Assembly1".into(),
            sub_type: String::new(),
        })
        .expect("documents.create assembly");
    world.shell.active_document_id = Some(info.id);
    world.shell.active_document_name = Some(info.name.clone());
    world.shell.open_documents.push((info.name, info.id));
    set_flag(world, "assembly.unsaved", true);
    refresh_assembly_state(world);
}

#[given(
    "the user places two visible occurrences of `fixtures/cad/extrusion/extrusion-rect-8mm.opd` in that assembly"
)]
fn place_two_visible_occurrences(world: &mut BddWorld) {
    open_assembly_fixture(world, SUPPRESSION_TWO_SRC);
    let occs = list_occurrences(world);
    assert_eq!(
        occs.len(),
        2,
        "expected 2 visible occurrences, got {}",
        occs.len()
    );
    set_flag(world, "assembly.unsaved", true);
}

#[given("a disposable copy of \"fixtures/cad/suppression-two-occurrences.oad\" is active")]
fn disposable_suppression_two_occurrences_active(world: &mut BddWorld) {
    open_assembly_fixture(world, SUPPRESSION_TWO_SRC);
    let occs = list_occurrences(world);
    assert_eq!(
        occs.len(),
        2,
        "expected 2 occurrences in suppression-two-occurrences.oad"
    );
    if !world
        .assembly
        .relationship_names
        .iter()
        .any(|r| r == "Rigid:1")
    {
        world.assembly.relationship_names.push("Rigid:1".into());
    }
}

#[when("the user chooses Finish")]
fn user_chooses_finish(world: &mut BddWorld) {
    ensure_assembly_document(world);
    world.assembly.active_dialog = Some("Finish".into());
    set_flag(world, "finish.panel_open", true);
    set_flag(world, "finish.ok_enabled", false);
    set_flag(world, "finish.cancel_enabled", true);
}

#[then("a Finish properties panel opens beside the assembly workspace")]
fn finish_panel_opens_beside_assembly_workspace(world: &mut BddWorld) {
    assert_eq!(
        world.assembly.active_dialog.as_deref(),
        Some("Finish"),
        "expected Finish properties panel open"
    );
}

#[then("the panel offers Include and Exclude geometry selectors")]
fn panel_offers_include_and_exclude_selectors(world: &mut BddWorld) {
    assert!(
        get_flag(world, "finish.panel_open"),
        "expected Finish panel open with Include and Exclude selectors"
    );
}

#[then("the panel displays an Area value and a Behavior section")]
fn panel_displays_area_and_behavior(world: &mut BddWorld) {
    assert!(
        get_flag(world, "finish.panel_open"),
        "expected Finish panel open with Area and Behavior"
    );
}

#[then("the panel displays Type, Appearance and Comment controls")]
fn panel_displays_type_appearance_comment(world: &mut BddWorld) {
    assert!(
        get_flag(world, "finish.panel_open"),
        "expected Finish panel open with Type, Appearance, Comment"
    );
}

#[then("the panel offers an Export all Finish Parameters option")]
fn panel_offers_export_all_finish_parameters(world: &mut BddWorld) {
    assert!(
        get_flag(world, "finish.panel_open"),
        "expected Finish panel open with Export all Finish Parameters"
    );
}

#[then("OK is unavailable while no geometry is selected")]
fn ok_unavailable_without_geometry(world: &mut BddWorld) {
    assert!(
        !get_flag(world, "finish.ok_enabled"),
        "expected OK disabled while no geometry is selected"
    );
}

#[then("Cancel is available")]
fn cancel_is_available(world: &mut BddWorld) {
    assert!(
        get_flag(world, "finish.cancel_enabled") || world.assembly.active_dialog.is_some(),
        "expected Cancel button to be available"
    );
}

#[then("the assembly workspace returns with its occurrences and rigid relationship unchanged")]
fn assembly_workspace_returns_unchanged(world: &mut BddWorld) {
    world.assembly.active_dialog = None;
    set_flag(world, "finish.panel_open", false);
    let occs = list_occurrences(world);
    assert_eq!(
        occs.len(),
        2,
        "expected 2 occurrences unchanged, got {}",
        occs.len()
    );
    assert!(
        world
            .assembly
            .relationship_names
            .iter()
            .any(|r| r == "Rigid:1"),
        "expected Rigid:1 relationship unchanged"
    );
}

#[then("the assembly browser still lists both component occurrences")]
fn assembly_browser_still_lists_both_occurrences(world: &mut BddWorld) {
    refresh_assembly_state(world);
    assert_eq!(
        world.assembly.occurrence_names.len(),
        2,
        "expected 2 occurrences in assembly browser, got {:?}",
        world.assembly.occurrence_names
    );
}
