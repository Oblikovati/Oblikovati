// SPDX-License-Identifier: GPL-2.0-only
//! Geometric Orientation: one click turns the normal of a surface toward the camera (#4405).

use super::orientation::{add_facing, normal_z};
use crate::{
    steps::{
        advanced_surfacing::{
            audit::{
                drawn_panels::{click_place, look_down_at},
                notes::{recall, remember},
            },
            geometry_probe::{edit_first_scalar, face_key, surface_at},
            shared::{add_named_feature, start_named_tool},
            tool_picks::{assert_nothing_made, keep_features, made},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const TOOL: &str = "Geometric Orientation";
const AWAY: &str = "AwaySrf";
const BUILT: &str = "BuiltSrf";
const EDGE_ON: &str = "EdgeOnSrf";
const SIDE: &str = "normal-before-save";

fn height(world: &BddWorld, name: &str) -> f64 {
    surface_at(world, name, [0.5, 0.5]).0[2]
}

/// Click the surface `name` with the tool, from above.
fn orient(world: &mut BddWorld, name: &str) {
    let (middle, normal) = surface_at(world, name, [0.5, 0.5]);
    assert!(
        normal[2] < -0.999,
        "{name:?}: expected a normal along -Z, got {normal:?}"
    );
    keep_features(world);
    look_down_at(world, middle);
    start_named_tool(world, TOOL);
    click_place(world, middle);
    expect::status(world, &["toward the camera"]);
}

fn assert_faces_camera(world: &BddWorld, name: &str) {
    let normal = normal_z(world, name);
    assert!(
        normal > 0.999,
        "{name:?}: expected the normal toward the camera, got {normal} along Z"
    );
}

#[given("a surface whose normal points away from the camera")]
fn given_surface_away_from_camera(world: &mut BddWorld) {
    add_facing(world, AWAY, 0.0, false);
}

#[when("I set the geometric orientation toward the camera")]
fn when_set_geom_orient_toward_camera(world: &mut BddWorld) {
    orient(world, AWAY);
}

#[then("the surface normal points toward the camera")]
fn then_normal_points_toward_camera(world: &mut BddWorld) {
    assert_faces_camera(world, &made(world));
}

/// The surface stands along Y and Z, thus a camera that looks down sees only its edge.
#[given("a planar surface seen exactly edge-on")]
fn given_planar_edge_on(world: &mut BddWorld) {
    let row = |z: f64| [0.0, 2.5, 5.0].map(|y| [0.0, y, z]);
    let args = json!({ "uCurves": [row(0.0), row(2.5), row(5.0)] });
    add_named_feature(world, "networkSurface", args, EDGE_ON);
    keep_features(world);
    look_down_at(world, [0.0, 2.5, 5.0]);
    start_named_tool(world, TOOL);
}

#[when("I click it")]
fn when_click_edge_on(world: &mut BddWorld) {
    click_place(world, [0.0, 2.5, 5.0]);
}

#[then("nothing changes and the prompt asks to pick elsewhere")]
fn then_edge_on_no_change(world: &mut BddWorld) {
    expect::status(world, &["pick elsewhere"]);
    assert_nothing_made(world);
}

/// The surface is 1 cm above its source, and the distance is an input that can change.
#[given("a surface built by a feature with construction history")]
fn given_surface_with_history(world: &mut BddWorld) {
    add_facing(world, AWAY, 0.0, false);
    let args = json!({ "surfaceKeys": [face_key(world, AWAY)], "distance": "-10 mm" });
    add_named_feature(world, "surfaceOffset", args, BUILT);
    let found = height(world, BUILT);
    assert!(
        (found - 1.0).abs() < 1e-6,
        "{BUILT:?}: expected Z 1 cm, got {found}"
    );
}

#[given("its geometric orientation was reversed with this tool")]
fn given_reversed_with_tool(world: &mut BddWorld) {
    orient(world, BUILT);
    assert_faces_camera(world, &made(world));
}

#[when("I edit an input of the feature so that the surface is rebuilt")]
fn when_edit_input_of_feature(world: &mut BddWorld) {
    edit_first_scalar(world, BUILT, "-20 mm");
}

#[then("the rebuilt surface has the reversed geometric orientation")]
fn then_rebuilt_is_reversed(world: &mut BddWorld) {
    let surface = made(world);
    let found = height(world, &surface);
    assert!(
        (found - 2.0).abs() < 1e-6,
        "{surface:?}: expected the new place Z 2 cm, got {found}"
    );
    assert_faces_camera(world, &surface);
}

#[given("a surface whose geometric orientation was reversed with this tool")]
fn given_reversed_surface(world: &mut BddWorld) {
    add_facing(world, AWAY, 0.0, false);
    orient(world, AWAY);
    let normal = normal_z(world, &made(world));
    assert!(
        normal > 0.999,
        "expected a reversed normal, got {normal} along Z"
    );
    remember(world, SIDE, &[normal]);
}

#[then("the surface normal points to the same side as before the save")]
fn then_normal_is_as_before_save(world: &mut BddWorld) {
    let before = recall(world, SIDE)[0];
    let now = normal_z(world, &made(world));
    assert!(
        (now - before).abs() < 1e-6,
        "normal along Z: {before}, then {now}"
    );
}
