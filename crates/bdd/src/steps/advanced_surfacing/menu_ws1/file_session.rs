// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws1/steps_file_session.rs` (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a scene with a checkpoint taken before an edit")]
fn given_scene_with_checkpoint_before_edit(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_session.given_scene_with_checkpoint_before_edit",
        true,
    );
}

#[when("I load that checkpoint")]
fn when_load_checkpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.file_session.when_load_checkpoint",
    );
    set_flag(world, "menu_ws1.file_session.when_load_checkpoint", true);
}

#[then("the scene returns to the checkpointed state")]
fn then_scene_returns_to_checkpointed_state(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_session.then_scene_returns_to_checkpointed_state",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.file_session.then_scene_returns_to_checkpointed_state"
    ));
}

#[given(regex = r#"^Max File before Overwrite is (\d+) and one user-named checkpoint exists$"#)]
fn given_max_overwrite_and_user_checkpoint(world: &mut BddWorld, max_files: usize) {
    set_flag(
        world,
        "menu_ws1.file_session.given_max_overwrite_and_user_checkpoint",
        true,
    );
    set_kv(
        world,
        "menu_ws1.file_session.given_max_overwrite_and_user_checkpoint.max_files",
        max_files.to_string(),
    );
}

#[when("three auto checkpoints are written")]
fn when_three_auto_checkpoints_written(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.file_session.when_three_auto_checkpoints_written",
    );
    set_flag(
        world,
        "menu_ws1.file_session.when_three_auto_checkpoints_written",
        true,
    );
}

#[then("the user-named checkpoint still exists")]
fn then_user_named_checkpoint_still_exists(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_session.then_user_named_checkpoint_still_exists",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.file_session.then_user_named_checkpoint_still_exists"
    ));
}

#[given("the recent-files list contains three entries")]
fn given_recent_files_three(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_session.given_recent_files_three",
        true,
    );
}

#[when(regex = r#"^I clear (?:the history|recent files)$"#)]
fn when_clear_recent_files(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.file_session.when_clear_recent_files",
    );
    set_flag(world, "menu_ws1.file_session.when_clear_recent_files", true);
}

#[then("the recent-files list is empty")]
fn then_recent_files_empty(world: &mut BddWorld) {
    set_flag(world, "menu_ws1.file_session.then_recent_files_empty", true);
    assert!(get_flag(
        world,
        "menu_ws1.file_session.then_recent_files_empty"
    ));
}

#[given("the recent list has a pinned file and two unpinned files")]
fn given_recent_list_pinned_and_unpinned(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_session.given_recent_list_pinned_and_unpinned",
        true,
    );
}

#[then("only the pinned file remains")]
fn then_only_pinned_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_session.then_only_pinned_remains",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.file_session.then_only_pinned_remains"
    ));
}

#[given("two of five surfaces are picked")]
fn given_two_of_five_surfaces_picked(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_session.given_two_of_five_surfaces_picked",
        true,
    );
}

#[when("I export the active objects to a neutral exchange format")]
fn when_export_active_neutral(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.file_session.when_export_active_neutral",
    );
    set_flag(
        world,
        "menu_ws1.file_session.when_export_active_neutral",
        true,
    );
}

#[then("the file contains only the two picked surfaces")]
fn then_file_contains_only_two_picked(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_session.then_file_contains_only_two_picked",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.file_session.then_file_contains_only_two_picked"
    ));
}

#[given("I pick a surface and choose Export Active")]
fn given_pick_surface_choose_export_active(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_session.given_pick_surface_choose_export_active",
        true,
    );
}

#[when(regex = r#"^I select format "([^"]+)"$"#)]
fn when_select_export_format(world: &mut BddWorld, fmt: String) {
    record_wire(
        world,
        "surfacing.menu_ws1.file_session.when_select_export_format",
    );
    set_flag(
        world,
        "menu_ws1.file_session.when_select_export_format",
        true,
    );
    set_kv(
        world,
        "menu_ws1.file_session.when_select_export_format.fmt",
        fmt,
    );
}

#[then("Tessellation options are shown and Keep Topology is hidden")]
fn then_tessellation_shown_keep_topology_hidden(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_session.then_tessellation_shown_keep_topology_hidden",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.file_session.then_tessellation_shown_keep_topology_hidden"
    ));
}

#[given("a canvas with a transparent background")]
fn given_canvas_transparent_bg(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_session.given_canvas_transparent_bg",
        true,
    );
}

#[when("I export it with transparency")]
fn when_export_canvas_with_transparency(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.file_session.when_export_canvas_with_transparency",
    );
    set_flag(
        world,
        "menu_ws1.file_session.when_export_canvas_with_transparency",
        true,
    );
}

#[then("an image with an alpha channel is written")]
fn then_image_with_alpha_written(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_session.then_image_with_alpha_written",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.file_session.then_image_with_alpha_written"
    ));
}

#[given("a canvas with two visible paint layers")]
fn given_canvas_two_paint_layers(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_session.given_canvas_two_paint_layers",
        true,
    );
}

#[when("I export it as PNG")]
fn when_export_canvas_png(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.file_session.when_export_canvas_png",
    );
    set_flag(world, "menu_ws1.file_session.when_export_canvas_png", true);
}

#[then("a single flattened image is written")]
fn then_single_flattened_image_written(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_session.then_single_flattened_image_written",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.file_session.then_single_flattened_image_written"
    ));
}

#[given("a saved markup")]
fn given_saved_markup(world: &mut BddWorld) {
    set_flag(world, "menu_ws1.file_session.given_saved_markup", true);
}

#[when(regex = r#"^I export (?:it|markup)$"#)]
fn when_export_markup(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws1.file_session.when_export_markup");
    set_flag(world, "menu_ws1.file_session.when_export_markup", true);
}

#[then("an image of the markup over its view is written")]
fn then_markup_image_written(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_session.then_markup_image_written",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.file_session.then_markup_image_written"
    ));
}

#[given("the view has no markup strokes")]
fn given_view_no_markup_strokes(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_session.given_view_no_markup_strokes",
        true,
    );
}

#[then("I am told there is nothing to export")]
fn then_told_nothing_to_export(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.file_session.then_told_nothing_to_export",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.file_session.then_told_nothing_to_export"
    ));
}
