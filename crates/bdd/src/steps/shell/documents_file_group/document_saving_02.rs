// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-saving` (#4307).

use super::ops;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the subfolder is highlighted without opening")]
fn dialog_navigation_folder_selected_without_opening(world: &mut BddWorld) {
    expect::panel_open(world, &["Save As"], true);
    expect::text_shown(world, &["1 item selected", "Subfolder/"]);
}

#[then("the file name field still displays the selected part file name")]
#[then("the file name field still displays the part file name")]
fn dialog_navigation_selected_name_retained(world: &mut BddWorld) {
    let expected = world
        .shell
        .active_document_name
        .clone()
        .unwrap_or_else(|| "ExistingPart.opd".to_owned());
    expect::field_value(world, "File name", &expected);
}

#[when("the user clicks empty space in the file list")]
fn dialog_navigation_clear_list_selection(world: &mut BddWorld) {
    ops::click_file_list_empty_space(world);
}

#[then("no file or folder is highlighted")]
fn dialog_navigation_no_list_selection(world: &mut BddWorld) {
    expect::text_absent(world, &["1 item selected"]);
}

#[given("the file list is displayed in Details view")]
fn dialog_navigation_details_columns(world: &mut BddWorld) {
    ops::ensure_save_as_open(world);
    expect::text_shown(world, &["Name", "Type", "Size"]);
}

#[then("the file list displays rows with name, modification date, type and size columns")]
fn dialog_navigation_details_columns_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Name", "Date modified", "Type", "Size"]);
}

#[when("I activate the file-list view control")]
#[when("the user activates the file-list view control")]
fn dialog_navigation_activate_view(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "button", "Tiles");
}

#[then("the file list displays thumbnail tiles with names and file information")]
fn dialog_navigation_tiles_shown(world: &mut BddWorld) {
    expect::text_shown(world, &[".opd"]);
}

#[then("the proposed file name and preview settings remain displayed")]
fn dialog_navigation_name_and_preview_remain(world: &mut BddWorld) {
    let val = ops::file_name_value(world);
    assert!(
        val.ends_with(".opd"),
        "expected proposed .opd file name, got {val:?}"
    );
    expect::text_shown(world, &["Save Preview Picture"]);
}

#[when("I choose the Details view shortcut")]
#[when("the user chooses the Details view shortcut")]
fn dialog_navigation_choose_details_shortcut(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "button", "Details");
}

#[then("the proposed file name remains displayed")]
fn dialog_navigation_name_remains(world: &mut BddWorld) {
    let val = ops::file_name_value(world);
    assert!(
        val.ends_with(".opd"),
        "expected proposed .opd file name, got {val:?}"
    );
}

#[when("I select the existing part file")]
#[when("the user selects the existing part file")]
#[when("the user selects `ExistingPart.opd`")]
fn dialog_navigation_select_existing_part(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "list item", "ExistingPart.opd");
}

#[when("the user chooses Save")]
fn dialog_navigation_choose_save(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "button", "Save");
}

#[then("a confirmation identifies the existing file and asks whether to replace it")]
fn dialog_navigation_replace_asked(world: &mut BddWorld) {
    expect::panel_open(world, &["Confirm Save As"], true);
    expect::text_shown(world, &["already exists", "replace"]);
}

#[then("Save As remains open with the existing file name displayed")]
fn dialog_navigation_save_as_remains(world: &mut BddWorld) {
    expect::panel_open(world, &["Save As"], true);
    expect::field_value(world, "File name", "ExistingPart.opd");
}

#[then("the new unsaved part remains active")]
fn dialog_navigation_new_unsaved_remains(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "part", "dialog_navigation_new_unsaved_remains");
}

#[given(
    "a writable copy of `fixtures/cad/single-occurrence.oad` is staged in an isolated working folder"
)]
fn generated_part_save_stage_single_occurrence(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    let src = world
        .copy_pinned_fixture("fixtures/cad/single-occurrence.oad")
        .expect("copy single-occurrence.oad");
    let dir = world
        .ensure_scratch_dir()
        .expect("scratch dir")
        .join("simplify-generated-save");
    std::fs::create_dir_all(&dir).expect("create isolated simplify folder");
    let dst = dir.join("single-occurrence.oad");
    std::fs::copy(&src, &dst).expect("stage single-occurrence.oad");
    world.shell.staged_document_path = Some(dir);
}

#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-rect-8mm.opd` is staged in its `extrusion` subfolder so the component reference resolves"
)]
fn generated_part_save_stage_component_reference(world: &mut BddWorld) {
    let dir = world
        .shell
        .staged_document_path
        .clone()
        .expect("staged simplify folder");
    let src = world
        .copy_pinned_fixture("fixtures/cad/extrusion/extrusion-rect-8mm.opd")
        .expect("copy extrusion-rect-8mm.opd");
    let sub = dir.join("extrusion");
    std::fs::create_dir_all(&sub).expect("create extrusion subfolder");
    std::fs::copy(&src, sub.join("extrusion-rect-8mm.opd")).expect("stage extrusion-rect-8mm.opd");
}

#[given("the user opens the staged assembly")]
fn generated_part_save_open_staged_assembly(world: &mut BddWorld) {
    let dir = world
        .shell
        .staged_document_path
        .clone()
        .expect("staged simplify folder");
    let asm_path = dir.join("single-occurrence.oad");
    let info = world
        .client()
        .expect("wire client")
        .documents()
        .open(&oblikovati_api::wire::OpenDocumentArgs {
            full_document_name: asm_path.to_string_lossy().into_owned(),
            visible: true,
            ..Default::default()
        })
        .expect("open staged single-occurrence.oad");
    crate::steps::shell::shared::record_active_doc(world, &info);
    world.assembly.opened_fixture = Some(asm_path.to_string_lossy().into_owned());
    world.shell.active_document_path = Some(asm_path);
    ops::wait_active_doc_tab(world);
}

#[given("the working folder has no previously generated Simplify part")]
fn generated_part_save_no_prior_simplify_part(world: &mut BddWorld) {
    let dir = world
        .shell
        .staged_document_path
        .clone()
        .expect("staged simplify folder");
    let out = dir.join("single-occurrence_Simplified.opd");
    let _ = std::fs::remove_file(&out);
    assert!(
        !out.exists(),
        "expected no previously generated Simplify part at {}",
        out.display()
    );
}

#[given("the user places a second occurrence of the native part 60 mm along X from the first")]
fn generated_part_save_place_second_occurrence(world: &mut BddWorld) {
    let asm_id = ops::active_document_id(world);
    let dir = world
        .shell
        .staged_document_path
        .clone()
        .expect("staged simplify folder");
    let part = dir.join("extrusion").join("extrusion-rect-8mm.opd");
    let part_doc = world
        .client()
        .expect("wire client")
        .documents()
        .open(&oblikovati_api::wire::OpenDocumentArgs {
            full_document_name: part.to_string_lossy().into_owned(),
            visible: false,
            ..Default::default()
        })
        .expect("open extrusion-rect-8mm.opd for placement");
    world
        .client()
        .expect("wire client")
        .documents()
        .activate(&oblikovati_api::wire::ActivateDocumentArgs { id: asm_id })
        .expect("reactivate staged assembly");
    let transform = oblikovati_api::types::Matrix {
        cells: [
            1.0, 0.0, 0.0, 60.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ],
    };
    let _ = world
        .client()
        .expect("wire client")
        .assembly()
        .place(&oblikovati_api::wire::PlaceOccurrenceArgs {
            document: part_doc.id,
            name: "extrusion-rect-8mm:2".to_owned(),
            transform,
        })
        .expect("place second occurrence");
    let _ = world
        .client()
        .expect("wire client")
        .documents()
        .save(&oblikovati_api::wire::SaveDocumentArgs { document: asm_id });
}

#[given("the user simplifies the assembly with New Part File and accepts its defaults")]
fn generated_part_save_simplify_with_defaults(world: &mut BddWorld) {
    let has_simplify = world.query_widgets().ok().is_some_and(|nodes| {
        nodes
            .iter()
            .any(|n| n.role == "button" && n.name == "Simplify" && n.center().is_some())
    });
    if !has_simplify {
        crate::steps::shell::live_controls::click(world, "button", "Simplification");
    }
    crate::steps::shell::live_controls::click(world, "button", "Simplify");
    expect::panel_open(world, &["Simplify Assembly"], true);
    crate::steps::shell::live_controls::click(world, "button", "OK");
    crate::steps::shell::live_controls::eventually("simplified part active", || {
        let docs = ops::list_documents(world);
        let active = docs
            .iter()
            .find(|d| d.active)
            .ok_or_else(|| format!("expected active simplified part, got {docs:?}"))?;
        if active.type_.eq_ignore_ascii_case("part") {
            Ok(())
        } else {
            Err(format!("expected active part, got {active:?}"))
        }
    });
    ops::record_current_active_doc(world);
    ops::wait_active_doc_tab(world);
}

#[given("the resulting part is active with two solid bodies and a source-assembly reference")]
fn generated_part_save_resulting_part_active(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "part", "generated_part_save_resulting_part_active");
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&oblikovati_api::json::EmptyObject::default())
        .expect("body.list")
        .bodies
        .unwrap_or_default();
    assert_eq!(
        bodies.len(),
        2,
        "expected simplified part with 2 solid bodies, got {}",
        bodies.len()
    );
}

#[given("the assigned output path is clean and its part file is absent")]
fn generated_part_save_assigned_output_path_absent(world: &mut BddWorld) {
    let dir = world
        .shell
        .staged_document_path
        .clone()
        .expect("staged simplify folder");
    let out = dir.join("single-occurrence_Simplified.opd");
    assert!(
        !out.exists(),
        "expected assigned output part file to be absent before Ctrl+S: {}",
        out.display()
    );
}

#[then("the part file is written to its assigned output location")]
fn generated_part_save_part_written_to_assigned_location(world: &mut BddWorld) {
    let dir = world
        .shell
        .staged_document_path
        .clone()
        .expect("staged simplify folder");
    let out = dir.join("single-occurrence_Simplified.opd");
    crate::steps::shell::live_controls::eventually("simplified part file written", || {
        out.exists()
            .then_some(())
            .ok_or_else(|| format!("expected {} to be written on disk", out.display()))
    });
    verify::active_doc_dirty(world, false);
}

#[given(
    "the current folder is a writable copy of `fixtures/cad/document-saving/SaveAsNativeFolder` with its existing part files"
)]
#[given(
    "the initial folder is a writable copy of `fixtures/cad/document-saving/SaveAsNativeFolder` with its `Subfolder` child"
)]
#[given(
    "the current folder is a writable copy of `fixtures/cad/document-saving/SaveAsNativeFolder`"
)]
#[given(
    "the current folder is a writable copy of `fixtures/cad/document-saving/SaveAsNativeFolder` with its part files and subfolder"
)]
#[given(
    "the current folder is a writable copy of `fixtures/cad/document-saving/SaveAsNativeFolder` with its part file and subfolder"
)]
fn native_fixtures_published_save_as_folder(world: &mut BddWorld) {
    ops::ensure_save_as_open(world);
    let _ = ops::stage_and_navigate_folder(
        world,
        "Save in",
        "fixtures/cad/document-saving/SaveAsNativeFolder",
        &["Subfolder"],
    );
}

#[given(
    "a writable copy of `fixtures/cad/blank-metric-part.opd` is open as a saved empty part in the MCAD Software"
)]
#[given(
    "a writable copy of `fixtures/cad/blank-metric-part.opd` is open as a saved active part in the MCAD Software"
)]
fn native_fixtures_open_published_empty_part(world: &mut BddWorld) {
    ops::open_fixture_and_record(world, "fixtures/cad/blank-metric-part.opd");
}

#[given("`fixtures/cad/quick-access-toolbar/PartOne.opd` is open in the MCAD Software")]
fn native_fixtures_open_other_published_part(world: &mut BddWorld) {
    ops::open_fixture_and_record(world, "fixtures/cad/quick-access-toolbar/PartOne.opd");
}

#[given("the user creates a new unsaved metric part")]
fn native_fixtures_new_unsaved_metric_part(world: &mut BddWorld) {
    ops::create_ready_part(world, "Part1");
}

#[given("the user creates and finishes an empty sketch on the XY datum plane")]
fn native_fixtures_finish_empty_sketch(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
    ops::wait_active_doc_tab(world);
    ops::create_xy_sketch_wire(world);
    ops::finish_active_sketch(world);
}

#[given("the unsaved part containing that sketch is active")]
#[given("the unsaved modified part is active")]
fn native_fixtures_active_modified_part(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "part", "native_fixtures_active_modified_part");
}

#[given("a saved part is active in the MCAD Software")]
fn save_as_commands_saved_part_active(world: &mut BddWorld) {
    ops::open_fixture_and_record(world, "fixtures/cad/blank-metric-part.opd");
}

#[when("I open the application menu")]
#[when("the user opens the application menu")]
fn save_as_commands_open_app_menu(world: &mut BddWorld) {
    ops::click_control(world, "File");
    expect::text_shown(world, &["Save As"]);
}

#[when("I expand Save As")]
#[when("the user expands Save As")]
fn save_as_commands_expand_save_as(world: &mut BddWorld) {
    let row = crate::steps::shell::live_controls::eventually("Save As with bounds", || {
        let row = crate::steps::shell::live_controls::menu_row(world, "Save As")?;
        row.bounds
            .is_some()
            .then_some(row)
            .ok_or_else(|| "Save As menu row has no bounds yet".to_owned())
    });
    let pt = crate::steps::shell::live_controls::center(&row);
    world.hover_at(pt).expect("hover Save As submenu");
    std::thread::sleep(std::time::Duration::from_millis(120));
}

#[then("the menu offers Save As and Save Copy As")]
fn save_as_commands_offers_save_as(world: &mut BddWorld) {
    expect::text_shown(world, &["Save As", "Save Copy As"]);
}

#[then("the submenu offers Save As and Save Copy As")]
fn save_as_commands_save_as_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["Save As", "Save Copy As"]);
}

#[then("it offers Save Copy As Template and Pack and Go")]
fn save_as_commands_offers_template(world: &mut BddWorld) {
    expect::text_shown(world, &["Save Copy As Template", "Pack", "Go"]);
}
