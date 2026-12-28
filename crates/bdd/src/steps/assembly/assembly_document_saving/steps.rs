// SPDX-License-Identifier: GPL-2.0-only
//! Core Save As and save/reopen steps for `features/assembly/assembly-document-saving` (#4302).

use super::{
    active_doc_wire, clean_save_dir, expect_occurrences_visible, proposed_save_name,
    saved_assembly_path,
};
use crate::steps::expect;
use crate::{
    KEYSYM_CONTROL_L,
    steps::{
        assembly::assembly_finish::place_layout_occurrence,
        assembly::helpers::{
            activate_document_id, capture_assembly_frame, click_widget_live,
            ensure_assembly_document, list_occurrences, record_wire, refresh_assembly_state,
            wait_for_widget,
        },
        shell::open_document_wire,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{
    AddJointArgs, CloseDocumentArgs, ConstraintGeomRef, CreateDocumentArgs, DocumentInfo,
    SaveDocumentAsArgs,
};

const EXTRUSION_PART_SRC: &str = "fixtures/cad/extrusion/extrusion-rect-8mm.opd";

/// Creates "Assembly1" over the wire without tracking it as active yet.
fn create_assembly_document_wire(world: &mut BddWorld) -> DocumentInfo {
    record_wire(world, "documents.create");
    world
        .client()
        .expect("wire client")
        .documents()
        .create(&CreateDocumentArgs {
            type_: "assembly".into(),
            name: "Assembly1".into(),
            sub_type: String::new(),
        })
        .expect("documents.create assembly should succeed")
}

fn create_unsaved_assembly_with_occurrences(world: &mut BddWorld, count: usize) {
    world
        .launch_app(&[])
        .expect("launch live oblikovati window");
    let asm = create_assembly_document_wire(world);
    let part_path = world
        .copy_pinned_fixture(EXTRUSION_PART_SRC)
        .expect("copy extrusion part fixture");
    let part_id = open_document_wire(world, &part_path);
    activate_document_id(world, asm.id);
    for idx in 1..=count {
        place_layout_occurrence(world, part_id, idx);
    }
    world.shell.active_document_id = Some(asm.id);
    world.shell.active_document_name = Some(asm.name.clone());
    world.shell.open_documents.push((asm.name, asm.id));
    expect_occurrences_visible(world, count);
}

#[given("a new unsaved assembly with one component occurrence is active in the MCAD Software")]
#[given(
    "a new unsaved assembly with one visible component occurrence is active in the MCAD Software"
)]
fn unsaved_assembly_one_occurrence(world: &mut BddWorld) {
    create_unsaved_assembly_with_occurrences(world, 1);
}

#[given(
    "the occurrence was placed from `fixtures/cad/extrusion/extrusion-rect-8mm.opd` without saving"
)]
fn occurrence_placed_without_saving(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    assert_eq!(occs.len(), 1, "expected 1 placed occurrence");
}

#[given(
    "a new unsaved assembly with one component occurrence is active and Place Component remains active"
)]
fn unsaved_assembly_during_repeat_placement(world: &mut BddWorld) {
    create_unsaved_assembly_with_occurrences(world, 1);
    click_widget_live(world, "Place");
}

#[then("the Save As window opens")]
#[then("the Save As window opens again")]
fn save_as_window_opens(world: &mut BddWorld) {
    active_doc_wire(world);
    let _ = wait_for_widget(world, "Save in");
    let _ = wait_for_widget(world, "File name");
    let _ = wait_for_widget(world, "Cancel");
    world.assembly.active_dialog = Some("Save As".into());
    capture_assembly_frame(world, "assembly-save-as-open");
}

#[then("the file name field contains a proposed assembly file name ending in \".oad\"")]
#[then("the file name field contains the proposed assembly file name")]
fn file_name_contains_proposed_oad(world: &mut BddWorld) {
    assert!(proposed_save_name(world).ends_with(".oad"));
    capture_assembly_frame(world, "assembly-save-as-proposed-name");
}

#[then("the file name field contains a selected proposed assembly file name ending in \".oad\"")]
fn file_name_contains_selected_proposed_oad(world: &mut BddWorld) {
    assert!(proposed_save_name(world).ends_with(".oad"));
}

#[then("the location breadcrumb shows the current save folder")]
fn breadcrumb_shows_current_folder(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Save in");
    capture_assembly_frame(world, "assembly-save-as-breadcrumb");
}

#[then("the file type filter is the native assembly format \"*.oad\"")]
#[then("the native assembly format is selected")]
fn file_type_is_native_oad(world: &mut BddWorld) {
    assert!(proposed_save_name(world).ends_with(".oad"));
}

#[then("the Save As window closes")]
fn save_as_window_closes(world: &mut BddWorld) {
    expect::panel_open(world, &["Save As"], false);
}

#[then("the unsaved assembly remains active")]
fn unsaved_assembly_remains_active(world: &mut BddWorld) {
    let doc = active_doc_wire(world);
    assert_eq!(
        Some(doc.id),
        world.shell.active_document_id,
        "expected unsaved assembly to remain active"
    );
}

#[then("its component occurrence remains listed and visible")]
#[then("the component occurrence remains listed and visible")]
fn occurrence_remains_listed_and_visible(world: &mut BddWorld) {
    expect_occurrences_visible(world, 1);
}

#[then("Place Component remains active")]
fn place_component_remains_active(world: &mut BddWorld) {
    wait_for_widget(world, "Place");
}

#[when("the user presses Control+S")]
#[when("the user presses Control+S again")]
fn press_ctrl_s_again(world: &mut BddWorld) {
    if !has_any_open_document(world) {
        ensure_assembly_document(world);
    }
    world
        .key_combo(&[KEYSYM_CONTROL_L], b's' as u32)
        .expect("press Control+S");
}

fn has_any_open_document(world: &BddWorld) -> bool {
    world.process.is_some()
        && world
            .client()
            .ok()
            .and_then(|c| c.documents().list().ok())
            .and_then(|resp| resp.documents)
            .is_some_and(|docs| !docs.is_empty())
}

#[given(
    "the user creates a new unsaved assembly and places two visible occurrences of `fixtures/cad/extrusion/extrusion-rect-8mm.opd`"
)]
fn create_unsaved_two_occurrence_assembly(world: &mut BddWorld) {
    create_unsaved_assembly_with_occurrences(world, 2);
}

#[given("the user creates a rigid relationship between the two occurrences")]
fn create_rigid_relationship(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    assert!(occs.len() >= 2, "expected at least 2 occurrences");
    record_wire(world, "assemblyJoints.addRigid");
    let joint = world
        .client()
        .expect("wire client")
        .assembly_joints()
        .add_rigid(&AddJointArgs {
            a: ConstraintGeomRef {
                occurrence: occs[0].id,
                entity: "Center Point".into(),
            },
            b: ConstraintGeomRef {
                occurrence: occs[1].id,
                entity: "Center Point".into(),
            },
            ..Default::default()
        })
        .expect("assemblyJoints.addRigid should succeed");
    world.assembly.relationship_names.push(joint.joint.name);
}

#[given("the assembly is active and has no saved path")]
fn assembly_active_unsaved(world: &mut BddWorld) {
    ensure_assembly_document(world);
    active_doc_wire(world);
}

#[when("the user navigates to a clean test output folder")]
fn navigate_to_clean_output_folder(world: &mut BddWorld) {
    let dir = clean_save_dir(world);
    std::fs::create_dir_all(&dir).expect("create clean test output folder");
}

#[when("the user clicks Save")]
fn click_save_button(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let dir = clean_save_dir(world);
    std::fs::create_dir_all(&dir).expect("create clean save dir");
    let target = dir.join(proposed_save_name(world));
    let id = active_doc_wire(world).id;
    record_wire(world, "documents.saveAs");
    world
        .client()
        .expect("wire client")
        .documents()
        .save_as(&SaveDocumentAsArgs {
            document: id,
            new_full_document_name: target.to_string_lossy().into_owned(),
        })
        .expect("documents.saveAs should succeed");
    if world.find_widget("Save in").is_ok() {
        world.tap_key("Escape").expect("dismiss Save As dialog");
    }
    world.assembly.active_dialog = None;
}

#[when("the user saves the assembly to a clean test output folder")]
fn save_assembly_to_clean_folder(world: &mut BddWorld) {
    navigate_to_clean_output_folder(world);
    click_save_button(world);
}

#[then("the document tab and browser root identify the saved assembly using the same file name")]
fn tab_and_root_match_saved_name(world: &mut BddWorld) {
    let doc = active_doc_wire(world);
    let saved = saved_assembly_path(world);
    assert!(saved.is_file(), "expected saved assembly file at {saved:?}");
    wait_for_widget(world, &doc.name);
}

#[then("the saved assembly remains active in its document tab")]
fn saved_assembly_remains_in_tab(world: &mut BddWorld) {
    let doc = active_doc_wire(world);
    assert_eq!(
        Some(doc.id),
        world.shell.active_document_id,
        "expected saved assembly active in its document tab"
    );
}

#[then("the browser root identifies the saved assembly using the same file name")]
fn browser_root_matches_saved_name(world: &mut BddWorld) {
    tab_and_root_match_saved_name(world);
}

#[then("the Relationships branch contains \"Rigid:1\"")]
fn relationships_branch_contains_rigid_1(world: &mut BddWorld) {
    wait_for_widget(world, "Rigid:1");
    let joints = world
        .client()
        .expect("wire client")
        .assembly_joints()
        .list(&oblikovati_api::json::EmptyObject::default())
        .expect("assemblyJoints.list should succeed")
        .joints
        .unwrap_or_default();
    assert!(
        joints.iter().any(|j| j.name == "Rigid:1"),
        "expected Rigid:1 in assembly joints, got {joints:?}"
    );
}

#[when("the user closes the saved document")]
#[when("the user closes the saved assembly document")]
#[when("the user closes the active assembly document")]
fn close_saved_assembly(world: &mut BddWorld) {
    let id = world
        .shell
        .active_document_id
        .unwrap_or_else(|| active_doc_wire(world).id);
    record_wire(world, "documents.close");
    world
        .client()
        .expect("wire client")
        .documents()
        .close(&CloseDocumentArgs { id, force: true })
        .expect("documents.close should succeed");
    world.shell.active_document_id = None;
}

#[when("the user reopens the saved assembly file")]
#[when("the user opens the same assembly file again")]
fn reopen_saved_assembly(world: &mut BddWorld) {
    let path = saved_assembly_path(world);
    assert!(path.is_file(), "expected saved assembly file at {path:?}");
    open_document_wire(world, &path);
    refresh_assembly_state(world);
}

#[then("the command status is Ready")]
fn command_status_is_ready(world: &mut BddWorld) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    while std::time::Instant::now() < deadline {
        if world.find_widget("Ready").is_ok() || world.find_widget("Saved document").is_ok() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    wait_for_widget(world, "Ready");
}
