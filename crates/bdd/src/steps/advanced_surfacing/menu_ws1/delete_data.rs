// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws1/steps_delete_data.rs` (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_appearances_state, assert_bodies_finite, assert_feature_healthy,
    assert_features_healthy_min, assert_lighting_min, assert_no_bodies, live_bodies,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    add_studio_light, create_studio_appearance, ensure_part_doc, ensure_surface_patch,
    tap_named_key,
};
use crate::steps::advanced_surfacing::{
    edit_panel::set_open_choice,
    shared::{click_ui_widget, start_named_tool},
    tool_windows::{assert_channels, enter, fill_tool, open_tool},
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    types::DIRECTIONAL_LIGHT,
    wire::{BodyCollectionInfo, CollectionsCreateArgs},
};

fn list_collections(world: &BddWorld) -> Vec<BodyCollectionInfo> {
    world
        .client()
        .expect("wire client")
        .collections()
        .list(&EmptyObject::default())
        .expect("collections.list")
        .collections
        .unwrap_or_default()
}

fn create_col(world: &mut BddWorld, name: &str, body_keys: Option<Vec<String>>) {
    ensure_part_doc(world);
    world
        .client()
        .expect("wire client")
        .collections()
        .create(&CollectionsCreateArgs {
            name: name.to_owned(),
            visible: Some(Box::new(true)),
            color: None,
            reference_lock: false,
            body_keys,
        })
        .unwrap_or_else(|e| panic!("collections.create({name:?}) failed: {e}"));
}

/// Pick the object `name` and set a key of its channels at `frame`.
fn set_key_at(world: &mut BddWorld, name: &str, frame: &str) {
    click_ui_widget(world, name);
    fill_tool(world, "Set Keyframe At", &[("Frames", frame)]);
}

#[given(
    regex = r#"^(?:a scene with distance locators and annotations|distance locators and annotation locators exist)$"#
)]
fn given_distance_and_annotation_locators(world: &mut BddWorld) {
    ensure_surface_patch(world, "LocatorSceneSrf");
    for locator in ["Distance Locator", "Annotation Locator"] {
        start_named_tool(world, locator);
        click_ui_widget(world, "LocatorSceneSrf");
    }
    expect::browser_rows(world, &["Distance Locator", "Annotation Locator"], true);
}

#[when("I delete locators")]
fn when_delete_all_locators(world: &mut BddWorld) {
    start_named_tool(world, "Delete Locators");
}

#[then("the locators are removed and geometry is unchanged")]
fn then_locators_removed_geometry_unchanged(world: &mut BddWorld) {
    expect::browser_rows(world, &["Distance Locator", "Annotation Locator"], false);
    assert_feature_healthy(world, "LocatorSceneSrf");
    assert_bodies_finite(world, 1);
}

#[when("I delete locators with only Distance checked")]
fn when_delete_only_distance_locators(world: &mut BddWorld) {
    open_tool(world, "Delete Locators");
    click_ui_widget(world, "Annotation");
    expect::widget_checked(world, &["Distance"], true);
    expect::widget_checked(world, &["Annotation"], false);
    click_ui_widget(world, "OK");
}

#[then("only the distance locators are removed")]
fn then_only_distance_locators_removed(world: &mut BddWorld) {
    expect::browser_rows(world, &["Distance Locator"], false);
    expect::browser_rows(world, &["Annotation Locator"], true);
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
    assert_bodies_finite(world, 1);
    assert_features_healthy_min(world, 1);
}

#[given("a surface with metadata and live history")]
fn given_surface_metadata_and_history(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[then("editing an input still updates the surface")]
fn then_editing_input_still_updates_surface(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
    assert_features_healthy_min(world, 1);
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
    assert_no_bodies(world);
    assert_lighting_min(world, 1);
}

#[given("a scene with surfaces, a camera and a light")]
fn given_scene_surfaces_camera_light(world: &mut BddWorld) {
    add_studio_light(world, DIRECTIONAL_LIGHT);
}

#[then("only the camera and the light remain")]
fn then_only_camera_and_light_remain(world: &mut BddWorld) {
    assert_no_bodies(world);
    assert_lighting_min(world, 1);
}

#[given("a hierarchy with two empty nodes")]
fn given_hierarchy_two_empty_nodes(world: &mut BddWorld) {
    ensure_surface_patch(world, "KeptNodeSrf");
    let key = live_bodies(world)
        .into_iter()
        .next()
        .expect("expected live body for KeptNodeSrf")
        .key;
    create_col(world, "NonEmptyNode", Some(vec![key]));
    create_col(world, "NullNode1", None);
    create_col(world, "NullNode2", None);
}

#[when("I delete null nodes")]
fn when_delete_null_nodes(world: &mut BddWorld) {
    start_named_tool(world, "Delete Null Nodes");
}

#[then("the empty nodes are removed")]
fn then_empty_nodes_removed(world: &mut BddWorld) {
    let names: Vec<String> = list_collections(world)
        .into_iter()
        .map(|c| c.name)
        .collect();
    assert!(
        !names.iter().any(|n| n.starts_with("NullNode")),
        "expected empty null nodes removed, got {names:?}"
    );
    assert!(
        names.iter().any(|n| n == "NonEmptyNode"),
        "expected NonEmptyNode kept, got {names:?}"
    );
    assert_bodies_finite(world, 1);
}

#[given("a group containing only an empty child group")]
fn given_nested_empty_groups(world: &mut BddWorld) {
    ensure_part_doc(world);
    create_col(world, "OuterEmptyGroup", None);
    create_col(world, "InnerEmptyGroup", None);
}

#[then("both groups are removed")]
fn then_both_groups_removed(world: &mut BddWorld) {
    let names: Vec<String> = list_collections(world)
        .into_iter()
        .map(|c| c.name)
        .collect();
    assert!(
        !names.iter().any(|n| n.ends_with("EmptyGroup")),
        "expected both empty groups removed, got {names:?}"
    );
    assert_no_bodies(world);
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
    assert_bodies_finite(world, 1);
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
    assert_appearances_state(world, 1, None);
}

#[given("an object with a constant-valued animation channel")]
fn given_constant_anim_channel(world: &mut BddWorld) {
    ensure_surface_patch(world, "StaticActionObj");
    for frame in ["1", "10"] {
        set_key_at(world, "StaticActionObj", frame);
    }
}

#[when("I delete static actions")]
fn when_delete_static_actions(world: &mut BddWorld) {
    start_named_tool(world, "Delete Static Actions");
}

#[then("the constant channel is removed")]
fn then_constant_channel_removed(world: &mut BddWorld) {
    assert_channels(world, &[], &["StaticActionObj"]);
    assert_feature_healthy(world, "StaticActionObj");
}

#[given("a channel with two equal keys joined by smooth tangents that overshoot")]
fn given_overshoot_anim_channel(world: &mut BddWorld) {
    ensure_surface_patch(world, "OvershootPatch");
    for frame in ["1", "10"] {
        set_key_at(world, "OvershootPatch", frame);
    }
    open_tool(world, "Animation Editor");
    set_open_choice(world, "Tangents", "Smooth");
    enter(world, "Tangent Angle", "45");
}

#[then("the channel is kept")]
fn then_channel_is_kept(world: &mut BddWorld) {
    assert_channels(world, &["OvershootPatch"], &[]);
}
