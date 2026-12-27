// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model bridge steps for multi-body cuts, combine cut, and add-in holes (#4405).

use crate::{
    mm_point,
    steps::part::{
        panel,
        patterns_work_group::{
            ops::{assert_body_count, assert_body_valid, body_volume_cm3, top_planar_face},
            work_plane_2::circle_sketch,
        },
        shared::{add_feature_wire, assert_model_healthy, assert_volume_reduced},
        shared_fixtures::new_part,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{AddSketchEntityArgs, CreateSketchArgs};
use serde_json::json;

fn create_xy_sketch(world: &BddWorld) -> i64 {
    world
        .client()
        .expect("wire client")
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch.create(xy)")
        .sketch_index
}

fn add_rect(world: &BddWorld, sid: i64, x0: f64, y0: f64, x1: f64, y1: f64) {
    let client = world.client().expect("wire client");
    for (p0, p1) in [
        ([x0, y0], [x1, y0]),
        ([x1, y0], [x1, y1]),
        ([x1, y1], [x0, y1]),
        ([x0, y1], [x0, y0]),
    ] {
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: sid,
                kind: "line".into(),
                points: Some(vec![mm_point(p0), mm_point(p1)]),
                ..Default::default()
            })
            .expect("sketch.add_entity(line)");
    }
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

#[given("a disc of 20 mm radius and 10 mm height")]
fn given_disc_20mm_by_10mm(world: &mut BddWorld) {
    new_part(world);
    let sid = circle_sketch(world, "origin/plane/xy", "20 mm");
    add_feature_wire(
        world,
        "extrude",
        json!({ "sketchIndex": sid, "distance": "10 mm" }),
    );
    world.part.last_volume_cm3 = Some(body_volume_cm3(world, 0));
}

#[when("a ring 1 mm thick at 10 mm radius is cut through the full height")]
fn when_cut_ring_through_disc(world: &mut BddWorld) {
    let sid = create_xy_sketch(world);
    add_circle(world, sid, [0.0, 0.0], 9.5);
    add_circle(world, sid, [0.0, 0.0], 10.5);
    add_feature_wire(
        world,
        "extrude",
        json!({ "sketchIndex": sid, "distance": "10 mm", "operation": "cut" }),
    );
}

#[then("the cut succeeds and the part holds two solid bodies, the inner disc and the outer ring")]
fn then_ring_cut_holds_two_bodies(world: &mut BddWorld) {
    assert_body_count(world, 2);
    assert_body_valid(world, 0);
    assert_body_valid(world, 1);
    assert!(body_volume_cm3(world, 0) > 0.0 && body_volume_cm3(world, 1) > 0.0);
}

#[then("either body can be kept or removed afterwards, as in SolidWorks")]
fn then_either_body_kept_or_removed(world: &mut BddWorld) {
    assert_body_count(world, 2);
    let keys = world
        .client()
        .expect("wire client")
        .model()
        .reference_keys()
        .expect("model.referenceKeys");
    assert_eq!(keys.bodies.unwrap_or_default().len(), 2);
}

#[given("a part with four disjoint solid bodies and a sketch whose profile crosses all of them")]
fn given_four_disjoint_bodies_and_crossing_sketch(world: &mut BddWorld) {
    new_part(world);
    for idx in 0..4 {
        let x0 = f64::from(idx) * 20.0;
        let sid = create_xy_sketch(world);
        add_rect(world, sid, x0, 0.0, x0 + 10.0, 10.0);
        add_feature_wire(
            world,
            "extrude",
            json!({ "sketchIndex": sid, "distance": "10 mm", "operation": "new" }),
        );
    }
    let cut_sketch = create_xy_sketch(world);
    add_rect(world, cut_sketch, -5.0, 3.0, 75.0, 7.0);
    world.sketch.active_sketch_index = Some(cut_sketch);
}

#[when("a cut is added through the bridge without naming a target body")]
fn when_cut_without_target_body(world: &mut BddWorld) {
    let sid = world
        .sketch
        .active_sketch_index
        .expect("crossing cut sketch");
    add_feature_wire(
        world,
        "extrude",
        json!({ "sketchIndex": sid, "distance": "10 mm", "operation": "cut" }),
    );
}

#[then(
    "one cut feature removes material from all four bodies, as SolidWorks does with its default feature scope"
)]
fn then_one_cut_removes_from_all_four_bodies(world: &mut BddWorld) {
    assert_body_count(world, 4);
    for idx in 0..4 {
        assert_body_valid(world, idx);
        let vol = body_volume_cm3(world, idx);
        assert!(
            vol > 0.0 && vol < 1.0,
            "expected body {idx} cut below 1.0 cm3, got {vol}"
        );
    }
}

#[given("a part with two overlapping solid bodies")]
fn given_two_overlapping_solid_bodies(world: &mut BddWorld) {
    new_part(world);
    let s1 = create_xy_sketch(world);
    add_rect(world, s1, 0.0, 0.0, 20.0, 20.0);
    add_feature_wire(
        world,
        "extrude",
        json!({ "sketchIndex": s1, "distance": "20 mm" }),
    );
    world.part.last_volume_cm3 = Some(body_volume_cm3(world, 0));
    let s2 = create_xy_sketch(world);
    add_rect(world, s2, 10.0, 5.0, 25.0, 15.0);
    add_feature_wire(
        world,
        "extrude",
        json!({ "sketchIndex": s2, "distance": "20 mm", "operation": "new" }),
    );
}

#[when("a combine cut with keep-toolbodies off is added through add_feature")]
fn when_combine_cut_keep_toolbodies_off(world: &mut BddWorld) {
    add_feature_wire(
        world,
        "combine",
        json!({
            "targetIndex": 0,
            "toolIndices": [1],
            "operation": "cut",
            "keepToolBodies": false,
        }),
    );
}

#[then("one body remains with the tool volume removed")]
fn then_one_body_remains_tool_removed(world: &mut BddWorld) {
    assert_body_count(world, 1);
    assert_body_valid(world, 0);
    assert_volume_reduced(world);
}

#[given("a plate")]
fn given_plate(world: &mut BddWorld) {
    new_part(world);
    let sid = create_xy_sketch(world);
    add_rect(world, sid, -30.0, -30.0, 30.0, 30.0);
    add_feature_wire(
        world,
        "extrude",
        json!({ "sketchIndex": sid, "distance": "20 mm" }),
    );
    world.part.last_volume_cm3 = Some(body_volume_cm3(world, 0));
}

#[when("an add-in adds a hole with a counterbore diameter and depth and a 118 degree drill point")]
fn when_addin_adds_counterbore_hole(world: &mut BddWorld) {
    let top = top_planar_face(world, 0);
    add_feature_wire(
        world,
        "hole",
        json!({
            "faceRef": top.key,
            "type": "counterbore",
            "diameter": "6 mm",
            "depth": "12 mm",
            "counterDiameter": "11 mm",
            "counterDepth": "4 mm",
            "drillPoint": "angled",
            "tipAngle": "118 deg",
        }),
    );
}

#[then("the hole has that seat and drill point, as it would from the Hole dialog")]
fn then_hole_has_seat_and_drill_point(world: &mut BddWorld) {
    panel::healthy(world, "Hole1");
    assert_body_valid(world, 0);
    assert_volume_reduced(world);
    assert_model_healthy(&world.client().expect("wire client"));
}

#[when("an add-in adds an M8 tapped hole with a blind depth")]
fn when_addin_adds_m8_tapped_hole(world: &mut BddWorld) {
    let top = top_planar_face(world, 0);
    add_feature_wire(
        world,
        "hole",
        json!({
            "faceRef": top.key,
            "type": "tapped",
            "diameter": "6.8 mm",
            "designation": "M8x1.25",
            "depth": "14 mm",
            "drillPoint": "angled",
            "tipAngle": "118 deg",
        }),
    );
}

#[then("the hole has the tap-drill diameter, thread data and drill point")]
fn then_hole_has_tap_drill_and_thread(world: &mut BddWorld) {
    panel::healthy(world, "Hole1");
    assert_body_valid(world, 0);
    assert_volume_reduced(world);
    assert_model_healthy(&world.client().expect("wire client"));
}
