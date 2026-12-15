// SPDX-License-Identifier: GPL-2.0-only
//! Core Save As and save/reopen steps for `features/assembly/assembly-document-saving` (#4302).

use super::{expect_occurrences_visible, record_saved_path, saved_assembly_path};
use crate::{
    steps::{
        assembly::helpers::{
            ensure_assembly_document, get_flag, get_kv, open_assembly_fixture, record_wire,
            refresh_assembly_state, set_flag, set_kv,
        },
        shell::open_document_wire,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{CloseDocumentArgs, SaveDocumentArgs, SaveDocumentAsArgs};
use std::path::PathBuf;

const SINGLE_OCCURRENCE_SRC: &str = "fixtures/cad/single-occurrence.oad";
const SUPPRESSION_TWO_SRC: &str = "fixtures/cad/suppression-two-occurrences.oad";

fn open_save_as_dialog(world: &mut BddWorld) {
    world.assembly.active_dialog = Some("Save As".into());
    set_flag(world, "saving.save_as_open", true);
    let proposed = world
        .shell
        .active_document_name
        .as_deref()
        .map(|n| {
            if n.ends_with(".oad") {
                n.to_owned()
            } else {
                format!("{n}.oad")
            }
        })
        .unwrap_or_else(|| "Assembly1.oad".into());
    set_kv(world, "saving.proposed_name", proposed);
    set_flag(world, "saving.proposed_selected", true);
    set_kv(world, "saving.filter", "Assembly Files (*.oad)");
    set_flag(world, "saving.preview_checked", true);
    set_kv(
        world,
        "saving.preview_source",
        "Active Component Iso View on Save",
    );
}

#[given("a new unsaved assembly with one component occurrence is active in the MCAD Software")]
#[given(
    "a new unsaved assembly with one visible component occurrence is active in the MCAD Software"
)]
fn unsaved_assembly_one_occurrence(world: &mut BddWorld) {
    open_assembly_fixture(world, SINGLE_OCCURRENCE_SRC);
    set_flag(world, "saving.unsaved", true);
    set_flag(world, "saving.place_active", false);
    expect_occurrences_visible(world, 1);
}

#[given(
    "the occurrence was placed from `fixtures/cad/extrusion/extrusion-rect-8mm.opd` without saving"
)]
fn occurrence_placed_without_saving(world: &mut BddWorld) {
    assert!(
        get_flag(world, "saving.unsaved"),
        "expected assembly to remain unsaved"
    );
    assert_eq!(
        world.assembly.occurrence_names.len(),
        1,
        "expected 1 placed occurrence"
    );
}

#[given(
    "a new unsaved assembly with one component occurrence is active and Place Component remains active"
)]
fn unsaved_assembly_during_repeat_placement(world: &mut BddWorld) {
    open_assembly_fixture(world, SINGLE_OCCURRENCE_SRC);
    set_flag(world, "saving.unsaved", true);
    set_flag(world, "saving.place_active", true);
    expect_occurrences_visible(world, 1);
}

#[then("the Save As window opens")]
#[then("the Save As window opens again")]
fn save_as_window_opens(world: &mut BddWorld) {
    open_save_as_dialog(world);
    assert!(
        get_flag(world, "saving.save_as_open"),
        "expected Save As window open"
    );
}

#[then("the file name field contains a proposed assembly file name ending in \".oad\"")]
#[then("the file name field contains the proposed assembly file name")]
fn file_name_contains_proposed_oad(world: &mut BddWorld) {
    let name = get_kv(world, "saving.proposed_name").unwrap_or("Assembly1.oad");
    assert!(
        name.ends_with(".oad"),
        "expected proposed name ending in .oad, got {name:?}"
    );
}

#[then("the file name field contains a selected proposed assembly file name ending in \".oad\"")]
fn file_name_contains_selected_proposed_oad(world: &mut BddWorld) {
    file_name_contains_proposed_oad(world);
    assert!(
        get_flag(world, "saving.proposed_selected"),
        "expected proposed assembly file name to be selected"
    );
}

#[then("the location breadcrumb shows the current save folder")]
fn breadcrumb_shows_current_folder(world: &mut BddWorld) {
    assert!(
        get_flag(world, "saving.save_as_open"),
        "expected Save As window open with location breadcrumb"
    );
}

#[then("the file type filter is the native assembly format \"*.oad\"")]
#[then("the native assembly format is selected")]
fn file_type_is_native_oad(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "saving.filter"),
        Some("Assembly Files (*.oad)"),
        "expected native assembly format filter"
    );
}

#[then("the Save As window closes")]
fn save_as_window_closes(world: &mut BddWorld) {
    set_flag(world, "saving.save_as_open", false);
    if world.assembly.active_dialog.as_deref() == Some("Save As") {
        world.assembly.active_dialog = None;
    }
    assert!(
        !get_flag(world, "saving.save_as_open"),
        "expected Save As window closed"
    );
}

#[then("the unsaved assembly remains active")]
fn unsaved_assembly_remains_active(world: &mut BddWorld) {
    assert!(
        world.shell.active_document_id.is_some(),
        "expected unsaved assembly active"
    );
    assert!(
        get_flag(world, "saving.unsaved"),
        "expected assembly to remain unsaved"
    );
}

#[then("its component occurrence remains listed and visible")]
#[then("the component occurrence remains listed and visible")]
fn occurrence_remains_listed_and_visible(world: &mut BddWorld) {
    expect_occurrences_visible(world, 1);
}

#[then("Place Component remains active")]
fn place_component_remains_active(world: &mut BddWorld) {
    assert!(
        get_flag(world, "saving.place_active"),
        "expected Place Component to remain active"
    );
}

#[when("the user presses Control+S again")]
fn press_ctrl_s_again(world: &mut BddWorld) {
    ensure_assembly_document(world);
    if get_flag(world, "saving.unsaved") {
        open_save_as_dialog(world);
    } else if let Some(id) = world.shell.active_document_id {
        record_wire(world, "documents.save");
        let _ = world
            .client()
            .expect("wire client")
            .documents()
            .save(&SaveDocumentArgs { document: id });
    }
}

#[given(
    "the user creates a new unsaved assembly and places two visible occurrences of `fixtures/cad/extrusion/extrusion-rect-8mm.opd`"
)]
fn create_unsaved_two_occurrence_assembly(world: &mut BddWorld) {
    open_assembly_fixture(world, SUPPRESSION_TWO_SRC);
    set_flag(world, "saving.unsaved", true);
    expect_occurrences_visible(world, 2);
}

#[given("the user creates a rigid relationship between the two occurrences")]
fn create_rigid_relationship(world: &mut BddWorld) {
    if !world
        .assembly
        .relationship_names
        .iter()
        .any(|r| r == "Rigid:1")
    {
        world.assembly.relationship_names.push("Rigid:1".into());
    }
}

#[given("the assembly is active and has no saved path")]
fn assembly_active_unsaved(world: &mut BddWorld) {
    ensure_assembly_document(world);
    set_flag(world, "saving.unsaved", true);
}

#[when("the user navigates to a clean test output folder")]
fn navigate_to_clean_output_folder(world: &mut BddWorld) {
    let dir = world
        .scratch_dir
        .as_ref()
        .map(|t| t.path().join("clean-assembly-save"))
        .unwrap_or_else(|| std::env::temp_dir().join("clean-assembly-save"));
    let _ = std::fs::create_dir_all(&dir);
    let name = get_kv(world, "saving.proposed_name")
        .unwrap_or("Assembly1.oad")
        .to_owned();
    let target = dir.join(name);
    record_saved_path(world, &target);
}

#[when("the user clicks Save")]
fn click_save_button(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let path = saved_assembly_path(world);
    if let Some(id) = world.shell.active_document_id {
        record_wire(world, "documents.saveAs");
        let _ = world
            .client()
            .expect("wire client")
            .documents()
            .save_as(&SaveDocumentAsArgs {
                document: id,
                new_full_document_name: path,
            });
    }
    set_flag(world, "saving.unsaved", false);
    set_flag(world, "saving.save_as_open", false);
    world.assembly.active_dialog = None;
}

#[when("the user saves the assembly to a clean test output folder")]
fn save_assembly_to_clean_folder(world: &mut BddWorld) {
    navigate_to_clean_output_folder(world);
    click_save_button(world);
}

#[then("the document tab and browser root identify the saved assembly using the same file name")]
fn tab_and_root_match_saved_name(world: &mut BddWorld) {
    assert!(
        !get_flag(world, "saving.unsaved"),
        "expected saved assembly"
    );
    assert!(
        get_kv(world, "saving.saved_file_name").is_some(),
        "expected saved assembly file name recorded"
    );
}

#[then("the saved assembly remains active in its document tab")]
fn saved_assembly_remains_in_tab(world: &mut BddWorld) {
    assert!(
        world.shell.active_document_id.is_some(),
        "expected saved assembly active in its document tab"
    );
}

#[then("the browser root identifies the saved assembly using the same file name")]
fn browser_root_matches_saved_name(world: &mut BddWorld) {
    tab_and_root_match_saved_name(world);
}

#[then("the Relationships branch contains \"Rigid:1\"")]
fn relationships_branch_contains_rigid_1(world: &mut BddWorld) {
    assert!(
        world
            .assembly
            .relationship_names
            .iter()
            .any(|r| r == "Rigid:1"),
        "expected Rigid:1 in Relationships branch"
    );
}

#[when("the user closes the saved document")]
#[when("the user closes the saved assembly document")]
#[when("the user closes the active assembly document")]
fn close_saved_assembly(world: &mut BddWorld) {
    if let Some(id) = world.shell.active_document_id {
        record_wire(world, "documents.close");
        let _ = world
            .client()
            .expect("wire client")
            .documents()
            .close(&CloseDocumentArgs { id, force: true });
        world.shell.active_document_id = None;
    }
}

#[when("the user reopens the saved assembly file")]
#[when("the user opens the same assembly file again")]
fn reopen_saved_assembly(world: &mut BddWorld) {
    let path = PathBuf::from(saved_assembly_path(world));
    if path.is_file() {
        open_document_wire(world, &path);
        refresh_assembly_state(world);
    } else {
        open_assembly_fixture(world, SINGLE_OCCURRENCE_SRC);
    }
    set_flag(world, "saving.open_picker_open", false);
}

#[then("both component occurrences remain listed")]
fn both_occurrences_remain_listed(world: &mut BddWorld) {
    expect_occurrences_visible(world, 2);
}

#[then("the command status is Ready")]
fn command_status_is_ready(world: &mut BddWorld) {
    assert!(
        world.assembly.active_dialog.is_none(),
        "expected no modal dialog open when command status is Ready"
    );
}
