// SPDX-License-Identifier: GPL-2.0-only
//! Geometric and visual orientation of surfaces. The application reverses the normals of one body
//! with Repair Bodies. It has no command that takes the camera or a seed surface as the reference
//! (#4304, review of #4453).

use crate::{
    steps::{
        advanced_surfacing::{
            audit::{
                drawn_panels::{click_place, look_down_at},
                notes::{recall, remember},
            },
            edit_panel::set_open_choice,
            geometry_probe::{distance, feature_body, surface_at},
            nav_pick::view_pick::pick_all,
            shared::{add_named_feature, click_ui_widget},
            tool_picks::{accept, assert_nothing_made, begin, made, pick_at},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::CalculateFacetsArgs;
use serde_json::json;

const REVERSE: &str = "Part.RepairBodies";
const VISUAL: &str = "Set Visual Surface Orientation";
const UNIFY: &str = "Unify Surface Orientation";
const AWAY: &str = "AwaySrf";
const EDGE_ON: &str = "EdgeOnSrf";
const VISUAL_BACK: &str = "VisualBackSrf";
const MIXED: [&str; 3] = ["Mix1", "Mix2", "Mix3"];
const NEIGHBOURS: [&str; 4] = ["UnifyP1", "UnifyP2", "UnifyP3", "UnifyP4"];
/// Side of each flat surface in cm.
const SIDE_CM: f64 = 5.0;

/// Add a flat surface that starts at `x` cm. Its normal points to +Z, or to -Z.
///
/// # Example
/// `add_facing(world, "Flipped", 0.0, false);`
pub(crate) fn add_facing(world: &mut BddWorld, name: &str, x: f64, is_up: bool) {
    let ys = if is_up {
        [0.0, 2.5, 5.0]
    } else {
        [5.0, 2.5, 0.0]
    };
    let rows = ys.map(|y| [x, x + SIDE_CM / 2.0, x + SIDE_CM].map(|x| [x, y, 0.0]));
    add_named_feature(world, "networkSurface", json!({ "uCurves": rows }), name);
    let normal = normal_z(world, name);
    let expected = if is_up { 1.0 } else { -1.0 };
    assert!(
        (normal - expected).abs() < 1e-6,
        "{name:?}: normal along Z is {normal}"
    );
}

/// The part along Z of the unit normal. The camera looks down, thus 1 is toward the camera.
fn normal_z(world: &BddWorld, name: &str) -> f64 {
    surface_at(world, name, [0.5, 0.5]).1[2]
}

/// The part along Z of the normals that the view uses to draw the surface.
///
/// # Example
/// `let front = drawn_normal_z(world, "Flipped");`
pub(crate) fn drawn_normal_z(world: &BddWorld, name: &str) -> f64 {
    let args = CalculateFacetsArgs {
        body_index: feature_body(world, name).index,
        tolerance: 0.01,
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let facets = client.body().calculate_facets(&args);
    let facets = facets.unwrap_or_else(|e| panic!("body.calculateFacets({args:?}): {e}"));
    let normals = facets.normal_vectors.unwrap_or_default();
    let (normals, _) = normals.as_chunks::<3>();
    assert!(!normals.is_empty(), "{name:?}: expected drawn normals");
    normals.iter().map(|normal| normal[2]).sum::<f64>() / normals.len() as f64
}

#[given("a surface whose normal points away from the camera")]
fn given_surface_away_from_camera(world: &mut BddWorld) {
    add_facing(world, AWAY, 0.0, false);
}

#[when("I set the geometric orientation toward the camera")]
fn when_set_geom_orient_toward_camera(world: &mut BddWorld) {
    begin(world, REVERSE);
    pick_at(world, "Body", [2.5, 2.5, 0.0]);
    set_open_choice(world, "Operation", "Reverse Normals");
    accept(world);
}

#[then("the surface normal points toward the camera")]
fn then_normal_points_toward_camera(world: &mut BddWorld) {
    let normal = normal_z(world, &made(world));
    assert!(
        normal > 0.999,
        "expected the normal toward the camera, got {normal} along Z"
    );
}

/// The surface stands along Y and Z, thus a camera that looks down sees only its edge.
#[given("a planar surface seen exactly edge-on")]
fn given_planar_edge_on(world: &mut BddWorld) {
    let row = |z: f64| [0.0, 2.5, 5.0].map(|y| [0.0, y, z]);
    let args = json!({ "uCurves": [row(0.0), row(2.5), row(5.0)] });
    add_named_feature(world, "networkSurface", args, EDGE_ON);
    begin(world, REVERSE);
    let pressed = world.click_widget_with_role("Body", "button");
    pressed.expect("press \"Body\"");
    look_down_at(world, [-7.0, 2.5, 5.0]);
}

#[when("I click it")]
fn when_click_edge_on(world: &mut BddWorld) {
    click_place(world, [0.0, 2.5, 5.0]);
}

#[then("nothing changes and the prompt asks to pick elsewhere")]
fn then_edge_on_no_change(world: &mut BddWorld) {
    expect::field_value(world, "Body", "0/1");
    assert_nothing_made(world);
    expect::status(world, &["elsewhere"]);
}

#[given("a surface whose visual back faces the camera")]
fn given_visual_back_faces_camera(world: &mut BddWorld) {
    add_facing(world, VISUAL_BACK, 0.0, false);
    let drawn = drawn_normal_z(world, VISUAL_BACK);
    assert!(
        drawn < 0.0,
        "expected the back toward the camera, got {drawn} along Z"
    );
    let quarter = surface_at(world, VISUAL_BACK, [0.25, 0.75]).0;
    remember(world, "uv-place", &quarter);
}

#[when("I set its visual orientation toward the camera")]
fn when_set_visual_toward_camera(world: &mut BddWorld) {
    begin(world, VISUAL);
    pick_at(world, "Surfaces", [2.5, 2.5, 0.0]);
    click_ui_widget(world, "Toward Camera");
    accept(world);
}

#[then("its visual front faces the camera and its U and V directions are unchanged")]
fn then_visual_front_uv_unchanged(world: &mut BddWorld) {
    let drawn = drawn_normal_z(world, VISUAL_BACK);
    assert!(
        drawn > 0.0,
        "expected the front toward the camera, got {drawn} along Z"
    );
    let place = recall(world, "uv-place");
    let after = surface_at(world, VISUAL_BACK, [0.25, 0.75]).0;
    assert!(
        distance(after, [place[0], place[1], place[2]]) < 1e-6,
        "{place:?} is at {after:?}"
    );
}

#[given("three surfaces with mixed orientations are selected")]
fn given_three_mixed_visual(world: &mut BddWorld) {
    for (index, name) in MIXED.into_iter().enumerate() {
        add_facing(world, name, 6.0 * index as f64, index != 1);
    }
    pick_all(world, &MIXED);
}

#[when("I apply Toward camera")]
fn when_apply_toward_camera(world: &mut BddWorld) {
    look_down_at(world, [8.5, 2.5, 0.0]);
    begin(world, VISUAL);
    click_ui_widget(world, "Toward Camera");
    accept(world);
}

#[then("all three show their front faces to the camera")]
fn then_all_three_front(world: &mut BddWorld) {
    let drawn = MIXED.map(|name| drawn_normal_z(world, name));
    assert!(
        drawn.iter().all(|z| *z > 0.0),
        "drawn normals along Z: {drawn:?}"
    );
}

/// The second and the fourth surface face down, thus away from the first one.
#[given("four adjacent patches with mixed orientations")]
#[given("four adjacent surfaces where two face inward")]
fn given_four_mixed_patches(world: &mut BddWorld) {
    for (index, name) in NEIGHBOURS.into_iter().enumerate() {
        add_facing(world, name, SIDE_CM * index as f64, index % 2 == 0);
    }
}

fn pick_neighbours(world: &mut BddWorld) {
    begin(world, UNIFY);
    for index in 0..NEIGHBOURS.len() {
        pick_at(
            world,
            "Surfaces",
            [SIDE_CM * (index as f64 + 0.5), 2.5, 0.0],
        );
    }
}

#[when("I unify their orientation")]
fn when_unify_orientation(world: &mut BddWorld) {
    pick_neighbours(world);
    accept(world);
}

#[when("I unify with the outward surface as seed")]
fn when_unify_with_seed(world: &mut BddWorld) {
    pick_neighbours(world);
    pick_at(world, "Seed", [2.5, 2.5, 0.0]);
    accept(world);
}

#[then("all four patches face the same side")]
fn then_all_four_same_side(world: &mut BddWorld) {
    let normals = NEIGHBOURS.map(|name| normal_z(world, name));
    let is_same = normals.iter().all(|z| (z - normals[0]).abs() < 1e-6);
    assert!(is_same, "normals along Z: {normals:?}");
}

/// The seed is the first surface, and it faces up.
#[then("all four face outward")]
fn then_all_four_outward(world: &mut BddWorld) {
    let normals = NEIGHBOURS.map(|name| normal_z(world, name));
    assert!(
        normals.iter().all(|z| *z > 0.999),
        "normals along Z: {normals:?}"
    );
}
