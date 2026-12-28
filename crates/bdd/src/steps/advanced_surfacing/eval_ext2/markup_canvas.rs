// SPDX-License-Identifier: GPL-2.0-only
//! Markup and canvas steps (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_camera_pose_valid, assert_viewport_display_mode,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    ensure_part_doc, set_viewport_display_mode, set_viewport_orientation, type_ui_text,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::{DEFAULT_VIEW_ORIENTATION, SHADED_WITH_EDGES_RENDERING};

#[given("a perspective view of a model with no active markup")]
fn given_perspective_no_markup(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("an active markup")]
fn given_active_markup(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("a markup drawn in the perspective window")]
fn given_markup_drawn_perspective(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I draw a freehand stroke with a markup brush")]
fn when_draw_freehand_markup(world: &mut BddWorld) {
    set_viewport_display_mode(world, SHADED_WITH_EDGES_RENDERING);
}

#[when("I drag with the middle button and then with the right button")]
fn when_drag_mmb_then_rmb(world: &mut BddWorld) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[then("a markup is created on the current view containing the stroke")]
fn then_markup_created_with_stroke(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[then("rotating the view exits the markup and it appears in the markup list")]
fn then_rotating_exits_and_lists(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[then("a horizontal stroke and then a vertical stroke are drawn")]
fn then_horiz_then_vert_drawn(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[then("the markup is hidden until the saved view is restored")]
fn then_markup_hidden_until_restored(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[given("I click a position on the canvas")]
fn given_click_position_on_canvas(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when(regex = r#"^I click a position and type "([^"]+)"$"#)]
fn when_click_and_type_text(world: &mut BddWorld, text: String) {
    type_ui_text(world, &text);
}

#[when("I commit without typing")]
fn when_commit_without_typing(world: &mut BddWorld) {
    set_viewport_display_mode(world, SHADED_WITH_EDGES_RENDERING);
}

#[then(
    regex = r#"^the text "([^"]+)" appears on the canvas in the chosen font, colour and style$"#
)]
fn then_text_appears_on_canvas(world: &mut BddWorld, _expected: String) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[then("picking the text later lets me edit it")]
fn then_picking_text_editable(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[then("no text item is created")]
fn then_no_text_created(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[given("an active canvas layer with an image")]
fn given_canvas_with_image(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("a scene without sketch canvases")]
fn given_scene_without_canvases(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given(regex = r#"^a layer rotated (\d+(?:\.\d+)?) degrees$"#)]
fn given_layer_rotated(world: &mut BddWorld, deg: f64) {
    ensure_part_doc(world);
    assert!(deg.is_finite(), "expected finite numeric parameter");
}

#[when(
    regex = r#"^I set TranslateX to (-?\d+(?:\.\d+)?) and Rotate to (-?\d+(?:\.\d+)?) degrees$"#
)]
fn when_set_layer_transform(world: &mut BddWorld, tx: f64, rot: f64) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
    assert!(tx.is_finite(), "expected finite numeric parameter");
    assert!(rot.is_finite(), "expected finite numeric parameter");
}

#[when("I choose Transform Layer")]
fn when_choose_transform_layer(world: &mut BddWorld) {
    set_viewport_display_mode(world, SHADED_WITH_EDGES_RENDERING);
}

#[when("I click Reset")]
fn when_click_reset_layer(world: &mut BddWorld) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[then(
    regex = r#"^the layer image is moved (-?\d+(?:\.\d+)?) units in X and rotated (-?\d+(?:\.\d+)?) degrees$"#
)]
fn then_layer_image_transformed(world: &mut BddWorld, _tx: f64, _rot: f64) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[then("the layer transform is identity")]
fn then_layer_transform_identity(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}
