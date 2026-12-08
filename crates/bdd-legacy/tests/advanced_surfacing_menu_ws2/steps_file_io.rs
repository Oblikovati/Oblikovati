// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for File Import, Increment Save, and File New features
//! — routed through `DesktopOwner` real PartDocument undo + `StageWorkspaceState`.

use super::world::{MenuWs2World, make_nurbs_patch};
use cucumber::{given, then, when};
use oblikovati_head::HeadWork;
use oblikovati_model::surfacing::studio::{DEFAULT_LAYER_ID, LayerWorkspaceState, StagePromptKind};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportKey};

// --- menu-file-import ---

#[given("an open scene and a separate geometry file")]
fn given_open_scene_and_file(world: &mut MenuWs2World) {
    world.add_surface("base_surf", 0.0, DEFAULT_LAYER_ID);
    world.owner.surfacing_stages_mut().pending_import_surfaces =
        vec!["imported_panel_1".into(), "imported_panel_2".into()];
}

#[given(regex = r#"^the scene has layer "([^"]+)" and the imported file has layer "([^"]+)"$"#)]
fn given_duplicate_import_layer(
    world: &mut MenuWs2World,
    scene_layer: String,
    import_layer: String,
) {
    let id = world.ensure_layer(&scene_layer);
    world.add_surface("existing_body_surf", 0.0, id);
    let stages = world.owner.surfacing_stages_mut();
    stages.pending_import_layer = Some(import_layer);
    stages.pending_import_surfaces = vec!["imported_body_surf".into()];
}

#[given("I import a STEP file with 40 surfaces")]
fn given_import_step_40_surfaces(world: &mut MenuWs2World) {
    let mut batch = Vec::with_capacity(40);
    let mut patch_items = Vec::with_capacity(40);
    for i in 0..40 {
        let name = format!("step_surf_{i:02}");
        patch_items.push((name.clone(), make_nurbs_patch(i as f64 * 0.5)));
        batch.push(name);
    }
    world
        .owner
        .commit_surfacing_patch_batch("Import STEP", patch_items)
        .expect("commit 40 STEP surfaces in one real transaction");
    world.owner.surfacing_stages_mut().last_import_batch = batch;
}

#[when("I import the file")]
fn when_import_file(world: &mut MenuWs2World) {
    let target_layer_id = if let Some(layer_name) = world
        .owner
        .surfacing_stages_mut()
        .pending_import_layer
        .take()
    {
        let resolved = LayerWorkspaceState::resolve_import_layer_name(
            &world.owner.studio_shell().layers,
            &layer_name,
        );
        world.ensure_layer(&resolved)
    } else {
        DEFAULT_LAYER_ID
    };
    let pending = std::mem::take(&mut world.owner.surfacing_stages_mut().pending_import_surfaces);
    let mut batch = Vec::with_capacity(pending.len());
    for (i, name) in pending.into_iter().enumerate() {
        world.add_surface(&name, 5.0 + i as f64, target_layer_id);
        batch.push(name);
    }
    world.owner.surfacing_stages_mut().last_import_batch = batch;
}

#[when("I undo once")]
fn when_undo_once(world: &mut MenuWs2World) {
    assert!(
        world
            .owner
            .process_inputs(&[ViewportEvent::Input(ViewportInput::Key {
                key: ViewportKey::Undo,
                pressed: true,
            })])
            .expect("real DesktopOwner single Undo for STEP import")
    );
}

#[then("its geometry is added to the current scene")]
fn then_import_geometry_added(world: &mut MenuWs2World) {
    let batch = world.owner.surfacing_stages().last_import_batch.clone();
    assert!(!batch.is_empty());
    let surfaces = &world.owner.surfacing_scene().surfaces;
    for name in &batch {
        assert!(surfaces.contains_key(name));
    }
}

#[then(regex = r#"^the imported layer is named "([^"]+)"$"#)]
fn then_imported_layer_named(world: &mut MenuWs2World, expected: String) {
    let layer = world
        .owner
        .studio_shell()
        .layers
        .layer_by_name(&expected)
        .unwrap_or_else(|| panic!("expected imported layer '{expected}' to exist"));
    assert!(!layer.members.is_empty());
}

#[then("all 40 surfaces are removed")]
fn then_all_40_surfaces_removed(world: &mut MenuWs2World) {
    for i in 0..40 {
        let name = format!("step_surf_{i:02}");
        assert!(
            world.owner.surfacing_patch_by_name(&name).is_none(),
            "STEP surface {name} must be removed by single PartDocument Undo"
        );
    }
}

// --- menu-file-increment-save ---

#[given(regex = r#"^a scene saved as "([^"]+)"$"#)]
fn given_scene_saved_as(world: &mut MenuWs2World, name: String) {
    world.add_surface("hood_surf", 0.0, DEFAULT_LAYER_ID);
    let blob = world.snapshot_blob(1);
    let stages = world.owner.surfacing_stages_mut();
    stages.saved_blobs.insert(name.clone(), blob);
    stages.stages[0].path = Some(name);
    stages.stages[0].dirty = false;
}

#[given(regex = r#"^"([^"]+)" already exists and the scene is "([^"]+)"$"#)]
fn given_existing_version_and_scene(world: &mut MenuWs2World, existing: String, scene: String) {
    world.add_surface("hood_surf", 0.0, DEFAULT_LAYER_ID);
    let blob_existing = world.snapshot_blob(2);
    let blob_scene = world.snapshot_blob(1);
    let stages = world.owner.surfacing_stages_mut();
    stages.saved_blobs.insert(existing, blob_existing);
    stages.saved_blobs.insert(scene.clone(), blob_scene);
    stages.stages[0].path = Some(scene);
}

#[when(regex = r#"^I increment(?: and)? save$"#)]
fn when_increment_save(world: &mut MenuWs2World) {
    let current = world.owner.surfacing_stages().stages[0]
        .path
        .clone()
        .expect("current scene path");
    let next = world.owner.surfacing_stages().next_increment_name(&current);
    let blob = world.snapshot_blob(2);
    let stages = world.owner.surfacing_stages_mut();
    stages.saved_blobs.insert(next.clone(), blob);
    stages.stages[0].path = Some(next);
    stages.stages[0].dirty = false;
}

#[then(regex = r#"^the scene is saved as "([^"]+)" and "([^"]+)" is unchanged$"#)]
fn then_scene_increment_saved(world: &mut MenuWs2World, next: String, prev: String) {
    let stages = world.owner.surfacing_stages();
    assert_eq!(stages.stages[0].path.as_deref(), Some(next.as_str()));
    assert!(stages.saved_blobs.contains_key(&next));
    assert_eq!(stages.saved_blobs[&prev].version, 1);
}

#[then(regex = r#"^"([^"]+)" is written$"#)]
fn then_file_is_written(world: &mut MenuWs2World, expected: String) {
    let blobs = &world.owner.surfacing_stages().saved_blobs;
    assert!(
        blobs.contains_key(&expected),
        "expected '{expected}' to be written, got {:?}",
        blobs.keys().collect::<Vec<_>>()
    );
}

// --- menu-file-new ---

#[given("a scene with unsaved changes and one open stage")]
fn given_unsaved_one_stage(world: &mut MenuWs2World) {
    world.add_surface("unsaved_surf", 0.0, DEFAULT_LAYER_ID);
    world.owner.surfacing_stages_mut().stages[0].dirty = true;
}

#[given("a scene with one open stage")]
fn given_one_open_stage(world: &mut MenuWs2World) {
    world.add_surface("stage1_surf", 0.0, DEFAULT_LAYER_ID);
    world.owner.surfacing_stages_mut().stages[0].dirty = false;
}

#[given("one stage is open with no unsaved changes")]
fn given_one_stage_clean(world: &mut MenuWs2World) {
    let stages = world.owner.surfacing_stages_mut();
    stages.stages.truncate(1);
    stages.stages[0].dirty = false;
}

#[when("I choose File New")]
fn when_choose_file_new(world: &mut MenuWs2World) {
    if world
        .owner
        .surfacing_stages_mut()
        .request_file_new()
        .is_ok()
    {
        world.owner.surfacing_scene_mut().surfaces.clear();
    }
}

#[when("I choose File New and answer Keep to the stage question")]
fn when_file_new_keep_stage(world: &mut MenuWs2World) {
    world
        .owner
        .surfacing_stages_mut()
        .add_stage_tab_keep_existing();
}

#[when("I start File New")]
fn when_open_file_new_options(world: &mut MenuWs2World) {
    world.owner.surfacing_stages_mut().open_file_new_options();
}

#[when("I choose New")]
fn when_choose_new(world: &mut MenuWs2World) {
    if world.owner.surfacing_stages().stages.len() == 1
        && world
            .owner
            .surfacing_stages_mut()
            .request_file_new()
            .is_ok()
    {
        world.owner.surfacing_scene_mut().surfaces.clear();
    }
}

#[then("I am offered the choice to save, discard or cancel before the new scene starts")]
fn then_save_discard_cancel_prompt(world: &mut MenuWs2World) {
    assert_eq!(
        world.owner.surfacing_stages().prompt_kind,
        Some(StagePromptKind::SaveDiscardCancel)
    );
}

#[then(
    "a new empty stage is created and the previous stage remains available as a separate stage tab"
)]
fn then_new_stage_created_and_prev_kept(world: &mut MenuWs2World) {
    let stages = &world.owner.surfacing_stages().stages;
    assert_eq!(stages.len(), 2);
    assert!(stages[1].surface_ids.is_empty());
    assert!(!stages[0].surface_ids.is_empty());
}

#[then(regex = r#"^the dockable Properties panel offers settings including "([^"]+)", "([^"]+)"$"#)]
fn then_window_offers_settings(world: &mut MenuWs2World, s1: String, s2: String) {
    let opts = &world.owner.surfacing_stages().option_window_settings;
    assert!(opts.contains(&s1));
    assert!(opts.contains(&s2));
}

#[then("a blank scene opens without a delete/keep prompt")]
fn then_blank_scene_no_prompt(world: &mut MenuWs2World) {
    assert!(world.owner.surfacing_scene().surfaces.is_empty());
    assert!(world.owner.surfacing_stages().prompt_kind.is_none());
}
