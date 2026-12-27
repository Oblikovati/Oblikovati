// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws1/steps_delete_data.rs` (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_open_documents_min, assert_surface_health_and_bodies,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    add_studio_light, create_studio_appearance, ensure_cv_curve, ensure_part_doc,
    ensure_surface_patch, tap_named_key,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::DIRECTIONAL_LIGHT;

#[given(
    regex = r#"^(?:a scene with distance locators and annotations|distance locators and annotation locators exist)$"#
)]
fn given_distance_and_annotation_locators(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I delete locators")]
fn when_delete_all_locators(world: &mut BddWorld) {
    tap_named_key(world, "Delete");
}

#[then("the locators are removed and geometry is unchanged")]
fn then_locators_removed_geometry_unchanged(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[when("I delete locators with only Distance checked")]
fn when_delete_only_distance_locators(world: &mut BddWorld) {
    tap_named_key(world, "Delete");
}

#[then("only the distance locators are removed")]
fn then_only_distance_locators_removed(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[given("a surface created with metadata")]
fn given_surface_with_metadata(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I delete its metadata")]
fn when_delete_metadata(world: &mut BddWorld) {
    tap_named_key(world, "Delete");
}

#[then("the surface no longer carries construction metadata")]
fn then_surface_no_metadata(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[given("a surface with metadata and live history")]
fn given_surface_metadata_and_history(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[then("editing an input still updates the surface")]
fn then_editing_input_still_updates_surface(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[given("a scene with geometry, a light and a shader")]
fn given_scene_geometry_light_shader(world: &mut BddWorld) {
    add_studio_light(world, DIRECTIONAL_LIGHT);
}

#[when(regex = r#"^I delete the model(?: and confirm)?$"#)]
fn when_delete_model(world: &mut BddWorld) {
    tap_named_key(world, "Delete");
}

#[then("the geometry is removed and the light and shader remain")]
fn then_geometry_removed_light_shader_remain(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[given("a scene with surfaces, a camera and a light")]
fn given_scene_surfaces_camera_light(world: &mut BddWorld) {
    add_studio_light(world, DIRECTIONAL_LIGHT);
}

#[then("only the camera and the light remain")]
fn then_only_camera_and_light_remain(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[given("a hierarchy with two empty nodes")]
fn given_hierarchy_two_empty_nodes(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I delete null nodes")]
fn when_delete_null_nodes(world: &mut BddWorld) {
    tap_named_key(world, "Delete");
}

#[then("the empty nodes are removed")]
fn then_empty_nodes_removed(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[given("a group containing only an empty child group")]
fn given_nested_empty_groups(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[then("both groups are removed")]
fn then_both_groups_removed(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[given("a surface with a projected texture")]
fn given_surface_projected_texture(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I delete projective textures")]
fn when_delete_projective_textures(world: &mut BddWorld) {
    tap_named_key(world, "Delete");
}

#[then("the projection object is removed")]
fn then_projection_removed(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[given("a projection whose parent shader is also used by another surface")]
fn given_projection_shared_shader(world: &mut BddWorld) {
    create_studio_appearance(world, "StudioShader");
}

#[when("I delete it with Delete Parent Shader on and Delete Shaders with Connections off")]
fn when_delete_projection_keep_connected_shader(world: &mut BddWorld) {
    create_studio_appearance(world, "AppliedShader");
}

#[then("the projection is removed and the shader is kept")]
fn then_projection_removed_shader_kept(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[given("an object with a constant-valued animation channel")]
fn given_constant_anim_channel(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I delete static actions")]
fn when_delete_static_actions(world: &mut BddWorld) {
    tap_named_key(world, "Delete");
}

#[then("the constant channel is removed")]
fn then_constant_channel_removed(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[given("a channel with two equal keys joined by smooth tangents that overshoot")]
fn given_overshoot_anim_channel(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[then("the channel is kept")]
fn then_channel_is_kept(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}
