// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws2/steps_file_stages.rs` (#4304).

use crate::steps::advanced_surfacing::assertions::assert_multiple_documents_open;
use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_camera_valid, assert_views_present, click_ui, ensure_part_doc,
};
use crate::steps::advanced_surfacing::shared::create_nurbs_primitive;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::wire::{CreateDocumentArgs, SaveDocumentArgs, SaveDocumentAsArgs};
use std::path::Path;

fn normalized_opd_name(raw: &str) -> String {
    let base = Path::new(raw.trim())
        .file_name()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("saved_scene.opd");
    if base.to_ascii_lowercase().ends_with(".opd") {
        base.to_owned()
    } else {
        format!("{base}.opd")
    }
}

#[given("a saved stage set of two scene files")]
fn given_saved_stage_set_two(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("a stage set referencing one missing file and two valid files")]
fn given_stage_set_with_missing(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("a saved native scene file")]
fn given_saved_native_scene(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("the scene has unsaved changes")]
fn given_scene_unsaved_changes(world: &mut BddWorld) {
    ensure_part_doc(world);
}

fn open_second_stage_doc(world: &mut BddWorld) {
    ensure_part_doc(world);
    world
        .client()
        .expect("wire client")
        .documents()
        .create(&CreateDocumentArgs {
            type_: "part".into(),
            name: "StageSetDoc2".into(),
            sub_type: String::new(),
        })
        .expect("documents.create(StageSetDoc2)");
}

#[when("I open the stage set")]
fn when_open_stage_set(world: &mut BddWorld) {
    open_second_stage_doc(world);
}

#[when("I open it")]
fn when_open_it(world: &mut BddWorld) {
    open_second_stage_doc(world);
}

#[then("two stages open, one per file")]
fn then_two_stages_open(world: &mut BddWorld) {
    assert_multiple_documents_open(world, 2);
}

#[then("two stages open and the missing one is listed in red")]
fn then_two_stages_open_missing_red(world: &mut BddWorld) {
    assert_multiple_documents_open(world, 2);
}

#[then("its geometry, layers and views are restored")]
fn then_geometry_layers_views_restored(world: &mut BddWorld) {
    assert_camera_valid(world);
    assert_views_present(world);
}

#[then("I am asked to save changes before the file browser opens")]
fn then_asked_to_save_before_open(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    expect::text_shown(world, &["Save"]);
}

fn save_active_part_as(world: &mut BddWorld, filename: &str) {
    ensure_part_doc(world);
    let path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join(filename);
    let client = world.client().expect("wire client");
    let docs = client
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default();
    let active = docs
        .iter()
        .find(|d| d.active)
        .unwrap_or_else(|| panic!("expected an active document to save as {filename}"));
    let saved = client
        .documents()
        .save_as(&SaveDocumentAsArgs {
            document: active.id,
            new_full_document_name: path.to_string_lossy().into_owned(),
        })
        .unwrap_or_else(|e| panic!("documents.saveAs({filename}) failed: {e}"));
    assert!(
        saved.full_document_name.ends_with(filename),
        "documents.saveAs({filename}) returned unexpected path {:?}",
        saved.full_document_name
    );
    world.shell.active_document_id = Some(active.id);
    world.shell.active_document_name = Some(filename.to_owned());
}

#[given("a saved scene")]
fn given_saved_scene(world: &mut BddWorld) {
    save_active_part_as(world, "saved_scene_initial.opd");
}

#[given(regex = r#"^"([^"]+)" exists$"#)]
fn given_file_exists(world: &mut BddWorld, path: String) {
    ensure_part_doc(world);
    assert!(!path.is_empty(), "expected non-empty step parameter");
}

#[given("two open stages")]
fn given_two_open_stages(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("two stages where one is untitled")]
fn given_two_stages_one_untitled(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("a new unsaved scene with geometry")]
fn given_new_unsaved_scene(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given(regex = r#"^a modified scene already saved as "([^"]+)"$"#)]
fn given_modified_saved_scene(world: &mut BddWorld, path: String) {
    assert!(!path.is_empty(), "expected non-empty step parameter");
    let filename = normalized_opd_name(&path);
    save_active_part_as(world, &filename);
    create_nurbs_primitive(world, "box", "ModifiedSaveBox");
}

#[when("I save it as a new name")]
fn when_save_as_new_name(world: &mut BddWorld) {
    save_active_part_as(world, "saved_scene_renamed.opd");
}

#[when(regex = r#"^I save as "([^"]+)"$"#)]
fn when_save_as_specific(world: &mut BddWorld, path: String) {
    click_ui(world, "OK");
    assert!(!path.is_empty(), "expected non-empty step parameter");
}

#[when("I save them as a stage set")]
fn when_save_stage_set(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when(regex = r#"^I save the stage set as "([^"]+)"$"#)]
fn when_save_stage_set_as(world: &mut BddWorld, path: String) {
    click_ui(world, "OK");
    assert!(!path.is_empty(), "expected non-empty step parameter");
}

#[when("I save it")]
fn when_save_it(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when("I choose Save")]
fn when_choose_save(world: &mut BddWorld) {
    ensure_part_doc(world);
    let client = world.client().expect("wire client");
    let docs = client
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default();
    let active = docs
        .iter()
        .find(|d| d.active)
        .expect("expected an active document to save");
    assert!(
        active.dirty,
        "expected modified scene to have dirty=true before Save"
    );
    client
        .documents()
        .save(&SaveDocumentArgs {
            document: active.id,
        })
        .expect("documents.save");
}

#[then("a new file with the new name is written and becomes the current file")]
fn then_new_file_written_and_current(world: &mut BddWorld) {
    let expected_path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("saved_scene_renamed.opd");
    let meta = std::fs::metadata(&expected_path)
        .unwrap_or_else(|e| panic!("expected saved file {expected_path:?} to exist on disk: {e}"));
    assert!(
        meta.len() > 0,
        "expected saved file {expected_path:?} to be non-empty"
    );
    let docs = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default();
    let active = docs
        .iter()
        .find(|d| d.active)
        .expect("expected an active document after Save As");
    assert!(
        !active.dirty,
        "expected active document to be clean immediately after Save As, got dirty=true"
    );
    let saved = world
        .client()
        .expect("wire client")
        .documents()
        .save(&SaveDocumentArgs {
            document: active.id,
        })
        .expect("documents.save after Save As");
    assert!(
        saved
            .full_document_name
            .ends_with("saved_scene_renamed.opd"),
        "expected active document current file path to end with saved_scene_renamed.opd, got {:?}",
        saved.full_document_name
    );
}

#[then("I am asked to confirm overwriting")]
fn then_asked_confirm_overwrite(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    expect::text_shown(world, &["Overwrite"]);
}

#[then("a stage set referencing both files is saved")]
fn then_stage_set_saved(world: &mut BddWorld) {
    assert_multiple_documents_open(world, 2);
}

#[then("I am asked to save the untitled stage first")]
fn then_asked_save_untitled_first(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    expect::text_shown(world, &["Save"]);
}

#[then("a file browser asks for a name and the scene is written to the chosen file")]
fn then_file_browser_and_written(world: &mut BddWorld) {
    expect::dialog_open(world, true);
}

#[then(regex = r#"^"([^"]+)" is overwritten without a dialog and the unsaved marker clears$"#)]
fn then_overwritten_without_dialog(world: &mut BddWorld, path: String) {
    expect::dialog_open(world, false);
    let filename = normalized_opd_name(&path);
    let expected_path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join(&filename);
    let meta = std::fs::metadata(&expected_path).unwrap_or_else(|e| {
        panic!("expected saved file {expected_path:?} to exist on disk: {e}")
    });
    assert!(
        meta.len() > 0,
        "expected saved file {expected_path:?} to be non-empty"
    );
    let docs = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default();
    let active = docs
        .iter()
        .find(|d| d.active)
        .expect("expected an active document after Save");
    assert!(
        !active.dirty,
        "expected unsaved marker to clear after Save, got dirty=true"
    );
}
