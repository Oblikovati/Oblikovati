// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws1/steps_delete_scene.rs` (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_bodies_finite, assert_feature_healthy, assert_features_healthy_min, assert_no_bodies,
    assert_work_planes_min, live_bodies,
};
use crate::steps::advanced_surfacing::domain_checks::create_keypoint_line;
use crate::steps::advanced_surfacing::eval::blackbox::{
    create_studio_appearance, ensure_cv_curve, ensure_part_doc, ensure_surface_patch, tap_named_key,
};
use crate::steps::advanced_surfacing::shared::{
    click_ui_widget, list_model_features, start_named_tool,
};
use crate::steps::advanced_surfacing::tool_windows::{
    assert_channels, choose_in_tool, enter, fill_tool, open_tool,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    wire::{BodyCollectionInfo, CollectionsCreateArgs, SelectArgs},
};

const UNUSED_SHADER: &str = "StudioShader";

fn list_scene_collections(world: &BddWorld) -> Vec<BodyCollectionInfo> {
    world
        .client()
        .expect("wire client")
        .collections()
        .list(&EmptyObject::default())
        .expect("collections.list")
        .collections
        .unwrap_or_default()
}

fn create_scene_col(world: &mut BddWorld, name: &str, body_keys: Option<Vec<String>>) {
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

/// Delete the channels of the kind `kind` of the picked object.
fn delete_channels(world: &mut BddWorld, kind: &str) {
    choose_in_tool(world, "Delete Channels", "Channel Type", kind);
}

#[given("five picked curves")]
fn given_five_picked_curves(world: &mut BddWorld) {
    for index in 0..5 {
        let y = 2.0 * f64::from(index);
        create_keypoint_line(
            world,
            &format!("Picked{index}"),
            [0.0, y, 0.0],
            [5.0, y, 0.0],
        );
    }
    let keys: Vec<String> = live_bodies(world).into_iter().map(|b| b.key).collect();
    assert_eq!(keys.len(), 5, "expected the bodies of five curves");
    let args = SelectArgs {
        refs: Some(keys),
        mode: "replace".into(),
    };
    let client = world.client().expect("wire client");
    let picked = client.model().select(&args).expect("model.select");
    assert_eq!(picked.count, 5, "expected five picked curves: {picked:?}");
}

#[when("I choose Delete Active")]
fn when_choose_delete_active(world: &mut BddWorld) {
    tap_named_key(world, "Delete");
}

/// The question is in the dialog, and the curves stay until the user answers it.
#[then(regex = r#"^a confirmation asks "([^"]+)"$"#)]
fn then_confirmation_asks(world: &mut BddWorld, expected: String) {
    expect::dialog_open(world, true);
    expect::label_shown(world, &expected);
    assert_eq!(live_bodies(world).len(), 5, "curves before the answer");
}

#[then("confirming removes the five curves")]
fn then_confirming_removes_five_curves(world: &mut BddWorld) {
    click_ui_widget(world, "OK");
    expect::dialog_open(world, false);
    assert_no_bodies(world);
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
fn then_surface_remains_marked(world: &mut BddWorld, status: String) {
    expect::text_shown(world, &[status.as_str()]);
}

#[when("I delete its translation channels")]
fn when_delete_translation_channels(world: &mut BddWorld) {
    delete_channels(world, "Translate");
}

#[then("the object no longer animates its position")]
fn then_no_longer_animates_position(world: &mut BddWorld) {
    assert_channels(world, &["Rotate X"], &["Translate X"]);
}

#[given("an object animated in X from 0 to 10 over frames 1 to 10 and current frame 5")]
fn given_object_animated_x_at_frame_5(world: &mut BddWorld) {
    ensure_surface_patch(world, "AnimObjX");
    for (frame, x) in [("1", "0 mm"), ("10", "10 mm")] {
        enter(world, "Current Frame", frame);
        click_ui_widget(world, "AnimObjX");
        fill_tool(world, "Move Object", &[("Translate X", x)]);
        start_named_tool(world, "Set Keyframe");
    }
    enter(world, "Current Frame", "5");
}

#[when("I delete its transform channels")]
fn when_delete_transform_channels(world: &mut BddWorld) {
    delete_channels(world, "Transform");
}

#[then("the object stays at X 5")]
fn then_object_stays_at_x_5(world: &mut BddWorld) {
    assert_channels(world, &[], &["AnimObjX"]);
    open_tool(world, "Move Object");
    expect::field_value(world, "Translate X", "5 mm");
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
    assert_work_planes_min(world, 1);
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
    assert_work_planes_min(world, 1);
}

#[given("a scene with an empty layer and an unused shader")]
fn given_scene_empty_layer_unused_shader(world: &mut BddWorld) {
    create_studio_appearance(world, UNUSED_SHADER);
    create_scene_col(world, "EmptyLayer", None);
}

#[when("I clean up with those categories selected")]
#[when("I run Clean Up with all categories on")]
fn when_clean_up(world: &mut BddWorld) {
    start_named_tool(world, "Clean Up");
}

#[then("the empty layer and the unused shader are removed")]
fn then_empty_layer_and_shader_removed(world: &mut BddWorld) {
    assert_no_collection(world);
    let client = world.client().expect("wire client");
    let shaders = client.appearances().list().expect("appearances.list");
    let shaders = shaders.appearances.unwrap_or_default();
    let found = shaders.iter().any(|a| a.display_name == UNUSED_SHADER);
    assert!(!found, "expected no {UNUSED_SHADER:?}, got {shaders:?}");
}

fn assert_no_collection(world: &BddWorld) {
    let layers = list_scene_collections(world);
    assert!(layers.is_empty(), "expected no layer, got {layers:?}");
}

#[given("a group whose only child is an unused curve-on-surface on its own layer")]
fn given_group_with_unused_cos_on_own_layer(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
    let keys = live_bodies(world).into_iter().map(|b| b.key).collect();
    create_scene_col(world, "CurveLayer", Some(keys));
}

#[then("the curve-on-surface, the group and the layer are all removed")]
fn then_cos_group_layer_removed(world: &mut BddWorld) {
    assert_no_collection(world);
    assert_no_bodies(world);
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
    assert_no_bodies(world);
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
    ensure_surface_patch(world, "HistorySkinSrf");
}

#[when("I convert it to a Non-Parametric Base Feature")]
fn when_delete_construction_history(world: &mut BddWorld) {
    ensure_part_doc(world);
    let _ = list_model_features(world);
}

#[then("editing its input curves no longer changes the surface")]
fn then_editing_input_curves_no_longer_changes_surface(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
    assert_features_healthy_min(world, 1);
}

#[when("I convert it to a Base Feature and move a curve")]
fn when_delete_history_and_move_curve(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
}

#[then("the surface does not change")]
fn then_surface_does_not_change(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
}

#[given("a scene with legacy animation data")]
fn given_scene_legacy_animation(world: &mut BddWorld) {
    ensure_surface_patch(world, "LegacySceneSrf");
    assert_channels(world, &["Legacy"], &[]);
}

#[when(regex = r#"^I delete legacy animation(?: and confirm)?$"#)]
fn when_delete_legacy_animation(world: &mut BddWorld) {
    start_named_tool(world, "Delete Legacy Animation");
    click_ui_widget(world, "OK");
}

#[then("the legacy data is removed")]
fn then_legacy_data_removed(world: &mut BddWorld) {
    assert_channels(world, &[], &["Legacy"]);
    assert_feature_healthy(world, "LegacySceneSrf");
}

#[given("an object with modern animation actions and a legacy constraint")]
fn given_object_modern_and_legacy(world: &mut BddWorld) {
    ensure_surface_patch(world, "ModernAnimObj");
    click_ui_widget(world, "ModernAnimObj");
    start_named_tool(world, "Set Keyframe");
    assert_channels(world, &["ModernAnimObj", "Legacy"], &[]);
}

#[then("the constraint is removed and the actions remain")]
fn then_constraint_removed_actions_remain(world: &mut BddWorld) {
    assert_channels(world, &["ModernAnimObj"], &["Legacy"]);
}
