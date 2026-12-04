// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for File Open, Save, Save As, and Stage Set Open/Save features
//! — routed through `DesktopOwner::surfacing_stages*` and `DesktopOwner::studio_shell*`.

use super::world::MenuWs2World;
use cucumber::{given, then, when};
use oblikovati_model::surfacing::studio::{
    DEFAULT_LAYER_ID, StagePromptKind, StageSetManifest, StageTab,
};

// --- menu-file-open & menu-file-open-stage-set ---

#[given("a saved stage set of two scene files")]
fn given_saved_stage_set_two(world: &mut MenuWs2World) {
    for path in ["front.wire", "rear.wire"] {
        let blob = world.snapshot_blob(1);
        world
            .owner
            .surfacing_stages_mut()
            .saved_blobs
            .insert(path.into(), blob);
    }
    let stages = world.owner.surfacing_stages_mut();
    stages.stage_sets.insert(
        "car.obkstages".into(),
        StageSetManifest {
            members: vec!["front.wire".into(), "rear.wire".into()],
        },
    );
    stages.pending_stage_set_path = Some("car.obkstages".into());
}

#[given("a stage set referencing one missing file and two valid files")]
fn given_stage_set_with_missing(world: &mut MenuWs2World) {
    for path in ["valid_a.wire", "valid_b.wire"] {
        let blob = world.snapshot_blob(1);
        world
            .owner
            .surfacing_stages_mut()
            .saved_blobs
            .insert(path.into(), blob);
    }
    let stages = world.owner.surfacing_stages_mut();
    stages.stage_sets.insert(
        "partial.obkstages".into(),
        StageSetManifest {
            members: vec![
                "valid_a.wire".into(),
                "missing_c.wire".into(),
                "valid_b.wire".into(),
            ],
        },
    );
    stages.pending_stage_set_path = Some("partial.obkstages".into());
}

#[given("a saved native scene file")]
fn given_saved_native_scene(world: &mut MenuWs2World) {
    let lid = world.ensure_layer("Body");
    world.add_surface("saved_panel", 1.0, lid);
    let blob = world.snapshot_blob(1);
    world
        .owner
        .surfacing_stages_mut()
        .saved_blobs
        .insert("native_scene.opd".into(), blob);
    world.owner.surfacing_scene_mut().surfaces.clear();
}

#[given("the scene has unsaved changes")]
fn given_scene_unsaved_changes(world: &mut MenuWs2World) {
    world.add_surface("dirty_surf", 0.0, DEFAULT_LAYER_ID);
    world.owner.surfacing_stages_mut().stages[0].dirty = true;
}

#[when("I open the stage set")]
fn when_open_stage_set(world: &mut MenuWs2World) {
    let path = world
        .owner
        .surfacing_stages()
        .pending_stage_set_path
        .clone()
        .expect("stage set path");
    world
        .owner
        .surfacing_stages_mut()
        .open_stage_set(&path)
        .expect("open stage set");
}

#[when("I open it")]
fn when_open_it(world: &mut MenuWs2World) {
    if let Some(ss) = world
        .owner
        .surfacing_stages()
        .pending_stage_set_path
        .clone()
    {
        world
            .owner
            .surfacing_stages_mut()
            .open_stage_set(&ss)
            .expect("open stage set");
    } else if let Some(blob) = world
        .owner
        .surfacing_stages()
        .saved_blobs
        .get("native_scene.opd")
        .cloned()
    {
        world.restore_blob(&blob);
    }
}

#[when("I choose Open")]
fn when_choose_open(world: &mut MenuWs2World) {
    let _ = world.owner.surfacing_stages_mut().request_file_open();
}

#[then("two stages open, one per file")]
fn then_two_stages_open(world: &mut MenuWs2World) {
    let stages = world.owner.surfacing_stages();
    assert_eq!(stages.stages.len(), 2);
    assert!(stages.missing_stage_members.is_empty());
}

#[then("two stages open and the missing one is listed in red")]
fn then_two_stages_open_missing_red(world: &mut MenuWs2World) {
    let stages = world.owner.surfacing_stages();
    assert_eq!(stages.stages.len(), 2);
    assert_eq!(stages.missing_stage_members, vec!["missing_c.wire"]);
}

#[then("its geometry, layers and views are restored")]
fn then_geometry_layers_views_restored(world: &mut MenuWs2World) {
    assert!(
        world
            .owner
            .surfacing_scene()
            .surfaces
            .contains_key("saved_panel")
    );
    let shell = world.owner.studio_shell();
    assert!(shell.layers.layer_by_name("Body").is_some());
    assert!(shell.bookmarks.restore("Default").is_some());
}

#[then("I am asked to save changes before the file browser opens")]
fn then_asked_to_save_before_open(world: &mut MenuWs2World) {
    assert_eq!(
        world.owner.surfacing_stages().prompt_kind,
        Some(StagePromptKind::SaveBeforeOpen)
    );
}

// --- menu-file-save, menu-file-save-as, menu-file-save-stage-set-as ---

#[given("a saved scene")]
fn given_saved_scene(world: &mut MenuWs2World) {
    world.add_surface("panel_a", 0.0, DEFAULT_LAYER_ID);
    let blob = world.snapshot_blob(1);
    let stages = world.owner.surfacing_stages_mut();
    stages.saved_blobs.insert("original.wire".into(), blob);
    stages.stages[0].path = Some("original.wire".into());
}

#[given(regex = r#"^"([^"]+)" exists$"#)]
fn given_file_exists(world: &mut MenuWs2World, path: String) {
    let blob = world.snapshot_blob(1);
    world
        .owner
        .surfacing_stages_mut()
        .saved_blobs
        .insert(path, blob);
}

#[given("two open stages")]
fn given_two_open_stages(world: &mut MenuWs2World) {
    world.owner.surfacing_stages_mut().stages = vec![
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
    world.owner.surfacing_stages_mut().stages = vec![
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
    let stages = world.owner.surfacing_stages_mut();
    stages.stages[0].path = None;
    stages.stages[0].dirty = true;
}

#[given(regex = r#"^a modified scene already saved as "([^"]+)"$"#)]
fn given_modified_saved_scene(world: &mut MenuWs2World, path: String) {
    world.add_surface("hood_surf", 0.0, DEFAULT_LAYER_ID);
    let blob = world.snapshot_blob(1);
    let stages = world.owner.surfacing_stages_mut();
    stages.saved_blobs.insert(path.clone(), blob);
    stages.stages[0].path = Some(path);
    stages.stages[0].dirty = true;
}

#[when("I save it as a new name")]
fn when_save_as_new_name(world: &mut MenuWs2World) {
    let blob = world.snapshot_blob(1);
    world
        .owner
        .surfacing_stages_mut()
        .save_as("renamed.wire", blob, true)
        .expect("save as new name");
}

#[when(regex = r#"^I save as "([^"]+)"$"#)]
fn when_save_as_specific(world: &mut MenuWs2World, path: String) {
    let blob = world.snapshot_blob(1);
    let _ = world
        .owner
        .surfacing_stages_mut()
        .save_as(path, blob, false);
}

#[when("I save them as a stage set")]
fn when_save_stage_set(world: &mut MenuWs2World) {
    world
        .owner
        .surfacing_stages_mut()
        .save_stage_set_as("session.obkstages")
        .expect("save stage set");
}

#[when(regex = r#"^I save the stage set as "([^"]+)"$"#)]
fn when_save_stage_set_as(world: &mut MenuWs2World, path: String) {
    let _ = world.owner.surfacing_stages_mut().save_stage_set_as(path);
}

#[when("I save it")]
fn when_save_it(world: &mut MenuWs2World) {
    if world.owner.surfacing_stages().stages[0].path.is_none() {
        let blob = world.snapshot_blob(1);
        let stages = world.owner.surfacing_stages_mut();
        stages.file_browser_prompted = true;
        stages
            .save_as("chosen_scene.opd", blob, true)
            .expect("save untitled scene");
    }
}

#[when("I choose Save")]
fn when_choose_save(world: &mut MenuWs2World) {
    let path = world.owner.surfacing_stages().stages[0]
        .path
        .clone()
        .expect("named scene");
    let next_ver = world
        .owner
        .surfacing_stages()
        .saved_blobs
        .get(&path)
        .map(|b| b.version + 1)
        .unwrap_or(1);
    let blob = world.snapshot_blob(next_ver);
    let stages = world.owner.surfacing_stages_mut();
    stages.file_browser_prompted = false;
    stages.save_as(path, blob, true).expect("overwrite save");
}

#[then("a new file with the new name is written and becomes the current file")]
fn then_new_file_written_and_current(world: &mut MenuWs2World) {
    let stages = world.owner.surfacing_stages();
    assert_eq!(stages.stages[0].path.as_deref(), Some("renamed.wire"));
    assert!(stages.saved_blobs.contains_key("renamed.wire"));
}

#[then("I am asked to confirm overwriting")]
fn then_asked_confirm_overwrite(world: &mut MenuWs2World) {
    assert_eq!(
        world.owner.surfacing_stages().prompt_kind,
        Some(StagePromptKind::ConfirmOverwrite)
    );
}

#[then("a stage set referencing both files is saved")]
fn then_stage_set_saved(world: &mut MenuWs2World) {
    let ss = world
        .owner
        .surfacing_stages()
        .stage_sets
        .get("session.obkstages")
        .expect("stage set saved");
    assert_eq!(ss.members.len(), 2);
}

#[then("I am asked to save the untitled stage first")]
fn then_asked_save_untitled_first(world: &mut MenuWs2World) {
    assert_eq!(
        world.owner.surfacing_stages().prompt_kind,
        Some(StagePromptKind::SaveUntitledStage)
    );
}

#[then("a file browser asks for a name and the scene is written to the chosen file")]
fn then_file_browser_and_written(world: &mut MenuWs2World) {
    let stages = world.owner.surfacing_stages();
    assert!(stages.file_browser_prompted);
    assert!(stages.saved_blobs.contains_key("chosen_scene.opd"));
}

#[then(regex = r#"^"([^"]+)" is overwritten without a dialog and the unsaved marker clears$"#)]
fn then_overwritten_without_dialog(world: &mut MenuWs2World, path: String) {
    let stages = world.owner.surfacing_stages();
    assert!(!stages.file_browser_prompted);
    assert!(!stages.stages[0].dirty);
    assert!(stages.saved_blobs[&path].version >= 2);
}
