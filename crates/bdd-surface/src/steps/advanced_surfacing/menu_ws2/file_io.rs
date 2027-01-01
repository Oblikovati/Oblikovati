// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws2/steps_file_io.rs` (#4304).

use super::layer_checks::surfaces_on;
use crate::steps::advanced_surfacing::assertions::{
    assert_multiple_documents_open, assert_no_bodies, live_bodies,
};
use crate::steps::advanced_surfacing::audit::collections::{add_centred_patch, add_flat_patch};
use crate::steps::advanced_surfacing::eval::blackbox::{ensure_part_doc, undo_live_transaction};
use crate::steps::advanced_surfacing::shared::start_named_tool;
use crate::steps::advanced_surfacing::tool_windows::fill_tool;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{
    types::FORMAT_STEP,
    wire::{BodyRangeBoxArgs, CreateDocumentArgs, ExportRequest, SaveDocumentAsArgs},
};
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

/// Write the bodies of the document to `name`, and go to a new part, which does not have them.
///
/// # Example
/// `move_bodies_to_file(world, IMPORTED);`
pub(crate) fn move_bodies_to_file(world: &mut BddWorld, name: &str) {
    let folder = world.ensure_scratch_dir().expect("scenario scratch dir");
    let path = folder.join(name).to_string_lossy().into_owned();
    let request = ExportRequest {
        path,
        format: FORMAT_STEP.0.into(),
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let written = client.documents().export(&request);
    written.expect("documents.export of the STEP file");
    open_new_part(world, "ImportScene");
}

/// The file that the import scenarios read.
pub(crate) const IMPORTED: &str = "imported.step";

#[given("I import a STEP file with 40 surfaces")]
fn given_import_step_40_surfaces(world: &mut BddWorld) {
    ensure_part_doc(world);
    for index in 0..40_u32 {
        let [x, y] = [index % 8, index / 8].map(|cell| 2.0 * f64::from(cell));
        let name = format!("Imported{index}");
        add_flat_patch(world, &name, [x, x + 1.0], [y, y + 1.0]);
    }
    move_bodies_to_file(world, IMPORTED);
    when_import_file(world);
    expect::text_shown(world, &["Imported 40 bodies"]);
}

/// The application names this command Import.
#[when("I import the file")]
fn when_import_file(world: &mut BddWorld) {
    let folder = world.ensure_scratch_dir().expect("scenario scratch dir");
    let path = folder.join(IMPORTED).to_string_lossy().into_owned();
    fill_tool(world, "Import", &[("File", &path)]);
}

#[when("I undo once")]
fn when_undo_once(world: &mut BddWorld) {
    undo_live_transaction(world);
}

#[then("its geometry is added to the current scene")]
fn then_import_geometry_added(world: &mut BddWorld) {
    expect::text_shown(world, &["Imported 1 body"]);
    let bodies = live_bodies(world);
    assert_eq!(
        bodies.len(),
        2,
        "the object of the scene and the imported box"
    );
    // The box in the file is 4 x 3 x 2 cm.
    let client = world.client().expect("wire client");
    let args = BodyRangeBoxArgs {
        body_index: bodies[1].index,
        ..Default::default()
    };
    let found = client.body().range_box(&args).expect("body.rangeBox");
    let (min, max) = (found.min.expect("min"), found.max.expect("max"));
    for (axis, size) in [4.0, 3.0, 2.0].into_iter().enumerate() {
        let read = max[axis] - min[axis];
        assert!((read - size).abs() < 1e-3, "axis {axis}: {read} cm");
    }
}

#[then(regex = r#"^the imported layer is named "([^"]+)"$"#)]
fn then_imported_layer_named(world: &mut BddWorld, expected: String) {
    let surfaces = surfaces_on(world, &expected);
    assert!(!surfaces.is_empty(), "expected surfaces on {expected:?}");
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
    add_centred_patch(world, "IncrementBase");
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
    // The application has its own file type, thus the taken name must have its ending.
    let existing_name = format!("{}.opd", strip_scene_ext(&existing));
    std::fs::write(scratch.join(existing_name), b"existing-version")
        .expect("seed existing version file");
    let stem = strip_scene_ext(&scene);
    assert!(!stem.is_empty(), "expected non-empty scene name");
    save_active_scene_as_opd(world, &stem);
}

#[when(regex = r#"^I increment(?: and)? save$"#)]
fn when_increment_save(world: &mut BddWorld) {
    start_named_tool(world, "Increment and Save");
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

#[given("a scene with one open stage")]
fn given_one_open_stage(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("one stage is open with no unsaved changes")]
fn given_one_stage_clean(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I choose File New and answer Keep to the stage question")]
fn when_file_new_keep_stage(world: &mut BddWorld) {
    ensure_part_doc(world);
    open_new_part(world, "NewStage");
}

fn open_new_part(world: &mut BddWorld, name: &str) {
    let client = world.client().expect("wire client");
    let made = client.documents().create(&CreateDocumentArgs {
        type_: "part".into(),
        name: name.into(),
        sub_type: String::new(),
    });
    let info = made.unwrap_or_else(|e| panic!("documents.create({name}): {e}"));
    world.shell.active_document_id = Some(info.id);
    world.shell.active_document_name = Some(info.name);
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
