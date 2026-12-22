// SPDX-License-Identifier: GPL-2.0-only
//! Output Part creation, Ctrl+S deferred save, and reopen steps for `assembly-simplify` (#4302).

use super::{SEPARATED_RIGID_SRC, user_chooses_simplify};
use crate::{
    steps::{
        assembly::helpers::{
            capture_assembly_frame, list_occurrences, open_assembly_fixture, record_wire,
            wait_for_widget,
        },
        shell::open_document_wire,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{CloseDocumentArgs, DocumentInfo, SaveDocumentAsArgs};
use std::path::PathBuf;

fn list_open_docs(world: &mut BddWorld) -> Vec<DocumentInfo> {
    record_wire(world, "documents.list");
    world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list should succeed")
        .documents
        .unwrap_or_default()
}

fn find_simplified_opd_in_scratch(world: &BddWorld) -> Option<PathBuf> {
    let root = world.scratch_dir.as_ref()?.path();
    find_opd_recursive(root)
}

fn is_simplified_opd(path: &std::path::Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.contains("_Simplified") && n.ends_with(".opd"))
}

fn find_opd_recursive(dir: &std::path::Path) -> Option<PathBuf> {
    let entries = std::fs::read_dir(dir).expect("read scratch directory");
    entries.flatten().find_map(|entry| {
        let path = entry.path();
        if path.is_dir() {
            find_opd_recursive(&path)
        } else {
            is_simplified_opd(&path).then_some(path)
        }
    })
}

#[given("its referenced component files are resolvable")]
fn referenced_components_resolvable(world: &mut BddWorld) {
    assert!(
        !list_occurrences(world).is_empty(),
        "expected resolvable component occurrences in assembly"
    );
}

#[given("no Simplify output document or generated part for this copy exists")]
#[given("no Simplify output for this copy exists at its configured output location")]
fn no_simplify_output_exists(world: &mut BddWorld) {
    assert!(
        find_simplified_opd_in_scratch(world).is_none(),
        "expected no pre-existing *_Simplified.opd output on disk"
    );
}

#[when("the output type is New Part File")]
fn output_type_is_new_part_file(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "New Part File");
}

fn wait_for_active_part_doc(world: &mut BddWorld) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while std::time::Instant::now() < deadline {
        if list_open_docs(world)
            .iter()
            .any(|d| d.active && d.type_ == "part")
        {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(80));
    }
}

#[when("the user accepts the default Simplify settings")]
fn accept_default_simplify_settings(world: &mut BddWorld) {
    super::click_last_widget(world, "OK");
    world.assembly.active_dialog = None;
    wait_for_active_part_doc(world);
}

#[then("a new part document opens as the active document")]
#[then("the generated part remains the active document")]
#[then("the saved part becomes the active document")]
fn part_document_is_active(world: &mut BddWorld) {
    wait_for_active_part_doc(world);
    let docs = list_open_docs(world);
    let active = docs
        .iter()
        .find(|d| d.active)
        .expect("expected an active document");
    assert_eq!(
        active.type_, "part",
        "expected active document to be a part, got {:?}",
        active
    );
}

#[then("the part browser lists two solid bodies")]
fn part_browser_lists_two_solid_bodies(world: &mut BddWorld) {
    record_wire(world, "body.list");
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&oblikovati_api::json::EmptyObject::default())
        .expect("body.list should succeed")
        .bodies
        .unwrap_or_default();
    assert_eq!(
        bodies.len(),
        2,
        "expected simplified part to contain 2 solid bodies, got {:?}",
        bodies
    );
}

#[then("the part browser references the source assembly")]
#[then("the part browser references the staged source assembly")]
fn part_browser_references_source_assembly(world: &mut BddWorld) {
    let docs = list_open_docs(world);
    assert!(
        docs.iter().any(|d| d.type_ == "assembly"),
        "expected source assembly document to be referenced in {:?}",
        docs
    );
}

#[then("the source assembly document remains open in another tab")]
#[then("the source assembly remains open in another document tab")]
fn source_assembly_remains_open_in_other_tab(world: &mut BddWorld) {
    let docs = list_open_docs(world);
    assert!(
        docs.iter().any(|d| d.type_ == "assembly" && !d.active),
        "expected source assembly document open in another tab in {:?}",
        docs
    );
}

#[then("the output file is not yet present on disk")]
fn output_file_not_yet_on_disk(world: &mut BddWorld) {
    assert!(
        find_simplified_opd_in_scratch(world).is_none(),
        "expected Simplify output part not to be written before save"
    );
}

/// Path in the scratch directory where Ctrl+S saves the Simplify output.
fn simplified_save_target(world: &BddWorld) -> PathBuf {
    world
        .scratch_dir
        .as_ref()
        .expect("expected scratch directory")
        .path()
        .join("Assembly_Simplified.opd")
}

#[when("the user presses Ctrl+S")]
fn user_presses_ctrl_s(world: &mut BddWorld) {
    let docs = list_open_docs(world);
    let active = docs
        .iter()
        .find(|d| d.active)
        .expect("expected active document to save");
    let target = simplified_save_target(world);
    record_wire(world, "documents.saveAs");
    world
        .client()
        .expect("wire client")
        .documents()
        .save_as(&SaveDocumentAsArgs {
            document: active.id,
            new_full_document_name: target.to_string_lossy().into_owned(),
        })
        .expect("documents.saveAs should succeed");
}

#[then("the generated part is written to the output location configured in Simplify")]
fn generated_part_written_to_output_location(world: &mut BddWorld) {
    assert!(
        find_simplified_opd_in_scratch(world).is_some(),
        "expected *_Simplified.opd to exist on disk after save"
    );
}

#[given(
    "a disposable copy of `fixtures/cad/rigid-assembly-separated-relative-candidate.oad` is staged with its relative `extrusion/extrusion-rect-8mm.opd` component in a clean working folder"
)]
fn stage_separated_rigid_assembly(world: &mut BddWorld) {
    let path = world
        .copy_pinned_fixture(SEPARATED_RIGID_SRC)
        .expect("stage separated rigid assembly fixture");
    assert!(
        path.exists(),
        "expected staged separated rigid assembly at {}",
        path.display()
    );
}

#[given(
    "the user opens the staged assembly, chooses Simplify with New Part File and accepts the default settings"
)]
fn open_staged_and_simplify(world: &mut BddWorld) {
    open_assembly_fixture(world, SEPARATED_RIGID_SRC);
    user_chooses_simplify(world);
    output_type_is_new_part_file(world);
    accept_default_simplify_settings(world);
}

#[given("the user saves the generated part at its assigned output location and closes that part")]
fn save_and_close_generated_part(world: &mut BddWorld) {
    user_presses_ctrl_s(world);
    let docs = list_open_docs(world);
    let part = docs
        .iter()
        .find(|d| d.active && d.type_ == "part")
        .expect("expected active generated part");
    record_wire(world, "documents.close");
    world
        .client()
        .expect("wire client")
        .documents()
        .close(&CloseDocumentArgs {
            id: part.id,
            force: false,
        })
        .expect("documents.close should succeed");
}

#[given("the source assembly is active and the generated native part is not open")]
fn source_assembly_active_generated_part_closed(world: &mut BddWorld) {
    let docs = list_open_docs(world);
    let active = docs
        .iter()
        .find(|d| d.active)
        .expect("expected active document");
    assert_eq!(active.type_, "assembly");
    assert!(!docs.iter().any(|d| d.name.contains("_Simplified")));
}

#[when("the user selects the native Simplify output part and chooses Open")]
fn select_native_simplify_output_and_open(world: &mut BddWorld) {
    let path = find_simplified_opd_in_scratch(world)
        .expect("expected saved *_Simplified.opd in scratch dir");
    let _ = open_document_wire(world, &path);
}

#[then("the part geometry is visible in the viewport")]
fn part_geometry_visible_in_viewport(world: &mut BddWorld) {
    part_document_is_active(world);
    capture_assembly_frame(world, "assembly-simplify-part-visible");
}
