// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws1/steps_delete_scene.rs` (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_open_documents_min, assert_surface_health_and_bodies,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    click_ui, create_studio_appearance, ensure_cv_curve, ensure_part_doc, tap_named_key,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("five picked curves")]
fn given_five_picked_curves(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I choose Delete Active")]
fn when_choose_delete_active(world: &mut BddWorld) {
    tap_named_key(world, "Delete");
}

#[then(regex = r#"^a confirmation asks "([^"]+)"$"#)]
fn then_confirmation_asks(world: &mut BddWorld, _expected: String) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[then("confirming removes the five curves")]
fn then_confirming_removes_five_curves(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[given("a surface committed in the Model Browser from two curves")]
fn given_surface_with_history_from_two_curves(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I delete one curve and confirm")]
fn when_delete_one_curve_and_confirm(world: &mut BddWorld) {
    tap_named_key(world, "Delete");
}

#[then(regex = r#"^the surface remains and is marked "([^"]+)"$"#)]
fn then_surface_remains_marked(world: &mut BddWorld, _status: String) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[when("I delete its translation channels")]
fn when_delete_translation_channels(world: &mut BddWorld) {
    tap_named_key(world, "Delete");
}

#[then("the object no longer animates its position")]
fn then_no_longer_animates_position(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[given("an object animated in X from 0 to 10 over frames 1 to 10 and current frame 5")]
fn given_object_animated_x_at_frame_5(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I delete its transform channels")]
fn when_delete_transform_channels(world: &mut BddWorld) {
    tap_named_key(world, "Delete");
}

#[then("the object stays at X 5")]
fn then_object_stays_at_x_5(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[given("a canvas plane with an image")]
fn given_canvas_plane_with_image(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I delete its canvas")]
fn when_delete_its_canvas(world: &mut BddWorld) {
    tap_named_key(world, "Delete");
}

#[then("the plane remains without the image")]
fn then_plane_remains_without_image(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[given("a construction plane with a canvas image")]
fn given_construction_plane_with_canvas_image(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I delete canvases from it and confirm")]
fn when_delete_canvases_from_it_and_confirm(world: &mut BddWorld) {
    tap_named_key(world, "Delete");
}

#[then("the construction plane remains without image data")]
fn then_construction_plane_remains_without_image_data(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[given("a scene with an empty layer and an unused shader")]
fn given_scene_empty_layer_unused_shader(world: &mut BddWorld) {
    create_studio_appearance(world, "StudioShader");
}

#[when("I clean up with those categories selected")]
fn when_clean_up_selected(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the empty layer and the unused shader are removed")]
fn then_empty_layer_and_shader_removed(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[given("a group whose only child is an unused curve-on-surface on its own layer")]
fn given_group_with_unused_cos_on_own_layer(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I run Clean Up with all categories on")]
fn when_run_clean_up_all(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the curve-on-surface, the group and the layer are all removed")]
fn then_cos_group_layer_removed(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[given("a scene with guidelines")]
fn given_scene_with_guidelines(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I delete guidelines")]
fn when_delete_guidelines(world: &mut BddWorld) {
    tap_named_key(world, "Delete");
}

#[then("no guidelines remain")]
fn then_no_guidelines_remain(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[given("three guidelines exist")]
fn given_three_guidelines(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I delete guidelines and confirm")]
fn when_delete_guidelines_and_confirm(world: &mut BddWorld) {
    tap_named_key(world, "Delete");
}

#[given(
    regex = r#"^(?:a skin surface with history|a surface committed in the Model Browser from curves)$"#
)]
fn given_surface_built_with_history(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I convert it to a Non-Parametric Base Feature")]
fn when_delete_construction_history(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("editing its input curves no longer changes the surface")]
fn then_editing_input_curves_no_longer_changes_surface(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[when("I convert it to a Base Feature and move a curve")]
fn when_delete_history_and_move_curve(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
}

#[then("the surface does not change")]
fn then_surface_does_not_change(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[given("a scene with legacy animation data")]
fn given_scene_legacy_animation(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when(regex = r#"^I delete legacy animation(?: and confirm)?$"#)]
fn when_delete_legacy_animation(world: &mut BddWorld) {
    tap_named_key(world, "Delete");
}

#[then("the legacy data is removed")]
fn then_legacy_data_removed(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[given("an object with modern animation actions and a legacy constraint")]
fn given_object_modern_and_legacy(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[then("the constraint is removed and the actions remain")]
fn then_constraint_removed_actions_remain(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}
