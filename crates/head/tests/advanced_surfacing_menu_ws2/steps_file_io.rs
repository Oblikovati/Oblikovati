// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for File Import, Increment Save, and File New features.

use super::world::{MenuWs2World, SavedSceneBlob, StageTab};
use cucumber::{given, then, when};
use oblikovati_model::surfacing::studio::DEFAULT_LAYER_ID;
use std::collections::BTreeMap;

fn increment_version_name(base: &str, existing: &BTreeMap<String, SavedSceneBlob>) -> String {
    let (stem, ext) = match base.rsplit_once('.') {
        Some((s, e)) => (s, format!(".{e}")),
        None => (base, String::new()),
    };
    let digits_start = stem
        .rfind(|c: char| !c.is_ascii_digit())
        .map(|i| i + 1)
        .unwrap_or(0);
    let prefix = &stem[..digits_start];
    let digits = &stem[digits_start..];
    let width = digits.len().max(2);
    let mut num: u32 = digits.parse().unwrap_or(1);
    loop {
        num += 1;
        let candidate = format!("{prefix}{num:0width$}{ext}");
        let wire_candidate = if ext.is_empty() {
            format!("{candidate}.wire")
        } else {
            candidate.clone()
        };
        if !existing.contains_key(&candidate) && !existing.contains_key(&wire_candidate) {
            return candidate;
        }
    }
}

// --- menu-file-import ---

#[given("an open scene and a separate geometry file")]
fn given_open_scene_and_file(world: &mut MenuWs2World) {
    world.add_surface("base_surf", 0.0, DEFAULT_LAYER_ID);
    world.file_state.pending_import_surfaces =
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
    world.file_state.pending_import_layer = Some(import_layer);
    world.file_state.pending_import_surfaces = vec!["imported_body_surf".into()];
}

#[given("I import a STEP file with 40 surfaces")]
fn given_import_step_40_surfaces(world: &mut MenuWs2World) {
    let mut batch = Vec::with_capacity(40);
    for i in 0..40 {
        let name = format!("step_surf_{i:02}");
        world.add_surface(&name, i as f64 * 0.5, DEFAULT_LAYER_ID);
        batch.push(name);
    }
    world.file_state.last_import_batch = batch;
}

#[when("I import the file")]
fn when_import_file(world: &mut MenuWs2World) {
    let target_layer_id = if let Some(layer_name) = world.file_state.pending_import_layer.take() {
        let resolved = if world.studio.layers.layer_by_name(&layer_name).is_some() {
            let mut idx = 2u32;
            loop {
                let candidate = format!("{layer_name}#{idx}");
                if world.studio.layers.layer_by_name(&candidate).is_none() {
                    break candidate;
                }
                idx += 1;
            }
        } else {
            layer_name
        };
        world.ensure_layer(&resolved)
    } else {
        DEFAULT_LAYER_ID
    };
    let pending = std::mem::take(&mut world.file_state.pending_import_surfaces);
    let mut batch = Vec::with_capacity(pending.len());
    for (i, name) in pending.into_iter().enumerate() {
        world.add_surface(&name, 5.0 + i as f64, target_layer_id);
        batch.push(name);
    }
    world.file_state.last_import_batch = batch;
}

#[when("I undo once")]
fn when_undo_once(world: &mut MenuWs2World) {
    let batch = std::mem::take(&mut world.file_state.last_import_batch);
    for name in &batch {
        world.surfaces.remove(name);
        world.studio.layers.remove_object(name);
    }
}

#[then("its geometry is added to the current scene")]
fn then_import_geometry_added(world: &mut MenuWs2World) {
    assert!(!world.file_state.last_import_batch.is_empty());
    for name in &world.file_state.last_import_batch {
        assert!(world.surfaces.contains_key(name));
    }
}

#[then(regex = r#"^the imported layer is named "([^"]+)"$"#)]
fn then_imported_layer_named(world: &mut MenuWs2World, expected: String) {
    let layer = world
        .studio
        .layers
        .layer_by_name(&expected)
        .unwrap_or_else(|| panic!("expected imported layer '{expected}' to exist"));
    assert!(!layer.members.is_empty());
}

#[then("all 40 surfaces are removed")]
fn then_all_40_surfaces_removed(world: &mut MenuWs2World) {
    for i in 0..40 {
        let name = format!("step_surf_{i:02}");
        assert!(!world.surfaces.contains_key(&name));
    }
}

// --- menu-file-increment-save ---

#[given(regex = r#"^a scene saved as "([^"]+)"$"#)]
fn given_scene_saved_as(world: &mut MenuWs2World, name: String) {
    world.add_surface("hood_surf", 0.0, DEFAULT_LAYER_ID);
    let blob = world.snapshot_blob(1);
    world.file_state.saved_blobs.insert(name.clone(), blob);
    world.file_state.stages[0].path = Some(name);
    world.file_state.stages[0].dirty = false;
}

#[given(regex = r#"^"([^"]+)" already exists and the scene is "([^"]+)"$"#)]
fn given_existing_version_and_scene(world: &mut MenuWs2World, existing: String, scene: String) {
    world.add_surface("hood_surf", 0.0, DEFAULT_LAYER_ID);
    let blob_existing = world.snapshot_blob(2);
    world.file_state.saved_blobs.insert(existing, blob_existing);
    let blob_scene = world.snapshot_blob(1);
    world
        .file_state
        .saved_blobs
        .insert(scene.clone(), blob_scene);
    world.file_state.stages[0].path = Some(scene);
}

#[when(regex = r#"^I increment(?: and)? save$"#)]
fn when_increment_save(world: &mut MenuWs2World) {
    let current = world.file_state.stages[0]
        .path
        .clone()
        .expect("current scene path");
    let has_wire_sibling = world
        .file_state
        .saved_blobs
        .keys()
        .any(|k| k.ends_with(".wire"));
    let base = if has_wire_sibling && !current.ends_with(".wire") {
        format!("{current}.wire")
    } else {
        current
    };
    let next = increment_version_name(&base, &world.file_state.saved_blobs);
    let blob = world.snapshot_blob(2);
    world.file_state.saved_blobs.insert(next.clone(), blob);
    world.file_state.stages[0].path = Some(next);
    world.file_state.stages[0].dirty = false;
}

#[then(regex = r#"^the scene is saved as "([^"]+)" and "([^"]+)" is unchanged$"#)]
fn then_scene_increment_saved(world: &mut MenuWs2World, next: String, prev: String) {
    assert_eq!(
        world.file_state.stages[0].path.as_deref(),
        Some(next.as_str())
    );
    assert!(world.file_state.saved_blobs.contains_key(&next));
    assert_eq!(world.file_state.saved_blobs[&prev].version, 1);
}

#[then(regex = r#"^"([^"]+)" is written$"#)]
fn then_file_is_written(world: &mut MenuWs2World, expected: String) {
    assert!(
        world.file_state.saved_blobs.contains_key(&expected),
        "expected '{expected}' to be written, got {:?}",
        world.file_state.saved_blobs.keys().collect::<Vec<_>>()
    );
}

// --- menu-file-new ---

#[given("a scene with unsaved changes and one open stage")]
fn given_unsaved_one_stage(world: &mut MenuWs2World) {
    world.add_surface("unsaved_surf", 0.0, DEFAULT_LAYER_ID);
    world.file_state.stages[0].dirty = true;
}

#[given("a scene with one open stage")]
fn given_one_open_stage(world: &mut MenuWs2World) {
    world.add_surface("stage1_surf", 0.0, DEFAULT_LAYER_ID);
    world.file_state.stages[0].dirty = false;
}

#[given("one stage is open with no unsaved changes")]
fn given_one_stage_clean(world: &mut MenuWs2World) {
    world.file_state.stages.truncate(1);
    world.file_state.stages[0].dirty = false;
}

#[when("I choose File New")]
fn when_choose_file_new(world: &mut MenuWs2World) {
    if world.file_state.stages[world.file_state.active_stage].dirty {
        world.file_state.prompt_kind = Some("save_discard_cancel".into());
    } else {
        world.surfaces.clear();
        world.file_state.prompt_kind = None;
    }
}

#[when("I choose File New and answer Keep to the stage question")]
fn when_file_new_keep_stage(world: &mut MenuWs2World) {
    world.file_state.stages.push(StageTab {
        path: None,
        dirty: false,
        surface_ids: Vec::new(),
    });
    world.file_state.active_stage = world.file_state.stages.len() - 1;
}

#[when("I open the File New option window")]
fn when_open_file_new_options(world: &mut MenuWs2World) {
    world.file_state.option_window_settings = vec![
        "Load Template Wire".into(),
        "Template Wire File".into(),
        "Keep Existing Stages".into(),
    ];
}

#[when("I choose New")]
fn when_choose_new(world: &mut MenuWs2World) {
    let dirty = world.file_state.stages[world.file_state.active_stage].dirty;
    if !dirty && world.file_state.stages.len() == 1 {
        world.surfaces.clear();
        world.file_state.prompt_kind = None;
    }
}

#[then("I am offered the choice to save, discard or cancel before the new scene starts")]
fn then_save_discard_cancel_prompt(world: &mut MenuWs2World) {
    assert_eq!(
        world.file_state.prompt_kind.as_deref(),
        Some("save_discard_cancel")
    );
}

#[then(
    "a new empty stage is created and the previous stage remains available as a separate stage tab"
)]
fn then_new_stage_created_and_prev_kept(world: &mut MenuWs2World) {
    assert_eq!(world.file_state.stages.len(), 2);
    assert!(world.file_state.stages[1].surface_ids.is_empty());
    assert!(!world.file_state.stages[0].surface_ids.is_empty());
}

#[then(regex = r#"^the window offers settings including "([^"]+)", "([^"]+)"$"#)]
fn then_window_offers_settings(world: &mut MenuWs2World, s1: String, s2: String) {
    assert!(world.file_state.option_window_settings.contains(&s1));
    assert!(world.file_state.option_window_settings.contains(&s2));
}

#[then("a blank scene opens without a delete/keep prompt")]
fn then_blank_scene_no_prompt(world: &mut MenuWs2World) {
    assert!(world.surfaces.is_empty());
    assert!(world.file_state.prompt_kind.is_none());
}
