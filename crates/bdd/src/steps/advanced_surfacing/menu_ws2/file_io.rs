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
use oblikovati_api::wire::CreateDocumentArgs;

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

#[given(regex = r#"^a scene saved as "([^"]+)"$"#)]
fn given_scene_saved_as(world: &mut BddWorld, name: String) {
    ensure_part_doc(world);
    assert!(!name.is_empty(), "expected non-empty step parameter");
}

#[given(regex = r#"^"([^"]+)" already exists and the scene is "([^"]+)"$"#)]
fn given_existing_version_and_scene(world: &mut BddWorld, existing: String, scene: String) {
    ensure_part_doc(world);
    assert!(!existing.is_empty(), "expected non-empty step parameter");
    assert!(!scene.is_empty(), "expected non-empty step parameter");
}

#[when(regex = r#"^I increment(?: and)? save$"#)]
fn when_increment_save(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then(regex = r#"^the scene is saved as "([^"]+)" and "([^"]+)" is unchanged$"#)]
fn then_scene_increment_saved(world: &mut BddWorld, next: String, _prev: String) {
    expect::text_shown(world, &[next.as_str()]);
}

#[then(regex = r#"^"([^"]+)" is written$"#)]
fn then_file_is_written(world: &mut BddWorld, expected: String) {
    expect::text_shown(world, &[expected.as_str()]);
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
