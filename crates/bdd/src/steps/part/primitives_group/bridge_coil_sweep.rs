// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model bridge steps for Coil, Sweep, Thin-Wall Extrude, Revolve, and Chamfer (#4405).

use crate::{
    mm_point,
    steps::part::{
        patterns_work_group::{
            ops::{assert_body_count, assert_body_valid, body_volume_cm3},
            work_plane_2::circle_sketch,
        },
        shared::{add_feature_wire, assert_model_healthy, select_first_body_edge},
        shared_fixtures::new_part,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{AddSketchEntityArgs, BodyRangeBoxArgs, CreateSketchArgs};
use serde_json::json;

fn create_sketch(world: &BddWorld, plane: &str) -> i64 {
    world
        .client()
        .expect("wire client")
        .sketch()
        .create(&CreateSketchArgs {
            plane: plane.into(),
            ..Default::default()
        })
        .expect("sketch.create")
        .sketch_index
}

fn add_line(world: &BddWorld, sid: i64, p0: [f64; 2], p1: [f64; 2], construction: bool) -> i64 {
    let id = world
        .client()
        .expect("wire client")
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sid,
            kind: "line".into(),
            points: Some(vec![mm_point(p0), mm_point(p1)]),
            construction,
            ..Default::default()
        })
        .expect("sketch.add_entity(line)")
        .entity_id;
    i64::try_from(id).expect("sketch entity id")
}

fn add_circle(world: &BddWorld, sid: i64, center: [f64; 2], radius_mm: f64) {
    world
        .client()
        .expect("wire client")
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sid,
            kind: "circle".into(),
            points: Some(vec![mm_point(center)]),
            radius: format!("{radius_mm} mm"),
            ..Default::default()
        })
        .expect("sketch.add_entity(circle)");
}

#[given("a circle of radius 0.8 mm, 5.7 mm from the Z axis")]
fn given_coil_circle_offset_from_z(world: &mut BddWorld) {
    new_part(world);
    let sid = create_sketch(world, "xz");
    add_circle(world, sid, [5.7, 0.0], 0.8);
    world.sketch.active_sketch_index = Some(sid);
}

#[when("a coil of pitch 4 mm and 9.5 revolutions is added through the bridge")]
fn when_add_coil_pitch_4_rev_9_5(world: &mut BddWorld) {
    let sid = world
        .sketch
        .active_sketch_index
        .expect("coil profile sketch");
    add_feature_wire(
        world,
        "coil",
        json!({
            "sketchIndex": sid,
            "axisRef": "origin/axis/z",
            "pitch": "4 mm",
            "revolutions": "9.5",
        }),
    );
}

#[when("a coil is added with its direction flipped")]
fn when_add_coil_flipped(world: &mut BddWorld) {
    let sid = world
        .sketch
        .active_sketch_index
        .expect("coil profile sketch");
    let axis_ref = match world.part.last_feature_id {
        Some(entity_id) => format!("entity/{entity_id}"),
        None => "origin/axis/z".to_owned(),
    };
    add_feature_wire(
        world,
        "coil",
        json!({
            "sketchIndex": sid,
            "axisRef": axis_ref,
            "pitch": "15 mm",
            "revolutions": "2",
            "direction": "negative",
        }),
    );
}

#[then("the coil advances toward the negative end of that axis")]
fn then_coil_advances_negative_z(world: &mut BddWorld) {
    assert_body_count(world, 1);
    assert_body_valid(world, 0);
    let rb = world
        .client()
        .expect("wire client")
        .body()
        .range_box(&BodyRangeBoxArgs {
            body_index: 0,
            ..Default::default()
        })
        .expect("body.range_box");
    let min_z = rb.min.unwrap_or_default().get(2).copied().unwrap_or(0.0);
    assert!(
        min_z < -1.0e-3,
        "expected flipped coil to advance toward -Z, got min_z={min_z}"
    );
}

#[given("a circle profile and a curved path")]
fn given_circle_profile_and_curved_path(world: &mut BddWorld) {
    new_part(world);
    let profile = circle_sketch(world, "origin/plane/xy", "3 mm");
    let path = create_sketch(world, "xz");
    add_line(world, path, [0.0, 0.0], [0.0, 20.0], false);
    add_line(world, path, [0.0, 20.0], [15.0, 35.0], false);
    world.sketch.active_sketch_index = Some(profile);
    world.part.last_feature_id = Some(path);
}

#[given(
    "a sketch with a circle and a second sketch with a connected path of lines and tangent arcs"
)]
fn given_circle_and_connected_path_sketch(world: &mut BddWorld) {
    given_circle_profile_and_curved_path(world);
}

#[when("a sweep is added through the bridge")]
fn when_add_sweep_bridge(world: &mut BddWorld) {
    let profile = world.sketch.active_sketch_index.expect("profile sketch");
    let path = world.part.last_feature_id.unwrap_or(profile + 1);
    add_feature_wire(
        world,
        "sweep",
        json!({ "sketchIndex": profile, "pathSketchIndex": path }),
    );
}

#[when("a sweep with a 1 mm thin wall is added through the bridge")]
fn when_add_thin_wall_sweep_bridge(world: &mut BddWorld) {
    let profile = world.sketch.active_sketch_index.expect("profile sketch");
    let path = world.part.last_feature_id.unwrap_or(profile + 1);
    add_feature_wire(
        world,
        "sweep",
        json!({
            "sketchIndex": profile,
            "pathSketchIndex": path,
            "thinThickness": "1 mm",
        }),
    );
}

#[then("one healthy solid follows the whole path, as in SolidWorks")]
fn then_one_healthy_solid_follows_path(world: &mut BddWorld) {
    assert_body_count(world, 1);
    assert_body_valid(world, 0);
    assert!(body_volume_cm3(world, 0) > 0.0, "expected positive volume");
    assert_model_healthy(&world.client().expect("wire client"));
}

#[then("the result is a tube with a 1 mm wall")]
fn then_result_is_1mm_tube(world: &mut BddWorld) {
    assert_body_count(world, 1);
    assert_body_valid(world, 0);
    assert!(
        body_volume_cm3(world, 0) > 0.0,
        "expected positive tube volume"
    );
}

#[given("a sketch with an open chain of two lines")]
fn given_open_chain_two_lines(world: &mut BddWorld) {
    new_part(world);
    let sid = create_sketch(world, "xy");
    add_line(world, sid, [0.0, 0.0], [20.0, 0.0], false);
    add_line(world, sid, [20.0, 0.0], [20.0, 15.0], false);
    world.sketch.active_sketch_index = Some(sid);
}

#[when("an extrusion with a 1 mm thin wall is added through the bridge")]
fn when_add_thin_wall_extrusion(world: &mut BddWorld) {
    let sid = world.sketch.active_sketch_index.expect("open chain sketch");
    add_feature_wire(
        world,
        "extrude",
        json!({
            "sketchIndex": sid,
            "distance": "10 mm",
            "thinThickness": "1 mm",
        }),
    );
}

#[then("a solid 1 mm thick follows the chain, as with SolidWorks Thin Feature")]
fn then_solid_1mm_follows_chain(world: &mut BddWorld) {
    assert_body_count(world, 1);
    assert_body_valid(world, 0);
    assert!(
        body_volume_cm3(world, 0) > 0.0,
        "expected positive thin-wall volume"
    );
}

#[given("a profile and a construction line axis")]
fn given_profile_and_construction_line_axis(world: &mut BddWorld) {
    new_part(world);
    let sid = create_sketch(world, "xz");
    add_line(world, sid, [5.0, 0.0], [15.0, 0.0], false);
    add_line(world, sid, [15.0, 0.0], [15.0, 10.0], false);
    add_line(world, sid, [15.0, 10.0], [5.0, 10.0], false);
    add_line(world, sid, [5.0, 10.0], [5.0, 0.0], false);
    let axis_id = add_line(world, sid, [0.0, -5.0], [0.0, 15.0], true);
    world.sketch.active_sketch_index = Some(sid);
    world.part.last_feature_id = Some(axis_id);
}

#[given("a solid cylinder")]
fn given_solid_cylinder(world: &mut BddWorld) {
    new_part(world);
    let sid = circle_sketch(world, "origin/plane/xy", "10 mm");
    add_feature_wire(
        world,
        "extrude",
        json!({ "sketchIndex": sid, "distance": "20 mm" }),
    );
    world.part.last_volume_cm3 = Some(body_volume_cm3(world, 0));
}

#[when("the user chamfers one of its circular edges")]
fn when_chamfer_circular_edge(world: &mut BddWorld) {
    let edge = select_first_body_edge(world);
    add_feature_wire(
        world,
        "chamfer",
        json!({ "edgeRefs": [edge], "distance": "1 mm" }),
    );
}

#[then("one healthy solid is created")]
fn then_one_healthy_solid_created(world: &mut BddWorld) {
    assert_body_count(world, 1);
    assert_body_valid(world, 0);
    assert!(
        body_volume_cm3(world, 0) > 0.0,
        "expected positive solid volume"
    );
    assert_model_healthy(&world.client().expect("wire client"));
}
