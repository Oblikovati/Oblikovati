// SPDX-License-Identifier: GPL-2.0-only
//! Picks of objects, layers, names, and shaders with the pointer (#4304, review of #4453).

use super::view_pick::{
    assert_picked, assert_picked_in_turn, assert_reported, box_around, click_shown, drag_places,
    owner, pick_all, pick_place_with, pick_with, picked_refs, start_pick,
};
use crate::steps::{
    advanced_surfacing::{
        assertions::live_bodies,
        audit::{
            collections::{
                add_flat_patch, add_level_patch, body_keys, create_collection,
                create_set_of_panels, set_collection_visible,
            },
            drawn_panels::{click_panel, look_down_at},
        },
        eval::blackbox::{
            add_studio_light, create_studio_appearance, ensure_cv_curve, set_viewport_display_mode,
        },
        shared::{add_named_feature, click_ui_widget, start_named_tool},
        tool_windows::enter,
    },
    expect,
    shell::live_controls::eventually,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{DIRECTIONAL_LIGHT, WIREFRAME_RENDERING},
    wire::AssignAppearanceArgs,
};
use serde_json::json;
use std::collections::BTreeSet;

const CUBE_SIDES: [&str; 6] = ["Bottom", "Top", "Front", "Back", "Left", "Right"];
/// The front surface is above the back surface, as the camera sees them.
pub(super) const OVERLAPPED: [&str; 2] = ["FrontSurface", "BackSurface"];
const SIDE_BY_SIDE: [&str; 2] = ["LeftSurface", "RightSurface"];
const LAYER_A: [&str; 2] = ["LayerA1", "LayerA2"];
pub(super) const THREE: [&str; 3] = ["Panel1", "Panel2", "Panel3"];
const SHADED: [&str; 2] = ["Shaded1", "Shaded2"];
const HIDDEN: &str = "HiddenSurface";
const VISIBLE: &str = "VisibleSurface";
const CURVE: &str = "SceneCurve";
const INHERITS: &str = "InheritingSurface";
const DIRECT: &str = "PaintedSurface";

#[given("a cube of six surfaces")]
fn given_cube_six_surfaces(world: &mut BddWorld) {
    const CORNER: [f64; 3] = [0.0; 3];
    const FAR: [f64; 3] = [6.0; 3];
    // Each side starts in one of two corners, and goes along two axes of the cube.
    let sides = [
        (CORNER, [0, 1]),
        (FAR, [0, 1]),
        (CORNER, [0, 2]),
        (FAR, [0, 2]),
        (CORNER, [1, 2]),
        (FAR, [1, 2]),
    ];
    for (name, (corner, axes)) in CUBE_SIDES.into_iter().zip(sides) {
        let curves = side_curves(corner, axes);
        add_named_feature(world, "networkSurface", json!({ "uCurves": curves }), name);
    }
}

/// Three rows of three points on one side of the cube.
fn side_curves(corner: [f64; 3], [along, up]: [usize; 2]) -> [[[f64; 3]; 3]; 3] {
    let at = |column: usize, row: usize| {
        let mut place = corner;
        place[along] = 3.0 * column as f64;
        place[up] = 3.0 * row as f64;
        place
    };
    std::array::from_fn(|row| std::array::from_fn(|column| at(column, row)))
}

/// Add a surface that hides an equal surface below it.
///
/// # Example
/// `add_overlapped(world);`
pub(super) fn add_overlapped(world: &mut BddWorld) {
    let ranges = [[0.0, 10.0], [0.0, 10.0]];
    add_level_patch(world, OVERLAPPED[0], ranges, 4.0);
    add_level_patch(world, OVERLAPPED[1], ranges, 0.0);
}

#[given("two faces overlap under the pointer in wireframe")]
fn given_two_overlapping_faces(world: &mut BddWorld) {
    add_overlapped(world);
    set_viewport_display_mode(world, WIREFRAME_RENDERING);
    look_down_at(world, [5.0, 5.0, 4.0]);
}

#[given("two surfaces where one is only partly inside the drag box")]
fn given_two_surfaces_partly_inside(world: &mut BddWorld) {
    add_flat_patch(world, SIDE_BY_SIDE[0], [0.0, 6.0], [0.0, 6.0]);
    add_flat_patch(world, SIDE_BY_SIDE[1], [8.0, 14.0], [0.0, 6.0]);
    look_down_at(world, [7.0, 3.0, 0.0]);
}

#[given("a scene with curves, surfaces and a light")]
fn given_scene_curves_surfaces_light(world: &mut BddWorld) {
    ensure_cv_curve(world, CURVE);
    add_flat_patch(world, VISIBLE, [0.0, 10.0], [5.0, 15.0]);
    add_studio_light(world, DIRECTIONAL_LIGHT);
}

#[given("a surface on a hidden layer")]
fn given_surface_hidden_layer(world: &mut BddWorld) {
    add_flat_patch(world, HIDDEN, [0.0, 10.0], [0.0, 10.0]);
    add_flat_patch(world, VISIBLE, [15.0, 25.0], [0.0, 10.0]);
    let keys = body_keys(world, &[HIDDEN]);
    create_collection(world, "HiddenLayer", None, Some(keys));
    set_collection_visible(world, "HiddenLayer", false);
}

#[given("three surfaces are picked")]
fn given_three_surfaces_picked(world: &mut BddWorld) {
    create_set_of_panels(world, "ThreePanels", &THREE);
    pick_all(world, &THREE);
    assert_reported(world, &THREE);
}

/// The tool picks one CV, and the second surface is picked as an object.
#[given("picked CVs and a picked surface")]
fn given_picked_cvs_and_surface(world: &mut BddWorld) {
    add_flat_patch(world, SIDE_BY_SIDE[0], [0.0, 6.0], [0.0, 6.0]);
    add_flat_patch(world, SIDE_BY_SIDE[1], [8.0, 14.0], [0.0, 6.0]);
    pick_place_with(world, "Pick CV", [0.0; 3]);
    pick_with(world, "Pick Object", SIDE_BY_SIDE[1]);
    let refs = picked_refs(world).expect("picked items");
    assert_eq!(refs.len(), 2, "a CV and a surface, got {refs:?}");
}

#[when("I box-drag around the whole cube")]
fn when_box_drag_cube(world: &mut BddWorld) {
    box_around(world, &CUBE_SIDES);
}

#[when("I click there")]
fn when_click_overlapping(world: &mut BddWorld) {
    click_shown(world, OVERLAPPED[0]);
}

/// The box has all of the right surface and only a part of the left one.
#[when("I drag the box right to left")]
fn when_drag_places_right_to_left(world: &mut BddWorld) {
    drag_places(world, [15.0, -1.0, 0.0], [3.0, 7.0, 0.0]);
}

#[when(r#"I enter "door_*""#)]
fn when_enter_wildcard(world: &mut BddWorld) {
    start_named_tool(world, "Pick Object");
    enter(world, "Name", "door_*");
}

#[when("I pick all objects")]
fn when_pick_all_objects(world: &mut BddWorld) {
    start_named_tool(world, "Pick All Objects");
}

#[when("I choose Pick Nothing")]
fn when_choose_pick_nothing(world: &mut BddWorld) {
    start_named_tool(world, "Pick Nothing");
}

#[given("surfaces on layers A and B")]
fn given_surfaces_layers_a_b(world: &mut BddWorld) {
    create_set_of_panels(world, "A", &LAYER_A);
    add_flat_patch(world, "LayerB1", [30.0, 40.0], [0.0, 10.0]);
    let keys = body_keys(world, &["LayerB1"]);
    create_collection(world, "B", None, Some(keys));
}

#[given(regex = r#"^layer "([^"]+)" has three surfaces and one is picked$"#)]
fn given_layer_three_surfaces_one_picked(world: &mut BddWorld, layer: String) {
    create_set_of_panels(world, &layer, &THREE);
    // Without a tool, a click takes a face, and a layer has objects.
    start_pick(world, "Pick Object");
    click_panel(world, THREE[0]);
    assert_picked(world, &THREE[..1]);
}

/// Give the surfaces `names` the appearance `shader`.
fn paint(world: &mut BddWorld, shader: &str, names: &[&str]) {
    let client = world.client().expect("wire client");
    let listed = client.appearances().list().expect("appearances.list");
    let listed = listed.appearances.unwrap_or_default();
    let found = listed.iter().find(|look| look.display_name == shader);
    let look = found.unwrap_or_else(|| panic!("expected appearance {shader:?} in {listed:?}"));
    for key in body_keys(world, names) {
        let args = AssignAppearanceArgs {
            scope: "body".into(),
            key,
            appearance_id: look.id.clone(),
        };
        let assigned = client.appearances().assign(&args);
        assigned.unwrap_or_else(|e| panic!("appearances.assign({args:?}): {e}"));
    }
}

#[given("four surfaces, two of them with shader A")]
fn given_four_surfaces_two_shader_a(world: &mut BddWorld) {
    let all = [SHADED[0], SHADED[1], "Plain1", "Plain2"];
    create_set_of_panels(world, "FourSurfaces", &all);
    create_studio_appearance(world, "A");
    paint(world, "A", &SHADED);
}

/// A collection gives its colour to its surfaces, thus the surface itself has no shader.
#[given(regex = r#"^a surface inheriting shader "([^"]+)" from its group$"#)]
fn given_surface_inheriting_shader(world: &mut BddWorld, shader: String) {
    create_set_of_panels(world, &shader, &[INHERITS]);
    add_flat_patch(world, DIRECT, [15.0, 25.0], [0.0, 10.0]);
    create_studio_appearance(world, &shader);
    paint(world, &shader, &[DIRECT]);
}

#[when("I pick by layer on a layer-A surface")]
fn when_pick_by_layer_a(world: &mut BddWorld) {
    pick_with(world, "Pick by Layer", LAYER_A[0]);
}

#[when("I left-click one of them with Pick by Layer")]
fn when_left_click_pick_by_layer(world: &mut BddWorld) {
    pick_with(world, "Pick by Layer", THREE[1]);
}

#[when("I pick by shader on one shader-A surface")]
fn when_pick_by_shader_a(world: &mut BddWorld) {
    pick_with(world, "Pick by Shader", SHADED[0]);
}

#[when(regex = r#"^I pick another surface with "([^"]+)" via Pick by Shader$"#)]
fn when_pick_by_shader_named(world: &mut BddWorld, _shader: String) {
    pick_with(world, "Pick by Shader", DIRECT);
}

#[then(regex = r#"^six surfaces are picked and the control panel reports "([^"]+)"$"#)]
fn then_six_surfaces_picked(world: &mut BddWorld, report: String) {
    assert_picked(world, &CUBE_SIDES);
    expect::text_shown(world, &[&report]);
}

#[then("a chooser lists both faces by name and picking a name picks that face only")]
fn then_chooser_lists_both_faces(world: &mut BddWorld) {
    expect::text_shown(world, &OVERLAPPED);
    click_ui_widget(world, OVERLAPPED[1]);
    assert_picked(world, &OVERLAPPED[1..]);
}

#[then("both surfaces are picked")]
fn then_both_surfaces_picked(world: &mut BddWorld) {
    assert_picked(world, &SIDE_BY_SIDE);
}

#[then("both are picked")]
fn then_both_doors_picked(world: &mut BddWorld) {
    assert_picked(world, &["door_L", "door_R"]);
}

#[then("every object, including the light, is picked")]
fn then_every_object_including_light_picked(world: &mut BddWorld) {
    eventually("picked objects", || {
        let refs = picked_refs(world)?;
        // The scene has its own light in addition to the one of the scenario.
        let lights = world.client()?.lighting().lights();
        let lights = lights.map_err(|cause| format!("lighting.lights: {cause}"))?;
        let count = lights.lights.unwrap_or_default().len();
        let picked = refs.iter().filter(|text| text.starts_with("light:"));
        let bodies = live_bodies(world);
        let owners = refs.iter().filter_map(|text| owner(&bodies, text));
        let owners: BTreeSet<_> = owners.collect();
        let objects = BTreeSet::from([CURVE, VISIBLE].map(String::from));
        let is_all = count > 1 && picked.count() == count && owners == objects;
        let message = || format!("expected {objects:?} and {count} lights, got {refs:?}");
        is_all.then_some(()).ok_or_else(message)
    });
}

#[then("that surface is not picked")]
fn then_hidden_surface_not_picked(world: &mut BddWorld) {
    eventually("picked objects", || {
        let refs = picked_refs(world)?;
        let bodies = live_bodies(world);
        let owners: Vec<_> = refs
            .iter()
            .filter_map(|text| owner(&bodies, text))
            .collect();
        let message = || format!("expected only {VISIBLE:?} picked, got {owners:?}");
        (owners == [VISIBLE]).then_some(()).ok_or_else(message)
    });
}

#[then("nothing is picked and the control panel shows no selection")]
fn then_nothing_picked_control_panel(world: &mut BddWorld) {
    assert_picked(world, &[]);
    expect::status(world, &["Ready"]);
}

#[then("all layer-A surfaces are picked")]
fn then_all_layer_a_picked(world: &mut BddWorld) {
    assert_picked(world, &LAYER_A);
}

#[then("all three are picked")]
fn then_all_three_picked(world: &mut BddWorld) {
    assert_picked_in_turn(world, &THREE);
}

#[then("both shader-A surfaces are picked")]
fn then_both_shader_a_picked(world: &mut BddWorld) {
    assert_picked(world, &SHADED);
}

#[then("the inheriting surface is picked")]
fn then_inheriting_surface_picked(world: &mut BddWorld) {
    assert_picked(world, &[INHERITS, DIRECT]);
}
