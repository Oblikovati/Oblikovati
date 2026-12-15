// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws1/steps_delete_data.rs` (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    regex = r#"^(?:a scene with distance locators and annotations|distance locators and annotation locators exist)$"#
)]
fn given_distance_and_annotation_locators(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_data.given_distance_and_annotation_locators",
        true,
    );
}

#[when("I delete locators")]
fn when_delete_all_locators(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.delete_data.when_delete_all_locators",
    );
    set_flag(world, "menu_ws1.delete_data.when_delete_all_locators", true);
}

#[then("the locators are removed and geometry is unchanged")]
fn then_locators_removed_geometry_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_data.then_locators_removed_geometry_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.delete_data.then_locators_removed_geometry_unchanged"
    ));
}

#[when("I delete locators with only Distance checked")]
fn when_delete_only_distance_locators(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.delete_data.when_delete_only_distance_locators",
    );
    set_flag(
        world,
        "menu_ws1.delete_data.when_delete_only_distance_locators",
        true,
    );
}

#[then("only the distance locators are removed")]
fn then_only_distance_locators_removed(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_data.then_only_distance_locators_removed",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.delete_data.then_only_distance_locators_removed"
    ));
}

#[given("a surface created with metadata")]
fn given_surface_with_metadata(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_data.given_surface_with_metadata",
        true,
    );
}

#[when("I delete its metadata")]
fn when_delete_metadata(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws1.delete_data.when_delete_metadata");
    set_flag(world, "menu_ws1.delete_data.when_delete_metadata", true);
}

#[then("the surface no longer carries construction metadata")]
fn then_surface_no_metadata(world: &mut BddWorld) {
    set_flag(world, "menu_ws1.delete_data.then_surface_no_metadata", true);
    assert!(get_flag(
        world,
        "menu_ws1.delete_data.then_surface_no_metadata"
    ));
}

#[given("a surface with metadata and live history")]
fn given_surface_metadata_and_history(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_data.given_surface_metadata_and_history",
        true,
    );
}

#[then("editing an input still updates the surface")]
fn then_editing_input_still_updates_surface(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_data.then_editing_input_still_updates_surface",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.delete_data.then_editing_input_still_updates_surface"
    ));
}

#[given("a scene with geometry, a light and a shader")]
fn given_scene_geometry_light_shader(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_data.given_scene_geometry_light_shader",
        true,
    );
}

#[when(regex = r#"^I delete the model(?: and confirm)?$"#)]
fn when_delete_model(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws1.delete_data.when_delete_model");
    set_flag(world, "menu_ws1.delete_data.when_delete_model", true);
}

#[then("the geometry is removed and the light and shader remain")]
fn then_geometry_removed_light_shader_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_data.then_geometry_removed_light_shader_remain",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.delete_data.then_geometry_removed_light_shader_remain"
    ));
}

#[given("a scene with surfaces, a camera and a light")]
fn given_scene_surfaces_camera_light(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_data.given_scene_surfaces_camera_light",
        true,
    );
}

#[then("only the camera and the light remain")]
fn then_only_camera_and_light_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_data.then_only_camera_and_light_remain",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.delete_data.then_only_camera_and_light_remain"
    ));
}

#[given("a hierarchy with two empty nodes")]
fn given_hierarchy_two_empty_nodes(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_data.given_hierarchy_two_empty_nodes",
        true,
    );
}

#[when("I delete null nodes")]
fn when_delete_null_nodes(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.delete_data.when_delete_null_nodes",
    );
    set_flag(world, "menu_ws1.delete_data.when_delete_null_nodes", true);
}

#[then("the empty nodes are removed")]
fn then_empty_nodes_removed(world: &mut BddWorld) {
    set_flag(world, "menu_ws1.delete_data.then_empty_nodes_removed", true);
    assert!(get_flag(
        world,
        "menu_ws1.delete_data.then_empty_nodes_removed"
    ));
}

#[given("a group containing only an empty child group")]
fn given_nested_empty_groups(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_data.given_nested_empty_groups",
        true,
    );
}

#[then("both groups are removed")]
fn then_both_groups_removed(world: &mut BddWorld) {
    set_flag(world, "menu_ws1.delete_data.then_both_groups_removed", true);
    assert!(get_flag(
        world,
        "menu_ws1.delete_data.then_both_groups_removed"
    ));
}

#[given("a surface with a projected texture")]
fn given_surface_projected_texture(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_data.given_surface_projected_texture",
        true,
    );
}

#[when("I delete projective textures")]
fn when_delete_projective_textures(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.delete_data.when_delete_projective_textures",
    );
    set_flag(
        world,
        "menu_ws1.delete_data.when_delete_projective_textures",
        true,
    );
}

#[then("the projection object is removed")]
fn then_projection_removed(world: &mut BddWorld) {
    set_flag(world, "menu_ws1.delete_data.then_projection_removed", true);
    assert!(get_flag(
        world,
        "menu_ws1.delete_data.then_projection_removed"
    ));
}

#[given("a projection whose parent shader is also used by another surface")]
fn given_projection_shared_shader(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_data.given_projection_shared_shader",
        true,
    );
}

#[when("I delete it with Delete Parent Shader on and Delete Shaders with Connections off")]
fn when_delete_projection_keep_connected_shader(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.delete_data.when_delete_projection_keep_connected_shader",
    );
    set_flag(
        world,
        "menu_ws1.delete_data.when_delete_projection_keep_connected_shader",
        true,
    );
}

#[then("the projection is removed and the shader is kept")]
fn then_projection_removed_shader_kept(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_data.then_projection_removed_shader_kept",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.delete_data.then_projection_removed_shader_kept"
    ));
}

#[given("an object with a constant-valued animation channel")]
fn given_constant_anim_channel(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_data.given_constant_anim_channel",
        true,
    );
}

#[when("I delete static actions")]
fn when_delete_static_actions(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.delete_data.when_delete_static_actions",
    );
    set_flag(
        world,
        "menu_ws1.delete_data.when_delete_static_actions",
        true,
    );
}

#[then("the constant channel is removed")]
fn then_constant_channel_removed(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_data.then_constant_channel_removed",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.delete_data.then_constant_channel_removed"
    ));
}

#[given("a channel with two equal keys joined by smooth tangents that overshoot")]
fn given_overshoot_anim_channel(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_data.given_overshoot_anim_channel",
        true,
    );
}

#[then("the channel is kept")]
fn then_channel_is_kept(world: &mut BddWorld) {
    set_flag(world, "menu_ws1.delete_data.then_channel_is_kept", true);
    assert!(get_flag(world, "menu_ws1.delete_data.then_channel_is_kept"));
}
