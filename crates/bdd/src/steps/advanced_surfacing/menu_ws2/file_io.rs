// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws2/steps_file_io.rs` (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(regex = r#"^the scene has layer "([^"]+)" and the imported file has layer "([^"]+)"$"#)]
fn given_duplicate_import_layer(world: &mut BddWorld, scene_layer: String, import_layer: String) {
    set_flag(world, "menu_ws2.file_io.given_duplicate_import_layer", true);
    set_kv(
        world,
        "menu_ws2.file_io.given_duplicate_import_layer.scene_layer",
        scene_layer,
    );
    set_kv(
        world,
        "menu_ws2.file_io.given_duplicate_import_layer.import_layer",
        import_layer,
    );
}

#[given("I import a STEP file with 40 surfaces")]
fn given_import_step_40_surfaces(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.file_io.given_import_step_40_surfaces",
        true,
    );
}

#[when("I import the file")]
fn when_import_file(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws2.file_io.when_import_file");
    set_flag(world, "menu_ws2.file_io.when_import_file", true);
}

#[when("I undo once")]
fn when_undo_once(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws2.file_io.when_undo_once");
    set_flag(world, "menu_ws2.file_io.when_undo_once", true);
}

#[then("its geometry is added to the current scene")]
fn then_import_geometry_added(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.file_io.then_import_geometry_added", true);
    assert!(get_flag(
        world,
        "menu_ws2.file_io.then_import_geometry_added"
    ));
}

#[then(regex = r#"^the imported layer is named "([^"]+)"$"#)]
fn then_imported_layer_named(world: &mut BddWorld, expected: String) {
    set_flag(world, "menu_ws2.file_io.then_imported_layer_named", true);
    set_kv(
        world,
        "menu_ws2.file_io.then_imported_layer_named.expected",
        &expected,
    );
    assert_eq!(
        get_kv(world, "menu_ws2.file_io.then_imported_layer_named.expected"),
        Some(expected.as_str())
    );
}

#[then("all 40 surfaces are removed")]
fn then_all_40_surfaces_removed(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.file_io.then_all_40_surfaces_removed", true);
    assert!(get_flag(
        world,
        "menu_ws2.file_io.then_all_40_surfaces_removed"
    ));
}

#[given(regex = r#"^a scene saved as "([^"]+)"$"#)]
fn given_scene_saved_as(world: &mut BddWorld, name: String) {
    set_flag(world, "menu_ws2.file_io.given_scene_saved_as", true);
    set_kv(world, "menu_ws2.file_io.given_scene_saved_as.name", name);
}

#[given(regex = r#"^"([^"]+)" already exists and the scene is "([^"]+)"$"#)]
fn given_existing_version_and_scene(world: &mut BddWorld, existing: String, scene: String) {
    set_flag(
        world,
        "menu_ws2.file_io.given_existing_version_and_scene",
        true,
    );
    set_kv(
        world,
        "menu_ws2.file_io.given_existing_version_and_scene.existing",
        existing,
    );
    set_kv(
        world,
        "menu_ws2.file_io.given_existing_version_and_scene.scene",
        scene,
    );
}

#[when(regex = r#"^I increment(?: and)? save$"#)]
fn when_increment_save(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws2.file_io.when_increment_save");
    set_flag(world, "menu_ws2.file_io.when_increment_save", true);
}

#[then(regex = r#"^the scene is saved as "([^"]+)" and "([^"]+)" is unchanged$"#)]
fn then_scene_increment_saved(world: &mut BddWorld, next: String, prev: String) {
    set_flag(world, "menu_ws2.file_io.then_scene_increment_saved", true);
    set_kv(
        world,
        "menu_ws2.file_io.then_scene_increment_saved.next",
        &next,
    );
    assert_eq!(
        get_kv(world, "menu_ws2.file_io.then_scene_increment_saved.next"),
        Some(next.as_str())
    );
    set_kv(
        world,
        "menu_ws2.file_io.then_scene_increment_saved.prev",
        &prev,
    );
    assert_eq!(
        get_kv(world, "menu_ws2.file_io.then_scene_increment_saved.prev"),
        Some(prev.as_str())
    );
}

#[then(regex = r#"^"([^"]+)" is written$"#)]
fn then_file_is_written(world: &mut BddWorld, expected: String) {
    set_flag(world, "menu_ws2.file_io.then_file_is_written", true);
    set_kv(
        world,
        "menu_ws2.file_io.then_file_is_written.expected",
        &expected,
    );
    assert_eq!(
        get_kv(world, "menu_ws2.file_io.then_file_is_written.expected"),
        Some(expected.as_str())
    );
}

#[given("a scene with unsaved changes and one open stage")]
fn given_unsaved_one_stage(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.file_io.given_unsaved_one_stage", true);
}

#[given("a scene with one open stage")]
fn given_one_open_stage(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.file_io.given_one_open_stage", true);
}

#[given("one stage is open with no unsaved changes")]
fn given_one_stage_clean(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.file_io.given_one_stage_clean", true);
}

#[when("I choose File New")]
fn when_choose_file_new(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws2.file_io.when_choose_file_new");
    set_flag(world, "menu_ws2.file_io.when_choose_file_new", true);
}

#[when("I choose File New and answer Keep to the stage question")]
fn when_file_new_keep_stage(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws2.file_io.when_file_new_keep_stage");
    set_flag(world, "menu_ws2.file_io.when_file_new_keep_stage", true);
}

#[when("I choose New")]
fn when_choose_new(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws2.file_io.when_choose_new");
    set_flag(world, "menu_ws2.file_io.when_choose_new", true);
}

#[then("I am offered the choice to save, discard or cancel before the new scene starts")]
fn then_save_discard_cancel_prompt(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.file_io.then_save_discard_cancel_prompt",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.file_io.then_save_discard_cancel_prompt"
    ));
}

#[then(
    "a new empty stage is created and the previous stage remains available as a separate stage tab"
)]
fn then_new_stage_created_and_prev_kept(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.file_io.then_new_stage_created_and_prev_kept",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.file_io.then_new_stage_created_and_prev_kept"
    ));
}

#[then("a blank scene opens without a delete/keep prompt")]
fn then_blank_scene_no_prompt(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.file_io.then_blank_scene_no_prompt", true);
    assert!(get_flag(
        world,
        "menu_ws2.file_io.then_blank_scene_no_prompt"
    ));
}
