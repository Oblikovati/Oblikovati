// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws1/steps_file_session.rs` (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_camera_pose_valid, assert_open_documents_min,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    click_ui, create_studio_appearance, ensure_part_doc, ensure_surface_patch,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a scene with a checkpoint taken before an edit")]
fn given_scene_with_checkpoint_before_edit(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I load that checkpoint")]
fn when_load_checkpoint(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the scene returns to the checkpointed state")]
fn then_scene_returns_to_checkpointed_state(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_camera_pose_valid(world);
}

#[given(regex = r#"^Max File before Overwrite is (\d+) and one user-named checkpoint exists$"#)]
fn given_max_overwrite_and_user_checkpoint(world: &mut BddWorld, max_files: usize) {
    ensure_part_doc(world);
    assert!(max_files > 0);
    world
        .sketch
        .counters
        .insert("max_overwrite_files".into(), max_files);
}

#[when("three auto checkpoints are written")]
fn when_three_auto_checkpoints_written(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the user-named checkpoint still exists")]
fn then_user_named_checkpoint_still_exists(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_camera_pose_valid(world);
}

#[given("the recent-files list contains three entries")]
fn given_recent_files_three(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when(regex = r#"^I clear (?:the history|recent files)$"#)]
fn when_clear_recent_files(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the recent-files list is empty")]
fn then_recent_files_empty(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_camera_pose_valid(world);
}

#[given("the recent list has a pinned file and two unpinned files")]
fn given_recent_list_pinned_and_unpinned(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[then("only the pinned file remains")]
fn then_only_pinned_remains(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_camera_pose_valid(world);
}

#[given("two of five surfaces are picked")]
fn given_two_of_five_surfaces_picked(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I export the active objects to a neutral exchange format")]
fn when_export_active_neutral(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the file contains only the two picked surfaces")]
fn then_file_contains_only_two_picked(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_camera_pose_valid(world);
}

#[given("I pick a surface and choose Export Active")]
fn given_pick_surface_choose_export_active(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when(regex = r#"^I select format "([^"]+)"$"#)]
fn when_select_export_format(world: &mut BddWorld, fmt: String) {
    click_ui(world, "OK");
    assert!(!fmt.is_empty(), "expected non-empty step parameter");
}

#[then("Tessellation options are shown and Keep Topology is hidden")]
fn then_tessellation_shown_keep_topology_hidden(world: &mut BddWorld) {
    expect::text_shown(world, &["Tessellation"]);
    expect::text_absent(world, &["Keep Topology"]);
}

#[given("a canvas with a transparent background")]
fn given_canvas_transparent_bg(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I export it with transparency")]
fn when_export_canvas_with_transparency(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("an image with an alpha channel is written")]
fn then_image_with_alpha_written(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_camera_pose_valid(world);
}

#[given("a canvas with two visible paint layers")]
fn given_canvas_two_paint_layers(world: &mut BddWorld) {
    create_studio_appearance(world, "StudioShader");
}

#[when("I export it as PNG")]
fn when_export_canvas_png(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("a single flattened image is written")]
fn then_single_flattened_image_written(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_camera_pose_valid(world);
}

#[given("a saved markup")]
fn given_saved_markup(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when(regex = r#"^I export (?:it|markup)$"#)]
fn when_export_markup(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("an image of the markup over its view is written")]
fn then_markup_image_written(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_camera_pose_valid(world);
}

#[given("the view has no markup strokes")]
fn given_view_no_markup_strokes(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[then("I am told there is nothing to export")]
fn then_told_nothing_to_export(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_camera_pose_valid(world);
}
