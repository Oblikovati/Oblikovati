// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Chamfer bridge and screw-head workflows (`solid-model/chamfer`, #4305).

use crate::{
    steps::{
        expect,
        part::{
            panel,
            patterns_work_group::{
                ops::{
                    assert_body_valid, body_volume_cm3, circular_end_face, face_keys, planar_faces,
                },
                work_plane_2::circle_sketch,
            },
            shared::add_feature_wire,
            shared_fixtures::new_part,
            solid_pick,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::{Value, json};
use std::f64::consts::PI;

/// The axis of the cylinders: the normal of the XY plane.
const AXIS: [f64; 3] = [0.0, 0.0, 1.0];

fn cylinder(world: &mut BddWorld, radius_cm: f64, length: &str) {
    new_part(world);
    let radius = format!("{} mm", radius_cm * 10.0);
    circle_feature(world, &radius, json!({ "distance": length }));
}

/// Extrude a circle at the origin of the XY plane.
fn circle_feature(world: &mut BddWorld, radius: &str, mut args: Value) {
    args["sketchIndex"] = json!(circle_sketch(world, "origin/plane/xy", radius));
    add_feature_wire(world, "extrude", args);
}

/// The face of the cylinder that is not flat.
fn cylinder_side(world: &BddWorld) -> String {
    let flat = planar_faces(world, 0);
    let is_side = |key: &String| flat.iter().all(|face| face.key != *key);
    let mut keys = face_keys(world, 0).into_iter();
    keys.find(is_side).expect("the side of the cylinder")
}

fn add_two_distances(world: &mut BddWorld, edge: &str, distances: [&str; 2], reference: &str) {
    let args = json!({
        "edgeRefs": [edge], "chamferType": "twoDistances", "referenceFace": reference,
        "distance": distances[0], "distance2": distances[1],
    });
    add_feature_wire(world, "chamfer", args);
}

fn add_equal(world: &mut BddWorld, edge: &str, distance: &str) {
    add_feature_wire(
        world,
        "chamfer",
        json!({ "edgeRefs": [edge], "distance": distance }),
    );
}

/// The volume (cm3) that a feature removes.
fn cut(world: &mut BddWorld, add: impl FnOnce(&mut BddWorld)) -> f64 {
    let before = body_volume_cm3(world, 0);
    add(world);
    before - body_volume_cm3(world, 0)
}

/// The ring that a bevel removes from the end of a cylinder: the triangle turns about the axis
/// on the circle of its center (theorem of Pappus).
fn bevel_volume(radius: f64, inward: f64, along: f64) -> f64 {
    PI * inward * along * (radius - inward / 3.0)
}

#[given("a cylinder 11.6 mm in diameter and 57 mm long")]
fn cylinder_11_6mm_by_57mm(world: &mut BddWorld) {
    cylinder(world, 0.58, "57 mm");
}

#[when(
    "a chamfer is added through the bridge on one end circle with `chamferType` two-distance, distance 7 mm and distance2 2.5 mm"
)]
fn add_two_distance_chamfer_via_bridge(world: &mut BddWorld) {
    let side = cylinder_side(world);
    let end = solid_pick::edge_toward(world, 0, AXIS);
    world.part.removed_cm3 = Some(cut(world, |world| {
        add_two_distances(world, &end, ["7 mm", "2.5 mm"], &side);
    }));
}

#[then(
    "the feature is created with 7 mm along one face and 2.5 mm along the other, matching the SolidWorks Chamfer (distance-distance type)"
)]
fn verify_two_distance_chamfer_volume(world: &mut BddWorld) {
    let removed = world.part.removed_cm3.expect("the volume of the bevel");
    panel::same_volume(removed, bevel_volume(0.58, 0.25, 0.7));
    assert_body_valid(world, 0);
}

#[then("swapping the two distances mirrors the bevel")]
fn verify_swapping_two_distances_mirrors_bevel(world: &mut BddWorld) {
    // The other end of the cylinder, with the distances in the other order from its end face.
    let end = circular_end_face(world).key;
    let edge = solid_pick::edge_toward(world, 0, AXIS.map(|part| -part));
    let removed = cut(world, |world| {
        add_two_distances(world, &edge, ["2.5 mm", "7 mm"], &end);
    });
    panel::same_volume(removed, bevel_volume(0.58, 0.25, 0.7));
}

#[then("the accepted chamfer types are listed by `list_feature_kinds`")]
fn verify_chamfer_types_in_list_feature_kinds(_world: &mut BddWorld) {
    expect::not_implemented(
        "list_feature_kinds is a tool of the MCP bridge, not of the application",
    );
}

#[given("a part with a 26 mm diameter, 5 mm thick disc and a 10 mm bore")]
fn create_disc_with_bore(world: &mut BddWorld) {
    cylinder(world, 1.3, "5 mm");
    circle_feature(
        world,
        "5 mm",
        json!({ "distance": "5 mm", "operation": "cut" }),
    );
}

#[when(
    "the chamfer feature is added through the bridge with a face selection of the planar end face and distance 0.4 mm"
)]
fn add_chamfer_planar_end_face(_world: &mut BddWorld) {
    expect::not_implemented("the API contract of the chamfer has no faceRefs (Oblikovati.API gap)");
}

#[then(
    "every boundary edge of that face is chamfered, as when a face is selected in the SolidWorks Chamfer feature"
)]
fn verify_both_annular_edges_chamfered(_world: &mut BddWorld) {
    expect::not_implemented(
        "every boundary edge of that face is chamfered, as when a face is selected in the SolidWorks Chamfer feature",
    );
}

#[then(
    "the chamfer arguments accept `faceRefs` or `facesGeom` in addition to `edgeRefs` and `edgesGeom`"
)]
fn verify_chamfer_accepts_face_refs(_world: &mut BddWorld) {
    expect::not_implemented(
        "the chamfer arguments accept `faceRefs` or `facesGeom` in addition to `edgeRefs` and `edgesGeom`",
    );
}

#[then("a cylindrical face selection chamfers the circles at both ends of the face")]
fn verify_cylindrical_face_chamfers_both_ends(_world: &mut BddWorld) {
    expect::not_implemented(
        "a cylindrical face selection chamfers the circles at both ends of the face",
    );
}

#[given("a cylinder 10 mm in diameter and 12 mm long")]
fn create_cylinder_10x12(world: &mut BddWorld) {
    cylinder(world, 0.5, "12 mm");
}

#[when(
    "a chamfer of type distance-and-angle with distance 0.5 mm and angle 45 deg is added on its end circles"
)]
fn add_distance_angle_chamfer_on_end_circles(world: &mut BddWorld) {
    let ends = [AXIS, AXIS.map(|part| -part)];
    let edges = ends.map(|side| solid_pick::edge_toward(world, 0, side));
    let args = json!({
        "edgeRefs": edges, "chamferType": "distanceAndAngle",
        "distance": "0.5 mm", "angle": "45 deg",
    });
    world.part.removed_cm3 = Some(cut(world, |world| {
        add_feature_wire(world, "chamfer", args);
    }));
}

#[then("the volume removed equals the equal-distance 0.5 mm chamfer")]
fn verify_distance_angle_45_equals_equal_distance(world: &mut BddWorld) {
    let removed = world
        .part
        .removed_cm3
        .expect("the volume of the two bevels");
    panel::same_volume(removed, 2.0 * bevel_volume(0.5, 0.05, 0.05));
}

#[given(
    "a part built as a cylinder with a 0.3 mm 45 degree chamfer on one end and a smaller cylinder boss on the other"
)]
fn build_screw_head_with_boss(world: &mut BddWorld) {
    cylinder(world, 0.5, "5 mm");
    let bottom = solid_pick::edge_toward(world, 0, AXIS.map(|part| -part));
    add_equal(world, &bottom, "0.3 mm");
    circle_feature(
        world,
        "2.5 mm",
        json!({ "distance": "12 mm", "operation": "join" }),
    );
}

#[when("a 0.3 mm chamfer is added on the closed circular edge of the boss through the bridge")]
fn add_boss_end_chamfer(world: &mut BddWorld) {
    let end = solid_pick::edge_toward(world, 0, AXIS);
    world.part.removed_cm3 = Some(cut(world, |world| add_equal(world, &end, "0.3 mm")));
}

#[then("the chamfer is created and the body stays a valid B-rep")]
fn verify_boss_chamfer_valid(world: &mut BddWorld) {
    let removed = world.part.removed_cm3.expect("the volume of the bevel");
    panel::same_volume(removed, bevel_volume(0.25, 0.03, 0.03));
    assert_body_valid(world, 0);
}
