// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws1/steps_delete_data.rs` (#4304).

use crate::steps::advanced_surfacing::{
    assertions::{
        assert_appearances_state, assert_bodies_finite, assert_feature_healthy, assert_no_bodies,
        live_bodies,
    },
    audit::{
        collections::{add_centred_patch, add_flat_patch},
        drawn_panels::click_panel,
        notes::{recall, remember},
    },
    edit_panel::set_open_choice,
    eval::blackbox::{add_studio_light, create_studio_appearance, ensure_part_doc},
    eval_ext2::locators::measure,
    locator_text::count_browser_rows,
    shared::{click_ui_widget, start_named_tool},
    surfaces_ext::surface_results::{
        assert_follows_boundary, create_surface_from_boundaries, lift_first_side,
    },
    tool_windows::{assert_channels, enter, fill_tool, open_tool},
};
use crate::steps::{expect, shell::live_controls::eventually};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    types::DIRECTIONAL_LIGHT,
    wire::{BodyCollectionInfo, CollectionsCreateArgs, ListViewsArgs},
};

const METADATA: &str = "Construction Metadata";
const TAGGED: &str = "TaggedSrf";
const KEPT_SHADER: &str = "KeptShader";
const PROJECTION: &str = "Projection";
const DELETE_PROJECTIONS: &str = "Delete Projective Textures";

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
    add_centred_patch(world, "LocatorSceneSrf");
    measure(
        world,
        "Measure Distance",
        &[[-2.0, 0.0, 0.0], [2.0, 0.0, 0.0]],
    );
    click_ui_widget(world, "OK");
    measure(world, "Annotate", &[[1.0, 1.0, 0.0]]);
    click_ui_widget(world, "OK");
    assert_locators(world, [1, 1]);
}

/// Number of the rows of distances and of annotations in the browser.
fn assert_locators(world: &BddWorld, expected: [usize; 2]) {
    eventually("the rows of the locators", || {
        let found = ["Distance1", "Annotation1"].map(|name| count_browser_rows(world, name));
        let message = || format!("expected {expected:?} distances and annotations, got {found:?}");
        (found == expected).then_some(()).ok_or_else(message)
    });
}

#[when("I delete locators")]
fn when_delete_all_locators(world: &mut BddWorld) {
    // The window is not wide enough for the panel, thus the ribbon shows it as one button.
    for (label, role) in [
        ("Manage", "tab"),
        ("Clean Up", "button"),
        ("Delete Locators", "button"),
    ] {
        expect::text_shown(world, &[label]);
        let pressed = world.click_widget_with_role(label, role);
        pressed.unwrap_or_else(|e| panic!("press {label:?} in the ribbon: {e}"));
    }
    expect::panel_open(world, &["Delete Locators"], true);
    click_ui_widget(world, "OK");
}

#[then("the locators are removed and geometry is unchanged")]
fn then_locators_removed_geometry_unchanged(world: &mut BddWorld) {
    assert_locators(world, [0, 0]);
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
    assert_locators(world, [0, 1]);
}

/// Set a comment and a source on a new surface, because a surface has no metadata of its own.
#[given("a surface created with metadata")]
#[given("a surface with metadata and live history")]
fn given_surface_with_metadata(world: &mut BddWorld) {
    create_surface_from_boundaries(world, TAGGED);
    click_panel(world, TAGGED);
    fill_tool(world, METADATA, &[("Created By", "Tester")]);
    expect_metadata(world, "Tester");
}

/// The window with the metadata of the picked surface shows the author `author`.
fn expect_metadata(world: &mut BddWorld, author: &str) {
    open_tool(world, METADATA);
    expect::field_value(world, "Created By", author);
    click_ui_widget(world, "Close");
}

#[when("I delete its metadata")]
fn when_delete_metadata(world: &mut BddWorld) {
    start_named_tool(world, "Delete Construction Metadata");
    click_panel(world, TAGGED);
}

#[then("the surface no longer carries construction metadata")]
fn then_surface_no_metadata(world: &mut BddWorld) {
    expect_metadata(world, "");
    assert_feature_healthy(world, TAGGED);
}

#[then("editing an input still updates the surface")]
fn then_editing_input_still_updates_surface(world: &mut BddWorld) {
    expect_metadata(world, "");
    lift_first_side(world);
    assert_follows_boundary(world, TAGGED);
}

/// The surface has the shader, thus the shader is in use.
#[given("a scene with geometry, a light and a shader")]
#[given("a scene with surfaces, a camera and a light")]
fn given_scene_geometry_light_shader(world: &mut BddWorld) {
    add_centred_patch(world, "ModelSrf");
    create_studio_appearance(world, KEPT_SHADER);
    add_studio_light(world, DIRECTIONAL_LIGHT);
    let counts = [lights(world), named_views(world)].map(|count| count as f64);
    remember(world, "scene", &counts);
}

fn lights(world: &BddWorld) -> usize {
    let client = world.client().expect("wire client");
    let listed = client.lighting().lights().expect("lighting.lights");
    listed.lights.unwrap_or_default().len()
}

fn named_views(world: &BddWorld) -> usize {
    let client = world.client().expect("wire client");
    let listed = client.views().list(&ListViewsArgs::default());
    listed.expect("views.list").views.unwrap_or_default().len()
}

#[when(regex = r#"^I delete the model(?: and confirm)?$"#)]
fn when_delete_model(world: &mut BddWorld) {
    start_named_tool(world, "Delete Model");
    expect::dialog_open(world, true);
    click_ui_widget(world, "OK");
}

/// No body is left, and the scene has its lights and its cameras.
fn assert_only_scene_left(world: &BddWorld) {
    assert_no_bodies(world);
    let counts = [lights(world), named_views(world)].map(|count| count as f64);
    assert_eq!(recall(world, "scene"), counts, "lights and cameras");
}

#[then("the geometry is removed and the light and shader remain")]
fn then_geometry_removed_light_shader_remain(world: &mut BddWorld) {
    assert_only_scene_left(world);
    assert_appearances_state(world, 1, Some(KEPT_SHADER));
}

#[then("only the camera and the light remain")]
fn then_only_camera_and_light_remain(world: &mut BddWorld) {
    assert_only_scene_left(world);
}

#[given("a hierarchy with two empty nodes")]
fn given_hierarchy_two_empty_nodes(world: &mut BddWorld) {
    add_centred_patch(world, "KeptNodeSrf");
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

/// Put a texture on the surface `name` with a projection. The browser shows the projection.
fn project_texture(world: &mut BddWorld, name: &str) {
    add_centred_patch(world, name);
    create_studio_appearance(world, KEPT_SHADER);
    start_named_tool(world, "Projective Texture");
    click_ui_widget(world, name);
    click_ui_widget(world, KEPT_SHADER);
    expect::browser_rows(world, &[PROJECTION], true);
}

#[given("a surface with a projected texture")]
fn given_surface_projected_texture(world: &mut BddWorld) {
    project_texture(world, "TexturedSrf");
}

#[when("I delete projective textures")]
fn when_delete_projective_textures(world: &mut BddWorld) {
    start_named_tool(world, DELETE_PROJECTIONS);
    click_ui_widget(world, "OK");
}

#[then("the projection object is removed")]
fn then_projection_removed(world: &mut BddWorld) {
    expect::browser_rows(world, &[PROJECTION], false);
    assert_feature_healthy(world, "TexturedSrf");
}

#[given("a projection whose parent shader is also used by another surface")]
fn given_projection_shared_shader(world: &mut BddWorld) {
    project_texture(world, "TexturedSrf");
    add_flat_patch(world, "OtherSrf", [20.0, 30.0], [0.0, 10.0]);
    click_ui_widget(world, "OtherSrf");
    click_ui_widget(world, KEPT_SHADER);
}

#[when("I delete it with Delete Parent Shader on and Delete Shaders with Connections off")]
fn when_delete_projection_keep_connected_shader(world: &mut BddWorld) {
    open_tool(world, DELETE_PROJECTIONS);
    let wanted = [
        ("Delete Parent Shader", true),
        ("Delete Shaders with Connections", false),
    ];
    for (option, is_on) in wanted {
        set_checked(world, option, is_on);
    }
    click_ui_widget(world, "OK");
}

/// Click the check box `option` if it has the other state.
fn set_checked(world: &mut BddWorld, option: &str, is_on: bool) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let found = nodes.iter().find(|node| node.name == option);
    let found = found.unwrap_or_else(|| panic!("expected the check box {option:?}"));
    if found.checked != is_on {
        click_ui_widget(world, option);
    }
    expect::widget_checked(world, &[option], is_on);
}

#[then("the projection is removed and the shader is kept")]
fn then_projection_removed_shader_kept(world: &mut BddWorld) {
    expect::browser_rows(world, &[PROJECTION], false);
    assert_appearances_state(world, 1, Some(KEPT_SHADER));
}

#[given("an object with a constant-valued animation channel")]
fn given_constant_anim_channel(world: &mut BddWorld) {
    add_centred_patch(world, "StaticActionObj");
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
    add_centred_patch(world, "OvershootPatch");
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
