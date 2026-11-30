// SPDX-License-Identifier: GPL-2.0-only
//! Output Part creation, Ctrl+S deferred save, and Ctrl+O reopen steps for `assembly/assembly-simplify`.
use super::super::*;
use super::{
    SEPARATED_RIGID_SRC, SIMPLIFY_WINDOW, expand_section, find_run_in_simplify_scrolling, settle,
    stage_disposable_assembly, user_chooses_simplify, visible_assembly_pixels,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    client::Client,
    types::{DOCUMENT_ASSEMBLY, DOCUMENT_PART},
    wire::CloseDocumentArgs,
};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportKey};
use std::path::PathBuf;

fn expected_simplified_output_path(world: &ApplicationWorld) -> PathBuf {
    let source = world
        .saved_path
        .as_ref()
        .expect("expected staged source assembly path");
    let stem = source
        .file_stem()
        .and_then(|s| s.to_str())
        .expect("expected source assembly stem");
    source
        .parent()
        .expect("expected source assembly folder")
        .join(format!("{stem}_Simplified.opd"))
}

fn source_assembly_file_name(world: &ApplicationWorld) -> String {
    world
        .saved_path
        .as_ref()
        .and_then(|p| p.file_name())
        .and_then(|s| s.to_str())
        .expect("expected source assembly file name")
        .to_string()
}

#[given("its referenced component files are resolvable")]
fn referenced_components_resolvable(world: &mut ApplicationWorld) {
    let source = world
        .saved_path
        .as_ref()
        .expect("expected staged source assembly path");
    let comp = source
        .parent()
        .expect("source dir")
        .join("extrusion/extrusion-rect-8mm.opd");
    assert!(comp.is_file(), "expected component file at {comp:?}");
}

#[given("no Simplify output document or generated part for this copy exists")]
#[given("no Simplify output for this copy exists at its configured output location")]
fn no_simplify_output_exists(world: &mut ApplicationWorld) {
    let output = expected_simplified_output_path(world);
    if output.exists() {
        let _ = fs::remove_file(&output);
    }
    assert!(!output.exists());
}

#[when("the output type is New Part File")]
fn output_type_is_new_part_file(world: &mut ApplicationWorld) {
    expand_section(world, "Output");
    let _ = find_run_in_simplify_scrolling(world, "New Part File");
}

#[when("the user accepts the default Simplify settings")]
fn accept_default_simplify_settings(world: &mut ApplicationWorld) {
    let ok = world.run_in_window(SIMPLIFY_WINDOW, "OK").center();
    world.click(diagnostics::pointer_pixels(ok));
    settle(world);
    settle(world);
}

#[then("a new part document opens as the active document")]
#[then("the generated part remains the active document")]
#[then("the saved part becomes the active document")]
fn part_document_is_active(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().document_type,
        Some(DOCUMENT_PART),
        "expected simplified part document to be active"
    );
}

#[then("the part browser lists two solid bodies")]
fn part_browser_lists_two_solid_bodies(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected part browser");
    assert_eq!(
        browser.bodies.len(),
        2,
        "expected 2 solid bodies in simplified part, got {:?}",
        browser.bodies
    );
}

#[then("the part browser references the source assembly")]
#[then("the part browser references the staged source assembly")]
fn part_browser_references_source_assembly(world: &mut ApplicationWorld) {
    let expected = source_assembly_file_name(world);
    let browser = world.state().browser.expect("expected part browser");
    assert!(
        browser.features.iter().any(|f| f.name.contains(&expected)),
        "expected part browser features to reference {expected:?}, got {:?}",
        browser.features
    );
}

#[then("the source assembly document remains open in another tab")]
#[then("the source assembly remains open in another document tab")]
fn source_assembly_remains_open_in_other_tab(world: &mut ApplicationWorld) {
    let state = world.state();
    let active = state.document.expect("expected active part");
    let expected = source_assembly_file_name(world);
    let found = state.documents.iter().any(|doc| {
        doc.id != active
            && doc.type_ == "assembly"
            && doc.visible
            && state
                .document_storage
                .get(&doc.id)
                .and_then(|s| s.path.as_deref())
                .is_some_and(|p| p.ends_with(&expected))
    });
    assert!(
        found,
        "expected source assembly {expected:?} open in another tab, saw {:?}",
        state.documents
    );
}

#[then("the output file is not yet present on disk")]
fn output_file_not_yet_on_disk(world: &mut ApplicationWorld) {
    let output = expected_simplified_output_path(world);
    assert!(
        !output.exists(),
        "expected output file {output:?} not yet written before Ctrl+S"
    );
}

#[when("the user presses Ctrl+S")]
fn user_presses_ctrl_s(world: &mut ApplicationWorld) {
    world.pump(vec![ViewportEvent::Input(ViewportInput::Key {
        key: ViewportKey::Save,
        pressed: true,
    })]);
    settle(world);
}

#[then("the generated part is written to the output location configured in Simplify")]
fn generated_part_written_to_output_location(world: &mut ApplicationWorld) {
    let output = expected_simplified_output_path(world);
    assert!(
        output.is_file(),
        "expected simplified part written to {output:?}"
    );
}

#[given(
    "a disposable copy of `fixtures/cad/rigid-assembly-separated-relative-candidate.oad` is staged with its relative `extrusion/extrusion-rect-8mm.opd` component in a clean working folder"
)]
fn stage_separated_rigid_assembly(world: &mut ApplicationWorld) {
    let path = stage_disposable_assembly(world, "assembly-simplify-reopen", SEPARATED_RIGID_SRC);
    world.saved_path = Some(path);
}

#[given(
    "the user opens the staged assembly, chooses Simplify with New Part File and accepts the default settings"
)]
fn open_staged_and_simplify(world: &mut ApplicationWorld) {
    let path = world
        .saved_path
        .clone()
        .expect("expected staged assembly path");
    world.open_fixture(&path);
    settle(world);
    assert_eq!(world.state().document_type, Some(DOCUMENT_ASSEMBLY));
    user_chooses_simplify(world);
    output_type_is_new_part_file(world);
    accept_default_simplify_settings(world);
    part_document_is_active(world);
}

#[given("the user saves the generated part at its assigned output location and closes that part")]
fn save_and_close_generated_part(world: &mut ApplicationWorld) {
    user_presses_ctrl_s(world);
    generated_part_written_to_output_location(world);
    let part_id = world.active_id();
    Client::new(world.app().owner.document_host())
        .documents()
        .close(&CloseDocumentArgs {
            id: part_id,
            force: true,
        })
        .expect("close saved simplified part");
    settle(world);
}

#[given("the source assembly is active and the generated native part is not open")]
fn source_assembly_active_generated_part_closed(world: &mut ApplicationWorld) {
    assert_eq!(world.state().document_type, Some(DOCUMENT_ASSEMBLY));
    let output_name = expected_simplified_output_path(world)
        .file_name()
        .and_then(|s| s.to_str())
        .expect("output file name")
        .to_string();
    assert!(
        !world
            .state()
            .documents
            .iter()
            .any(|doc| doc.name.contains(&output_name)),
        "expected generated part {output_name:?} not to be open"
    );
}

#[when("the user selects the native Simplify output part and chooses Open")]
fn select_native_simplify_output_and_open(world: &mut ApplicationWorld) {
    let output = expected_simplified_output_path(world);
    let folder = output.parent().expect("output parent folder");
    let file_name = output
        .file_name()
        .and_then(|s| s.to_str())
        .expect("output file name");
    document_opening::look_in(world, folder);
    document_opening::select_row(world, file_name);
    document_opening::choose_open(world);
    settle(world);
}

#[then("the part geometry is visible in the viewport")]
fn part_geometry_visible_in_viewport(world: &mut ApplicationWorld) {
    let pixels = visible_assembly_pixels(world);
    assert!(
        pixels > 100,
        "expected simplified part geometry visible in viewport, saw {pixels} pixels"
    );
}
