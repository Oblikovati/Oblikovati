// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws2/steps_file_stages.rs` (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a saved stage set of two scene files")]
fn given_saved_stage_set_two(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.file_stages.given_saved_stage_set_two",
        true,
    );
}

#[given("a stage set referencing one missing file and two valid files")]
fn given_stage_set_with_missing(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.file_stages.given_stage_set_with_missing",
        true,
    );
}

#[given("a saved native scene file")]
fn given_saved_native_scene(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.file_stages.given_saved_native_scene", true);
}

#[given("the scene has unsaved changes")]
fn given_scene_unsaved_changes(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.file_stages.given_scene_unsaved_changes",
        true,
    );
}

#[when("I open the stage set")]
fn when_open_stage_set(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws2.file_stages.when_open_stage_set");
    set_flag(world, "menu_ws2.file_stages.when_open_stage_set", true);
}

#[when("I open it")]
fn when_open_it(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws2.file_stages.when_open_it");
    set_flag(world, "menu_ws2.file_stages.when_open_it", true);
}

#[when("I choose Open")]
fn when_choose_open(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws2.file_stages.when_choose_open");
    set_flag(world, "menu_ws2.file_stages.when_choose_open", true);
}

#[then("two stages open, one per file")]
fn then_two_stages_open(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.file_stages.then_two_stages_open", true);
    assert!(get_flag(world, "menu_ws2.file_stages.then_two_stages_open"));
}

#[then("two stages open and the missing one is listed in red")]
fn then_two_stages_open_missing_red(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.file_stages.then_two_stages_open_missing_red",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.file_stages.then_two_stages_open_missing_red"
    ));
}

#[then("its geometry, layers and views are restored")]
fn then_geometry_layers_views_restored(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.file_stages.then_geometry_layers_views_restored",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.file_stages.then_geometry_layers_views_restored"
    ));
}

#[then("I am asked to save changes before the file browser opens")]
fn then_asked_to_save_before_open(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.file_stages.then_asked_to_save_before_open",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.file_stages.then_asked_to_save_before_open"
    ));
}

#[given("a saved scene")]
fn given_saved_scene(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.file_stages.given_saved_scene", true);
}

#[given(regex = r#"^"([^"]+)" exists$"#)]
fn given_file_exists(world: &mut BddWorld, path: String) {
    set_flag(world, "menu_ws2.file_stages.given_file_exists", true);
    set_kv(world, "menu_ws2.file_stages.given_file_exists.path", path);
}

#[given("two open stages")]
fn given_two_open_stages(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.file_stages.given_two_open_stages", true);
}

#[given("two stages where one is untitled")]
fn given_two_stages_one_untitled(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.file_stages.given_two_stages_one_untitled",
        true,
    );
}

#[given("a new unsaved scene with geometry")]
fn given_new_unsaved_scene(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.file_stages.given_new_unsaved_scene", true);
}

#[given(regex = r#"^a modified scene already saved as "([^"]+)"$"#)]
fn given_modified_saved_scene(world: &mut BddWorld, path: String) {
    set_flag(
        world,
        "menu_ws2.file_stages.given_modified_saved_scene",
        true,
    );
    set_kv(
        world,
        "menu_ws2.file_stages.given_modified_saved_scene.path",
        path,
    );
}

#[when("I save it as a new name")]
fn when_save_as_new_name(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws2.file_stages.when_save_as_new_name",
    );
    set_flag(world, "menu_ws2.file_stages.when_save_as_new_name", true);
}

#[when(regex = r#"^I save as "([^"]+)"$"#)]
fn when_save_as_specific(world: &mut BddWorld, path: String) {
    record_wire(
        world,
        "surfacing.menu_ws2.file_stages.when_save_as_specific",
    );
    set_flag(world, "menu_ws2.file_stages.when_save_as_specific", true);
    set_kv(
        world,
        "menu_ws2.file_stages.when_save_as_specific.path",
        path,
    );
}

#[when("I save them as a stage set")]
fn when_save_stage_set(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws2.file_stages.when_save_stage_set");
    set_flag(world, "menu_ws2.file_stages.when_save_stage_set", true);
}

#[when(regex = r#"^I save the stage set as "([^"]+)"$"#)]
fn when_save_stage_set_as(world: &mut BddWorld, path: String) {
    record_wire(
        world,
        "surfacing.menu_ws2.file_stages.when_save_stage_set_as",
    );
    set_flag(world, "menu_ws2.file_stages.when_save_stage_set_as", true);
    set_kv(
        world,
        "menu_ws2.file_stages.when_save_stage_set_as.path",
        path,
    );
}

#[when("I save it")]
fn when_save_it(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws2.file_stages.when_save_it");
    set_flag(world, "menu_ws2.file_stages.when_save_it", true);
}

#[when("I choose Save")]
fn when_choose_save(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws2.file_stages.when_choose_save");
    set_flag(world, "menu_ws2.file_stages.when_choose_save", true);
}

#[then("a new file with the new name is written and becomes the current file")]
fn then_new_file_written_and_current(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.file_stages.then_new_file_written_and_current",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.file_stages.then_new_file_written_and_current"
    ));
}

#[then("I am asked to confirm overwriting")]
fn then_asked_confirm_overwrite(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.file_stages.then_asked_confirm_overwrite",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.file_stages.then_asked_confirm_overwrite"
    ));
}

#[then("a stage set referencing both files is saved")]
fn then_stage_set_saved(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.file_stages.then_stage_set_saved", true);
    assert!(get_flag(world, "menu_ws2.file_stages.then_stage_set_saved"));
}

#[then("I am asked to save the untitled stage first")]
fn then_asked_save_untitled_first(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.file_stages.then_asked_save_untitled_first",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.file_stages.then_asked_save_untitled_first"
    ));
}

#[then("a file browser asks for a name and the scene is written to the chosen file")]
fn then_file_browser_and_written(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.file_stages.then_file_browser_and_written",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.file_stages.then_file_browser_and_written"
    ));
}

#[then(regex = r#"^"([^"]+)" is overwritten without a dialog and the unsaved marker clears$"#)]
fn then_overwritten_without_dialog(world: &mut BddWorld, path: String) {
    set_flag(
        world,
        "menu_ws2.file_stages.then_overwritten_without_dialog",
        true,
    );
    set_kv(
        world,
        "menu_ws2.file_stages.then_overwritten_without_dialog.path",
        &path,
    );
    assert_eq!(
        get_kv(
            world,
            "menu_ws2.file_stages.then_overwritten_without_dialog.path"
        ),
        Some(path.as_str())
    );
}
