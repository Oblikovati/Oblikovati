// SPDX-License-Identifier: GPL-2.0-only
//! Live multi-document tab switching and rigid relationship steps for
//! `features/assembly/assembly-document-basics` (#4302).

use crate::{
    KEYSYM_CONTROL_L, KEYSYM_SHIFT_L,
    steps::assembly::helpers::{
        activate_document_id, capture_assembly_frame, find_open_doc_id, list_occurrences,
        open_assembly_fixture, open_second_assembly_fixture, record_wire, refresh_assembly_state,
        wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{AddJointArgs, ConstraintGeomRef, DocumentInfo, OpenDocumentArgs};

const KEYSYM_TAB: u32 = 0xFF09;

fn wait_active_doc_change(world: &mut BddWorld, previous_id: u64) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    while std::time::Instant::now() < deadline {
        let current = active_doc_id_wire(world);
        if current != previous_id {
            world.shell.active_document_id = Some(current);
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    // The same keys switch parts and drawings, which have no occurrences.
    if crate::steps::shell::live_shell::active_document_type(world).as_deref() == Some("assembly") {
        refresh_assembly_state(world);
    }
}

fn distinct_open_doc_ids(world: &BddWorld) -> Vec<u64> {
    let mut ids = Vec::new();
    for (_, id) in &world.shell.open_documents {
        if !ids.contains(id) {
            ids.push(*id);
        }
    }
    ids
}

fn nth_doc_id(world: &BddWorld, index: usize) -> u64 {
    let ids = distinct_open_doc_ids(world);
    ids.get(index)
        .copied()
        .unwrap_or_else(|| panic!("expected open document at index {index} in {ids:?}"))
}

fn list_open_docs_wire(world: &BddWorld) -> Vec<DocumentInfo> {
    world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list should succeed")
        .documents
        .unwrap_or_default()
}

fn active_doc_id_wire(world: &BddWorld) -> u64 {
    list_open_docs_wire(world)
        .into_iter()
        .find(|d| d.active)
        .expect("expected an active document")
        .id
}

#[given(expr = "the saved fixtures {string} and {string} are open in the MCAD Software")]
fn given_two_assemblies_open(world: &mut BddWorld, first_rel: String, second_rel: String) {
    let first_id = open_assembly_fixture(world, &first_rel);
    open_second_assembly_fixture(world, &second_rel);
    activate_document_id(world, first_id);
}

#[given(expr = "{string} is active")]
fn given_named_document_active(world: &mut BddWorld, name: String) {
    let id = find_open_doc_id(world, &name);
    activate_document_id(world, id);
    assert_eq!(active_doc_id_wire(world), id);
}

#[when(expr = "the user selects the {string} document tab")]
fn when_select_document_tab(world: &mut BddWorld, name: String) {
    let id = find_open_doc_id(world, &name);
    activate_document_id(world, id);
}

#[then(expr = "{string} becomes active")]
fn then_named_document_active(world: &mut BddWorld, name: String) {
    let expected_id = find_open_doc_id(world, &name);
    assert_eq!(
        active_doc_id_wire(world),
        expected_id,
        "expected {name} to be active"
    );
    refresh_assembly_state(world);
}

#[then(expr = "the assembly browser lists {string}")]
fn then_assembly_browser_lists(world: &mut BddWorld, expected: String) {
    refresh_assembly_state(world);
    assert!(
        world
            .assembly
            .occurrence_names
            .iter()
            .any(|n| n == &expected),
        "expected assembly browser to list {expected:?}, got {:?}",
        world.assembly.occurrence_names
    );
}

#[then(expr = "the {string} document remains open")]
fn then_document_remains_open(world: &mut BddWorld, name: String) {
    let expected_id = find_open_doc_id(world, &name);
    let docs = list_open_docs_wire(world);
    assert!(
        docs.iter().any(|d| d.id == expected_id),
        "expected document {name:?} (id={expected_id}) to remain open"
    );
}

/// Records and sends a visible `documents.open` for `path`.
fn open_visible_document_wire(world: &mut BddWorld, path: &std::path::Path) -> DocumentInfo {
    record_wire(world, "documents.open");
    world
        .client()
        .expect("wire client")
        .documents()
        .open(&OpenDocumentArgs {
            full_document_name: path.to_string_lossy().into_owned(),
            visible: true,
            ..Default::default()
        })
        .expect("documents.open visible assembly should succeed")
}

fn open_visible_assembly_tab(world: &mut BddWorld, relative: &str) -> u64 {
    let path = world
        .copy_pinned_fixture(relative)
        .unwrap_or_else(|e| panic!("copy pinned fixture {relative}: {e}"));
    let info = open_visible_document_wire(world, &path);
    let label = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(relative)
        .to_owned();
    world.shell.active_document_id = Some(info.id);
    world.shell.active_document_name = Some(label.clone());
    world.shell.open_documents.push((label, info.id));
    refresh_assembly_state(world);
    info.id
}

#[given(
    "disposable copies of `fixtures/cad/single-occurrence.oad` and `fixtures/cad/rigid-assembly-separated-relative-candidate.oad` are open in adjacent tabs in that order"
)]
#[given(
    "disposable copies of \"fixtures/cad/single-occurrence.oad\" and \"fixtures/cad/rigid-assembly-separated-relative-candidate.oad\" are open in adjacent tabs in that order"
)]
fn disposable_adjacent_assemblies_open(world: &mut BddWorld) {
    world.recycle_app();
    world.shell.open_documents.clear();
    world
        .launch_app(&[])
        .expect("launch live oblikovati window");
    open_visible_assembly_tab(world, "fixtures/cad/single-occurrence.oad");
    open_visible_assembly_tab(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
}

#[given("their relative `extrusion/extrusion-rect-8mm.opd` component is staged")]
fn verify_relative_component_staged(world: &mut BddWorld) {
    let staged = world
        .pinned_fixture("fixtures/cad/extrusion/extrusion-rect-8mm.opd")
        .expect("staged relative extrusion component");
    assert!(staged.is_file(), "expected staged component at {staged:?}");
}

fn add_rigid_joint_wire(world: &mut BddWorld, first_id: u64, second_id: u64) -> String {
    record_wire(world, "assemblyJoints.addRigid");
    let args = AddJointArgs {
        a: ConstraintGeomRef {
            occurrence: first_id,
            entity: "Center Point".into(),
        },
        b: ConstraintGeomRef {
            occurrence: second_id,
            entity: "Center Point".into(),
        },
        ..Default::default()
    };
    world
        .client()
        .expect("wire client")
        .assembly_joints()
        .add_rigid(&args)
        .expect("assemblyJoints.addRigid should succeed")
        .joint
        .name
}

#[given("the user creates a rigid relationship between the second assembly's two occurrences")]
fn create_rigid_relationship_on_second_assembly(world: &mut BddWorld) {
    let second_id = nth_doc_id(world, 1);
    activate_document_id(world, second_id);
    let occs = list_occurrences(world);
    assert!(occs.len() >= 2, "expected at least 2 occurrences");
    let name = add_rigid_joint_wire(world, occs[0].id, occs[1].id);
    world.assembly.relationship_names.push(name);
}

#[given("the second assembly is named \"RigidAssembly\"")]
fn verify_second_assembly_named_rigid(world: &mut BddWorld) {
    let second_id = nth_doc_id(world, 1);
    world
        .shell
        .open_documents
        .push(("RigidAssembly".into(), second_id));
}

#[given("the first assembly is active")]
fn first_assembly_is_active(world: &mut BddWorld) {
    let first_id = nth_doc_id(world, 0);
    activate_document_id(world, first_id);
    assert_eq!(active_doc_id_wire(world), first_id);
}

fn focus_viewport_center(world: &mut BddWorld) {
    if let Some(win) = world.shell.os_window.as_ref() {
        let [wx, wy, ww, wh] = win.bounds;
        world
            .click_at([wx.saturating_add(ww / 2), wy.saturating_add(wh / 2)])
            .expect("focus viewport before tab switch");
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

#[when("the user presses Control+Tab")]
fn user_presses_control_tab(world: &mut BddWorld) {
    let prev = active_doc_id_wire(world);
    focus_viewport_center(world);
    world
        .key_combo(&[KEYSYM_CONTROL_L], KEYSYM_TAB)
        .expect("press Control+Tab");
    wait_active_doc_change(world, prev);
}

#[when("the user presses Control+Shift+Tab")]
fn user_presses_control_shift_tab(world: &mut BddWorld) {
    let prev = active_doc_id_wire(world);
    focus_viewport_center(world);
    world
        .key_combo(&[KEYSYM_CONTROL_L, KEYSYM_SHIFT_L], KEYSYM_TAB)
        .expect("press Control+Shift+Tab");
    wait_active_doc_change(world, prev);
}

#[then("the second assembly becomes active")]
fn second_assembly_becomes_active(world: &mut BddWorld) {
    let second_id = nth_doc_id(world, 1);
    assert_eq!(
        active_doc_id_wire(world),
        second_id,
        "expected second assembly to be active"
    );
}

#[then("the first assembly becomes active again")]
fn first_assembly_becomes_active_again(world: &mut BddWorld) {
    let first_id = nth_doc_id(world, 0);
    assert_eq!(
        active_doc_id_wire(world),
        first_id,
        "expected first assembly to be active again"
    );
}

#[then("the assembly browser shows \"Rigid:1\" and two component occurrences")]
fn browser_shows_rigid_and_two_occurrences(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    assert_eq!(
        occs.len(),
        2,
        "expected 2 component occurrences, got {}",
        occs.len()
    );
    wait_for_widget(world, "Rigid:1");
}

#[then("the assembly browser lists two component occurrences")]
fn browser_lists_two_occurrences(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    assert_eq!(
        occs.len(),
        2,
        "expected 2 component occurrences, got {}",
        occs.len()
    );
}

#[then("its assembly browser lists one component occurrence")]
fn browser_lists_one_occurrence(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    assert_eq!(
        occs.len(),
        1,
        "expected 1 component occurrence, got {}",
        occs.len()
    );
}

#[then("the viewport displays both component occurrences")]
#[then("both separated component occurrences are visible in the viewport")]
fn viewport_displays_both_occurrences(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    assert_eq!(
        occs.len(),
        2,
        "expected 2 component occurrences, got {}",
        occs.len()
    );
    capture_assembly_frame(world, "assembly-two-occurrences");
}

#[then("\"RigidAssembly\" remains open")]
#[then("the second assembly remains open")]
fn second_assembly_remains_open(world: &mut BddWorld) {
    let second_id = nth_doc_id(world, 1);
    let docs = list_open_docs_wire(world);
    assert!(
        docs.iter().any(|d| d.id == second_id),
        "expected second assembly (id={second_id}) to remain open"
    );
}

#[then("the first assembly remains open")]
fn first_assembly_remains_open(world: &mut BddWorld) {
    let first_id = nth_doc_id(world, 0);
    let docs = list_open_docs_wire(world);
    assert!(
        docs.iter().any(|d| d.id == first_id),
        "expected first assembly (id={first_id}) to remain open"
    );
}
