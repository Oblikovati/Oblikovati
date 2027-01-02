// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws1/steps_delete_scene.rs` (#4304).

use crate::steps::advanced_surfacing::{
    assertions::{assert_feature_healthy, assert_no_bodies, live_bodies},
    audit::{
        collections::add_centred_patch,
        drawn_panels::{click_panel, click_place, look_down_at},
        notes::{recall, remember},
        saved_planes::create_named_plane,
    },
    canvas_marks::{CanvasFile, assert_canvas_at, import_canvas},
    curves_ext::drawn_on_surface::draw_on_flat_patch,
    domain_checks::create_keypoint_line,
    eval::blackbox::{create_studio_appearance, ensure_part_doc, tap_named_key},
    geometry_probe::{edge_samples, feature_body, largest},
    shared::{click_ui_widget, start_named_tool},
    surfaces_ext::surface_results::{SIDE_CURVES, create_surface_from_boundaries, lift_first_side},
    tool_picks::{accept, begin, made},
    tool_windows::{assert_channels, choose_in_tool, enter, fill_tool, open_tool},
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    wire::{AssignAppearanceArgs, BodyCollectionInfo, CollectionsCreateArgs, SelectArgs},
};

/// The switches of the panel of Clean Up.
const CLEAN_UP_CATEGORIES: [&str; 4] = [
    "Delete Empty Layers and Folders",
    "Delete Unused Shaders",
    "Delete Unused Curves on Surface",
    "Delete Locators",
];
const UNUSED_SHADER: &str = "StudioShader";
const CANVAS_PLANE: &str = "CanvasPlane";
const CANVAS: CanvasFile = CanvasFile {
    name: "plane-view",
    side: 256,
    ink: [220, 60, 20],
};
/// A place in the picture that is not on an axis of the part.
const IN_CANVAS: [f64; 3] = [2.0, 1.5, 0.0];
const HISTORY_SURFACE: &str = "HistorySrf";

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

/// The surface has four side curves, because the application makes it from its boundary.
#[given("a surface committed in the Model Browser from two curves")]
fn given_surface_with_history_from_two_curves(world: &mut BddWorld) {
    create_surface_from_boundaries(world, HISTORY_SURFACE);
}

#[when("I delete one curve and confirm")]
fn when_delete_one_curve_and_confirm(world: &mut BddWorld) {
    click_ui_widget(world, SIDE_CURVES[0]);
    tap_named_key(world, "Delete");
    expect::dialog_open(world, true);
    click_ui_widget(world, "OK");
}

#[then(regex = r#"^the surface remains and is marked "([^"]+)"$"#)]
fn then_surface_remains_marked(world: &mut BddWorld, status: String) {
    expect::browser_rows(world, &[SIDE_CURVES[0]], false);
    expect::browser_rows(world, &[HISTORY_SURFACE], true);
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
    add_centred_patch(world, "AnimObjX");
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
#[given("a construction plane with a canvas image")]
fn given_canvas_plane_with_image(world: &mut BddWorld) {
    create_named_plane(world, CANVAS_PLANE, 0.0);
    click_ui_widget(world, CANVAS_PLANE);
    import_canvas(world, &CANVAS);
    expect::browser_rows(world, &[CANVAS_PLANE, CANVAS.name], true);
    assert_canvas_at(world, &CANVAS, IN_CANVAS, true);
}

/// The command always asks, because it removes the pictures of the plane.
#[when("I delete its canvas")]
#[when("I delete canvases from it and confirm")]
fn when_delete_canvases(world: &mut BddWorld) {
    click_ui_widget(world, CANVAS_PLANE);
    start_named_tool(world, "Delete Canvases from Construction Plane");
    expect::dialog_open(world, true);
    click_ui_widget(world, "OK");
}

#[then("the plane remains without the image")]
#[then("the construction plane remains without image data")]
fn then_plane_remains_without_image(world: &mut BddWorld) {
    expect::browser_rows(world, &[CANVAS_PLANE], true);
    expect::browser_rows(world, &[CANVAS.name], false);
    assert_canvas_at(world, &CANVAS, IN_CANVAS, false);
}

#[given("a scene with an empty layer and an unused shader")]
fn given_scene_empty_layer_unused_shader(world: &mut BddWorld) {
    create_studio_appearance(world, UNUSED_SHADER);
    for shader in [UNUSED_SHADER, "default"] {
        assign_to_part(world, shader);
    }
    assert!(has_unused_shader(world), "the part keeps {UNUSED_SHADER:?}");
    create_scene_col(world, "EmptyLayer", None);
}

/// The part keeps a copy of each appearance that it had, thus the first one is then unused.
fn assign_to_part(world: &BddWorld, name: &str) {
    let client = world.client().expect("wire client");
    let known = client.appearances().list().expect("appearances.list");
    let mut known = known.appearances.unwrap_or_default().into_iter();
    let found = known.find(|it| it.display_name == name || it.id == name);
    let args = AssignAppearanceArgs {
        scope: "part".into(),
        key: String::new(),
        appearance_id: found.unwrap_or_else(|| panic!("no appearance {name:?}")).id,
    };
    let assigned = client.appearances().assign(&args);
    assigned.unwrap_or_else(|e| panic!("model.assignAppearance({name:?}): {e}"));
}

/// The library of the project also has the shader, and Clean Up does not change the library.
fn has_unused_shader(world: &BddWorld) -> bool {
    let client = world.client().expect("wire client");
    let shaders = client.appearances().list().expect("appearances.list");
    let mut shaders = shaders.appearances.unwrap_or_default().into_iter();
    shaders.any(|it| it.display_name == UNUSED_SHADER && it.source == "document")
}

/// Each category is on at the start. The command asks before it deletes, thus the user confirms.
#[when("I clean up with those categories selected")]
#[when("I run Clean Up with all categories on")]
fn when_clean_up(world: &mut BddWorld) {
    start_named_tool(world, "Clean Up");
    expect::widget_checked(world, &CLEAN_UP_CATEGORIES, true);
    let before = list_scene_collections(world).len();
    click_ui_widget(world, "OK");
    expect::dialog_open(world, true);
    expect::text_shown(world, &["1 layers?"]);
    assert_eq!(
        list_scene_collections(world).len(),
        before,
        "layers before the answer"
    );
    click_ui_widget(world, "OK");
    expect::dialog_open(world, false);
}

#[then("the empty layer and the unused shader are removed")]
fn then_empty_layer_and_shader_removed(world: &mut BddWorld) {
    assert_no_collection(world);
    assert!(!has_unused_shader(world), "expected no {UNUSED_SHADER:?}");
}

fn assert_no_collection(world: &BddWorld) {
    let layers = list_scene_collections(world);
    assert!(layers.is_empty(), "expected no layer, got {layers:?}");
}

#[given("a group whose only child is an unused curve-on-surface on its own layer")]
fn given_group_with_unused_cos_on_own_layer(world: &mut BddWorld) {
    let [start, end] = [[2.0, 2.0, 0.0], [8.0, 6.0, 0.0]];
    let curve = draw_on_flat_patch(world, &[start, end]);
    let body = feature_body(world, &curve);
    create_scene_col(world, "CurveLayer", Some(vec![body.key]));
}

#[then("the curve-on-surface, the group and the layer are all removed")]
fn then_cos_group_layer_removed(world: &mut BddWorld) {
    assert_no_collection(world);
    let left = live_bodies(world);
    assert!(
        left.len() == 1 && left[0].faces == 1,
        "expected only the surface below the curve, got {left:?}"
    );
}

/// Click a place in the view for each guideline.
#[given("a scene with guidelines")]
#[given("three guidelines exist")]
fn given_three_guidelines(world: &mut BddWorld) {
    ensure_part_doc(world);
    look_down_at(world, [0.0; 3]);
    for x in [-4.0, 0.0, 4.0] {
        start_named_tool(world, "Guideline");
        click_place(world, [x, 0.0, 0.0]);
    }
    expect::browser_rows(world, &["Guideline"], true);
}

#[when("I delete guidelines")]
fn when_delete_guidelines(world: &mut BddWorld) {
    start_named_tool(world, "Delete Guidelines");
}

#[when("I delete guidelines and confirm")]
fn when_delete_guidelines_and_confirm(world: &mut BddWorld) {
    start_named_tool(world, "Delete Guidelines");
    expect::dialog_open(world, true);
    click_ui_widget(world, "OK");
}

#[then("no guidelines remain")]
fn then_no_guidelines_remain(world: &mut BddWorld) {
    expect::browser_rows(world, &["Guideline"], false);
}

#[given(
    regex = r#"^(?:a skin surface with history|a surface committed in the Model Browser from curves)$"#
)]
fn given_surface_built_with_history(world: &mut BddWorld) {
    create_surface_from_boundaries(world, HISTORY_SURFACE);
}

#[when("I convert it to a Non-Parametric Base Feature")]
fn when_convert_to_base(world: &mut BddWorld) {
    begin(world, "Convert to Base Feature");
    click_panel(world, HISTORY_SURFACE);
    accept(world);
    let base = made(world);
    let shape = shape_of(world, &base);
    remember(world, "base-shape", &shape);
}

/// The points of the four edges of the surface.
fn shape_of(world: &BddWorld, name: &str) -> Vec<f64> {
    let sides = (0..4).flat_map(|side| edge_samples(world, name, side, 5));
    sides.flatten().collect()
}

#[when("I convert it to a Base Feature and move a curve")]
fn when_convert_to_base_and_move_curve(world: &mut BddWorld) {
    when_convert_to_base(world);
    lift_first_side(world);
}

#[then("editing its input curves no longer changes the surface")]
fn then_editing_input_curves_no_longer_changes_surface(world: &mut BddWorld) {
    lift_first_side(world);
    then_surface_does_not_change(world);
}

/// The curve has its new height, and the points of the base feature are where they were.
#[then("the surface does not change")]
fn then_surface_does_not_change(world: &mut BddWorld) {
    let curve = edge_samples(world, SIDE_CURVES[0], 0, 11);
    let height = largest(&curve.iter().map(|point| point[2]).collect::<Vec<_>>());
    assert!(height > 0.1, "expected a moved curve, got {curve:?}");
    let base = made(world);
    let [before, after] = [recall(world, "base-shape"), shape_of(world, &base)];
    let is_same = before.iter().zip(&after).all(|(a, b)| (a - b).abs() < 1e-9);
    assert!(is_same, "expected the shape {before:?}, got {after:?}");
}

#[given("a scene with legacy animation data")]
fn given_scene_legacy_animation(world: &mut BddWorld) {
    add_centred_patch(world, "LegacySceneSrf");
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
    add_centred_patch(world, "ModernAnimObj");
    click_ui_widget(world, "ModernAnimObj");
    start_named_tool(world, "Set Keyframe");
    assert_channels(world, &["ModernAnimObj", "Legacy"], &[]);
}

#[then("the constraint is removed and the actions remain")]
fn then_constraint_removed_actions_remain(world: &mut BddWorld) {
    assert_channels(world, &["ModernAnimObj"], &["Legacy"]);
}
