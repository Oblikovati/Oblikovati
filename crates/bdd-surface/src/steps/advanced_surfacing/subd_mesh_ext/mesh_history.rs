// SPDX-License-Identifier: GPL-2.0-only
//! What the results of the mesh tools do when a source changes later (#4405).

use super::meshes::{add_mesh, grid, triangles_of};
use crate::{
    steps::advanced_surfacing::{
        audit::notes::{recall, remember},
        geometry_probe::feature_body,
        shared::add_named_feature,
        surfaces_ext::faces::edges_of,
        tool_picks::{accept, begin, made, new_features, pick_at},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const FLOOR: &str = "FloorMesh";
const SLOPE: &str = "SlopeMesh";
const MOVED: &str = "MovedMesh";
const CURVE: &str = "intersection-curve";
/// Distance in cm that a mesh moves up. The meshes then cross at x = 5.2 cm and not at 5 cm.
const UP_CM: f64 = 1.0;

/// A flat mesh, and a steep one that crosses it in the line x = 5 cm.
#[given("two meshes that cross each other")]
fn given_two_crossing_meshes(world: &mut BddWorld) {
    let floor = grid([0.0; 2], [10.0; 2], 8, |_, _| 0.0, |_, _| true);
    add_mesh(world, FLOOR, &floor);
    let slope = |x: f64, _: f64| (x - 5.0) * 5.0;
    let steep = grid([4.3, 0.0], [5.7, 10.0], 4, slope, |_, _| true);
    add_mesh(world, SLOPE, &steep);
}

#[when("I intersect them and then move one of the meshes")]
fn when_intersect_and_move(world: &mut BddWorld) {
    begin(world, "Mesh Intersect");
    pick_at(world, "Meshes", [2.1, 2.4, 0.0]);
    pick_at(world, "Meshes", [5.5, 5.2, 2.5]);
    accept(world);
    let curve = made(world);
    let places = edges_of(world, &curve).concat();
    assert!(
        places.iter().all(|at| (at[0] - 5.0).abs() < 1e-3),
        "expected the line x = 5 cm, got {places:?}"
    );
    remember(world, CURVE, &places.concat());
    let body = feature_body(world, FLOOR).index;
    let args = json!({ "bodyIndex": body, "translation": [0.0, 0.0, UP_CM] });
    add_named_feature(world, "moveBody", args, MOVED);
    let moved = triangles_of(world, MOVED).concat();
    assert!(
        moved.iter().all(|at| (at[2] - UP_CM).abs() < 1e-6),
        "expected the floor at z = {UP_CM} cm, got {:?}",
        moved.first()
    );
}

#[then("the intersection curves do not change")]
fn then_intersection_curves_stay(world: &mut BddWorld) {
    let before = recall(world, CURVE);
    assert_eq!(
        edges_of(world, &made_curve(world)).concat().concat(),
        before
    );
}

/// The one feature between the meshes and the move.
fn made_curve(world: &BddWorld) -> String {
    let new = new_features(world);
    let curves: Vec<String> = new.into_iter().filter(|name| name != MOVED).collect();
    assert_eq!(curves.len(), 1, "curves of the intersection: {curves:?}");
    curves[0].clone()
}
