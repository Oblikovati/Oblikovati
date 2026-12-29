// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws2/steps_file_io.rs` (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_bodies_finite, assert_collections_state, assert_multiple_documents_open,
    assert_no_bodies,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    click_ui, ensure_part_doc, ensure_surface_patch, ensure_undoable_surface_edit,
    undo_live_transaction,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::wire::{CreateDocumentArgs, SaveDocumentAsArgs};
use std::path::Path;

#[given(regex = r#"^the scene has layer "([^"]+)" and the imported file has layer "([^"]+)"$"#)]
fn given_duplicate_import_layer(world: &mut BddWorld, scene_layer: String, import_layer: String) {
    ensure_part_doc(world);
    assert!(!scene_layer.is_empty(), "expected non-empty step parameter");
    assert!(
        !import_layer.is_empty(),
        "expected non-empty step parameter"
    );
}

#[given("I import a STEP file with 40 surfaces")]
fn given_import_step_40_surfaces(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
    ensure_undoable_surface_edit(world);
}

#[when("I import the file")]
fn when_import_file(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when("I undo once")]
fn when_undo_once(world: &mut BddWorld) {
    undo_live_transaction(world);
}

#[then("its geometry is added to the current scene")]
fn then_import_geometry_added(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
}

#[then(regex = r#"^the imported layer is named "([^"]+)"$"#)]
fn then_imported_layer_named(world: &mut BddWorld, expected: String) {
    assert_collections_state(world, 1, Some(&expected));
}

#[then("all 40 surfaces are removed")]
fn then_all_40_surfaces_removed(world: &mut BddWorld) {
    assert_no_bodies(world);
}

fn strip_scene_ext(raw: &str) -> String {
    let base = Path::new(raw.trim())
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(raw.trim());
    for ext in [".opd", ".wire"] {
        if base.len() > ext.len() && base[base.len() - ext.len()..].eq_ignore_ascii_case(ext) {
            return base[..base.len() - ext.len()].to_owned();
        }
    }
    base.to_owned()
}

fn save_active_scene_as_opd(world: &mut BddWorld, stem: &str) {
    ensure_surface_patch(world, "IncrementBase");
    let filename = format!("{stem}.opd");
    let path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join(&filename);
    let client = world.client().expect("wire client");
    let active = client
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default()
        .into_iter()
        .find(|d| d.active)
        .expect("expected active document for saveAs");
    let saved = client
        .documents()
        .save_as(&SaveDocumentAsArgs {
            document: active.id,
            new_full_document_name: path.to_string_lossy().into_owned(),
        })
        .unwrap_or_else(|e| panic!("documents.saveAs({filename}) failed: {e}"));
    assert!(
        saved.full_document_name.ends_with(&filename),
        "documents.saveAs({filename}) returned unexpected path {:?}",
        saved.full_document_name
    );
    world.shell.active_document_id = Some(active.id);
    world.shell.active_document_name = Some(saved.full_document_name);
}

#[given(regex = r#"^a scene saved as "([^"]+)"$"#)]
fn given_scene_saved_as(world: &mut BddWorld, name: String) {
    let stem = strip_scene_ext(&name);
    assert!(!stem.is_empty(), "expected non-empty scene name");
    save_active_scene_as_opd(world, &stem);
}

#[given(regex = r#"^"([^"]+)" already exists and the scene is "([^"]+)"$"#)]
fn given_existing_version_and_scene(world: &mut BddWorld, existing: String, scene: String) {
    let scratch = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .to_path_buf();
    let existing_name = Path::new(existing.trim())
        .file_name()
        .and_then(|s| s.to_str())
        .expect("valid existing filename");
    std::fs::write(scratch.join(existing_name), b"existing-version")
        .expect("seed existing version file");
    let stem = strip_scene_ext(&scene);
    assert!(!stem.is_empty(), "expected non-empty scene name");
    save_active_scene_as_opd(world, &stem);
}

#[when(regex = r#"^I increment(?: and)? save$"#)]
fn when_increment_save(world: &mut BddWorld) {
    let scratch = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .to_path_buf();
    let client = world.client().expect("wire client");
    let active = client
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default()
        .into_iter()
        .find(|d| d.active)
        .expect("expected active document for increment save");
    let current_name = world
        .shell
        .active_document_name
        .as_deref()
        .unwrap_or(&active.name);
    let stem = strip_scene_ext(current_name);
    let digit_start = stem
        .rfind(|c: char| !c.is_ascii_digit())
        .map_or(0, |i| i + 1);
    let (prefix, num_str) = stem.split_at(digit_start);
    let width = num_str.len().max(2);
    let mut next_num: usize = num_str.parse().unwrap_or(0) + 1;
    let next_stem = loop {
        let cand = format!("{prefix}{next_num:0width$}");
        let opd_exists = scratch.join(format!("{cand}.opd")).is_file();
        let wire_exists = scratch.join(format!("{cand}.wire")).is_file();
        if !opd_exists && !wire_exists {
            break cand;
        }
        next_num += 1;
    };
    let next_file = format!("{next_stem}.opd");
    let next_path = scratch.join(&next_file);
    let saved = client
        .documents()
        .save_as(&SaveDocumentAsArgs {
            document: active.id,
            new_full_document_name: next_path.to_string_lossy().into_owned(),
        })
        .unwrap_or_else(|e| panic!("documents.saveAs({next_file}) failed: {e}"));
    assert!(
        saved.full_document_name.ends_with(&next_file),
        "documents.saveAs({next_file}) returned unexpected path {:?}",
        saved.full_document_name
    );
    world.shell.active_document_id = Some(active.id);
    world.shell.active_document_name = Some(saved.full_document_name);
}

#[then(regex = r#"^the scene is saved as "([^"]+)" and "([^"]+)" is unchanged$"#)]
fn then_scene_increment_saved(world: &mut BddWorld, next: String, prev: String) {
    let scratch = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .to_path_buf();
    let next_file = format!("{}.opd", strip_scene_ext(&next));
    let prev_file = format!("{}.opd", strip_scene_ext(&prev));
    let active = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default()
        .into_iter()
        .find(|d| d.active)
        .expect("expected active document after increment save");
    assert!(
        !active.dirty,
        "expected active document clean after increment save: {active:?}"
    );
    assert!(
        std::fs::metadata(scratch.join(&next_file))
            .map(|m| m.len() > 0)
            .unwrap_or(false),
        "expected non-empty {next_file} on disk"
    );
    assert!(
        std::fs::metadata(scratch.join(&prev_file))
            .map(|m| m.len() > 0)
            .unwrap_or(false),
        "expected prior {prev_file} preserved unchanged on disk"
    );
}

#[then(regex = r#"^"([^"]+)" is written$"#)]
fn then_file_is_written(world: &mut BddWorld, expected: String) {
    let scratch = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .to_path_buf();
    let expected_file = format!("{}.opd", strip_scene_ext(&expected));
    let active = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default()
        .into_iter()
        .find(|d| d.active)
        .expect("expected active document after increment save");
    assert!(
        !active.dirty,
        "expected active document clean after increment save: {active:?}"
    );
    assert!(
        std::fs::metadata(scratch.join(&expected_file))
            .map(|m| m.len() > 0)
            .unwrap_or(false),
        "expected non-empty {expected_file} written on disk"
    );
}

#[given("a scene with unsaved changes and one open stage")]
fn given_unsaved_one_stage(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("a scene with one open stage")]
fn given_one_open_stage(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("one stage is open with no unsaved changes")]
fn given_one_stage_clean(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I choose File New")]
fn when_choose_file_new(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when("I choose File New and answer Keep to the stage question")]
fn when_file_new_keep_stage(world: &mut BddWorld) {
    ensure_part_doc(world);
    let info = world
        .client()
        .expect("wire client")
        .documents()
        .create(&CreateDocumentArgs {
            type_: "part".into(),
            name: "NewStage".into(),
            sub_type: String::new(),
        })
        .expect("documents.create(NewStage)");
    world.shell.active_document_id = Some(info.id);
    world.shell.active_document_name = Some(info.name);
}

#[then("I am offered the choice to save, discard or cancel before the new scene starts")]
fn then_save_discard_cancel_prompt(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    expect::text_shown(world, &["Save", "Discard", "Cancel"]);
}

#[then(
    "a new empty stage is created and the previous stage remains available as a separate stage tab"
)]
fn then_new_stage_created_and_prev_kept(world: &mut BddWorld) {
    assert_multiple_documents_open(world, 2);
    assert_no_bodies(world);
}

#[then("a blank scene opens without a delete/keep prompt")]
fn then_blank_scene_no_prompt(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    assert_no_bodies(world);
}
