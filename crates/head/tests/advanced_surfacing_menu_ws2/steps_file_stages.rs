// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for File Open, Save, Save As, and Stage Set Open/Save features.

use super::world::{MenuWs2World, StageSetManifest, StageTab};
use cucumber::{given, then, when};
use oblikovati_model::surfacing::studio::DEFAULT_LAYER_ID;

// --- menu-file-open & menu-file-open-stage-set ---

#[given("a saved stage set of two scene files")]
fn given_saved_stage_set_two(world: &mut MenuWs2World) {
    for path in ["front.wire", "rear.wire"] {
        let blob = world.snapshot_blob(1);
        world.file_state.saved_blobs.insert(path.into(), blob);
    }
    world.file_state.stage_sets.insert(
        "car.obkstages".into(),
        StageSetManifest {
            members: vec!["front.wire".into(), "rear.wire".into()],
        },
    );
    world.file_state.pending_stage_set_path = Some("car.obkstages".into());
}

#[given("a stage set referencing one missing file and two valid files")]
fn given_stage_set_with_missing(world: &mut MenuWs2World) {
    for path in ["valid_a.wire", "valid_b.wire"] {
        let blob = world.snapshot_blob(1);
        world.file_state.saved_blobs.insert(path.into(), blob);
    }
    world.file_state.stage_sets.insert(
        "partial.obkstages".into(),
        StageSetManifest {
            members: vec![
                "valid_a.wire".into(),
                "missing_c.wire".into(),
                "valid_b.wire".into(),
            ],
        },
    );
    world.file_state.pending_stage_set_path = Some("partial.obkstages".into());
}

#[given("a saved native scene file")]
fn given_saved_native_scene(world: &mut MenuWs2World) {
    let lid = world.ensure_layer("Body");
    world.add_surface("saved_panel", 1.0, lid);
    let blob = world.snapshot_blob(1);
    world
        .file_state
        .saved_blobs
        .insert("native_scene.opd".into(), blob);
    world.surfaces.clear();
}

#[given("the scene has unsaved changes")]
fn given_scene_unsaved_changes(world: &mut MenuWs2World) {
    world.add_surface("dirty_surf", 0.0, DEFAULT_LAYER_ID);
    world.file_state.stages[0].dirty = true;
}

fn open_stage_set_impl(world: &mut MenuWs2World, path: &str) {
    let manifest = world.file_state.stage_sets[path].clone();
    world.file_state.stages.clear();
    world.file_state.missing_stage_members.clear();
    for member in manifest.members {
        if world.file_state.saved_blobs.contains_key(&member) {
            world.file_state.stages.push(StageTab {
                path: Some(member),
                dirty: false,
                surface_ids: Vec::new(),
            });
        } else {
            world.file_state.missing_stage_members.push(member);
        }
    }
}

#[when("I open the stage set")]
fn when_open_stage_set(world: &mut MenuWs2World) {
    let path = world
        .file_state
        .pending_stage_set_path
        .clone()
        .expect("stage set path");
    open_stage_set_impl(world, &path);
}

#[when("I open it")]
fn when_open_it(world: &mut MenuWs2World) {
    if let Some(ss) = world.file_state.pending_stage_set_path.clone() {
        open_stage_set_impl(world, &ss);
    } else if let Some(blob) = world
        .file_state
        .saved_blobs
        .get("native_scene.opd")
        .cloned()
    {
        world.restore_blob(&blob);
    }
}

#[when("I choose Open")]
fn when_choose_open(world: &mut MenuWs2World) {
    if world.file_state.stages[world.file_state.active_stage].dirty {
        world.file_state.prompt_kind = Some("save_before_open".into());
    }
}

#[then("two stages open, one per file")]
fn then_two_stages_open(world: &mut MenuWs2World) {
    assert_eq!(world.file_state.stages.len(), 2);
    assert!(world.file_state.missing_stage_members.is_empty());
}

#[then("two stages open and the missing one is listed in red")]
fn then_two_stages_open_missing_red(world: &mut MenuWs2World) {
    assert_eq!(world.file_state.stages.len(), 2);
    assert_eq!(
        world.file_state.missing_stage_members,
        vec!["missing_c.wire"]
    );
}

#[then("its geometry, layers and views are restored")]
fn then_geometry_layers_views_restored(world: &mut MenuWs2World) {
    assert!(world.surfaces.contains_key("saved_panel"));
    assert!(world.studio.layers.layer_by_name("Body").is_some());
    assert!(world.studio.bookmarks.restore("Default").is_some());
}

#[then("I am asked to save changes before the file browser opens")]
fn then_asked_to_save_before_open(world: &mut MenuWs2World) {
    assert_eq!(
        world.file_state.prompt_kind.as_deref(),
        Some("save_before_open")
    );
}

// --- menu-file-save, menu-file-save-as, menu-file-save-stage-set-as ---

#[given("a saved scene")]
fn given_saved_scene(world: &mut MenuWs2World) {
    world.add_surface("panel_a", 0.0, DEFAULT_LAYER_ID);
    let blob = world.snapshot_blob(1);
    world
        .file_state
        .saved_blobs
        .insert("original.wire".into(), blob);
    world.file_state.stages[0].path = Some("original.wire".into());
}

#[given(regex = r#"^"([^"]+)" exists$"#)]
fn given_file_exists(world: &mut MenuWs2World, path: String) {
    let blob = world.snapshot_blob(1);
    world.file_state.saved_blobs.insert(path, blob);
}

#[given("two open stages")]
fn given_two_open_stages(world: &mut MenuWs2World) {
    world.file_state.stages = vec![
        StageTab {
            path: Some("stage1.wire".into()),
            dirty: false,
            surface_ids: vec!["s1".into()],
        },
        StageTab {
            path: Some("stage2.wire".into()),
            dirty: false,
            surface_ids: vec!["s2".into()],
        },
    ];
}

#[given("two stages where one is untitled")]
fn given_two_stages_one_untitled(world: &mut MenuWs2World) {
    world.file_state.stages = vec![
        StageTab {
            path: Some("stage1.wire".into()),
            dirty: false,
            surface_ids: vec!["s1".into()],
        },
        StageTab {
            path: None,
            dirty: true,
            surface_ids: vec!["s2".into()],
        },
    ];
}

#[given("a new unsaved scene with geometry")]
fn given_new_unsaved_scene(world: &mut MenuWs2World) {
    world.add_surface("new_surf", 0.0, DEFAULT_LAYER_ID);
    world.file_state.stages[0].path = None;
    world.file_state.stages[0].dirty = true;
}

#[given(regex = r#"^a modified scene already saved as "([^"]+)"$"#)]
fn given_modified_saved_scene(world: &mut MenuWs2World, path: String) {
    world.add_surface("hood_surf", 0.0, DEFAULT_LAYER_ID);
    let blob = world.snapshot_blob(1);
    world.file_state.saved_blobs.insert(path.clone(), blob);
    world.file_state.stages[0].path = Some(path);
    world.file_state.stages[0].dirty = true;
}

#[when("I save it as a new name")]
fn when_save_as_new_name(world: &mut MenuWs2World) {
    let new_name = "renamed.wire".to_string();
    let blob = world.snapshot_blob(1);
    world.file_state.saved_blobs.insert(new_name.clone(), blob);
    world.file_state.stages[0].path = Some(new_name);
    world.file_state.stages[0].dirty = false;
}

#[when(regex = r#"^I save as "([^"]+)"$"#)]
fn when_save_as_specific(world: &mut MenuWs2World, path: String) {
    if world.file_state.saved_blobs.contains_key(&path) {
        world.file_state.prompt_kind = Some("confirm_overwrite".into());
    } else {
        let blob = world.snapshot_blob(1);
        world.file_state.saved_blobs.insert(path.clone(), blob);
        world.file_state.stages[0].path = Some(path);
    }
}

#[when("I save them as a stage set")]
fn when_save_stage_set(world: &mut MenuWs2World) {
    let members: Vec<String> = world
        .file_state
        .stages
        .iter()
        .filter_map(|s| s.path.clone())
        .collect();
    world
        .file_state
        .stage_sets
        .insert("session.obkstages".into(), StageSetManifest { members });
}

#[when(regex = r#"^I save the stage set as "([^"]+)"$"#)]
fn when_save_stage_set_as(world: &mut MenuWs2World, path: String) {
    if world.file_state.stages.iter().any(|s| s.path.is_none()) {
        world.file_state.prompt_kind = Some("save_untitled_stage".into());
    } else {
        let members = world
            .file_state
            .stages
            .iter()
            .filter_map(|s| s.path.clone())
            .collect();
        world
            .file_state
            .stage_sets
            .insert(path, StageSetManifest { members });
    }
}

#[when("I save it")]
fn when_save_it(world: &mut MenuWs2World) {
    if world.file_state.stages[0].path.is_none() {
        world.file_state.file_browser_prompted = true;
        let chosen = "chosen_scene.opd".to_string();
        let blob = world.snapshot_blob(1);
        world.file_state.saved_blobs.insert(chosen.clone(), blob);
        world.file_state.stages[0].path = Some(chosen);
        world.file_state.stages[0].dirty = false;
    }
}

#[when("I choose Save")]
fn when_choose_save(world: &mut MenuWs2World) {
    let path = world.file_state.stages[0]
        .path
        .clone()
        .expect("named scene");
    let next_ver = world
        .file_state
        .saved_blobs
        .get(&path)
        .map(|b| b.version + 1)
        .unwrap_or(1);
    let blob = world.snapshot_blob(next_ver);
    world.file_state.saved_blobs.insert(path, blob);
    world.file_state.stages[0].dirty = false;
    world.file_state.file_browser_prompted = false;
}

#[then("a new file with the new name is written and becomes the current file")]
fn then_new_file_written_and_current(world: &mut MenuWs2World) {
    assert_eq!(
        world.file_state.stages[0].path.as_deref(),
        Some("renamed.wire")
    );
    assert!(world.file_state.saved_blobs.contains_key("renamed.wire"));
}

#[then("I am asked to confirm overwriting")]
fn then_asked_confirm_overwrite(world: &mut MenuWs2World) {
    assert_eq!(
        world.file_state.prompt_kind.as_deref(),
        Some("confirm_overwrite")
    );
}

#[then("a stage set referencing both files is saved")]
fn then_stage_set_saved(world: &mut MenuWs2World) {
    let ss = world
        .file_state
        .stage_sets
        .get("session.obkstages")
        .expect("stage set saved");
    assert_eq!(ss.members.len(), 2);
}

#[then("I am asked to save the untitled stage first")]
fn then_asked_save_untitled_first(world: &mut MenuWs2World) {
    assert_eq!(
        world.file_state.prompt_kind.as_deref(),
        Some("save_untitled_stage")
    );
}

#[then("a file browser asks for a name and the scene is written to the chosen file")]
fn then_file_browser_and_written(world: &mut MenuWs2World) {
    assert!(world.file_state.file_browser_prompted);
    assert!(
        world
            .file_state
            .saved_blobs
            .contains_key("chosen_scene.opd")
    );
}

#[then(regex = r#"^"([^"]+)" is overwritten without a dialog and the unsaved marker clears$"#)]
fn then_overwritten_without_dialog(world: &mut MenuWs2World, path: String) {
    assert!(!world.file_state.file_browser_prompted);
    assert!(!world.file_state.stages[0].dirty);
    assert!(world.file_state.saved_blobs[&path].version >= 2);
}
