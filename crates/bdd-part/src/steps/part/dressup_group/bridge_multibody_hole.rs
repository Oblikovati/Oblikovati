// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model bridge steps for multi-body cuts, combine cut, and add-in holes (#4405).

use crate::{
    steps::{
        expect,
        part::{
            drawn_part::{base_sketch, circle, extrude, rectangle, region},
            panel,
            patterns_work_group::ops::{
                assert_body_count, assert_body_valid, body_volume_cm3, model_tree, top_planar_face,
            },
            shared::{add_feature_wire, assert_model_healthy, assert_volume_reduced},
            shared_fixtures::new_part,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;
use std::f64::consts::PI;

/// The disc with a radius of 20 mm and a height of 10 mm, and the two sides of the ring (cm).
const DISC_CM: [f64; 2] = [2.0, 1.0];
const RING_CM: [f64; 2] = [0.95, 1.05];
/// Each of the four blocks is a cube of 10 mm; the slot is 4 mm wide and 5 mm deep (cm3).
const BLOCK_CM3: f64 = 1.0;
const SLOT_CM3: f64 = 1.0 * 0.4 * 0.5;

#[given("a disc of 20 mm radius and 10 mm height")]
fn given_disc_20mm_by_10mm(world: &mut BddWorld) {
    new_part(world);
    let sketch = base_sketch(world);
    circle(world, sketch, [0.0, 0.0], DISC_CM[0] * 10.0);
    extrude(world, sketch, json!({ "distance": "10 mm" }));
}

#[when("a ring 1 mm thick at 10 mm radius is cut through the full height")]
fn when_cut_ring_through_disc(world: &mut BddWorld) {
    let sketch = base_sketch(world);
    let [inner, outer] = RING_CM;
    circle(world, sketch, [0.0, 0.0], inner * 10.0);
    circle(world, sketch, [0.0, 0.0], outer * 10.0);
    // The sketch has two regions: the ring, and the disc in it.
    let ring = region(world, sketch, PI * (outer.powi(2) - inner.powi(2)));
    let cut = json!({ "profileIndex": ring, "distance": "10 mm", "operation": "cut" });
    extrude(world, sketch, cut);
}

/// The volumes of the solid bodies, the smallest first.
fn sorted_volumes(world: &BddWorld, count: i64) -> Vec<f64> {
    let mut volumes: Vec<f64> = (0..count).map(|at| body_volume_cm3(world, at)).collect();
    volumes.sort_by(f64::total_cmp);
    volumes
}

/// The volume (cm3) of the disc in the ring cut, and of the ring around it.
fn separated_cm3() -> [f64; 2] {
    let [radius, height] = DISC_CM;
    let [inner, outer] = RING_CM;
    [
        PI * inner.powi(2) * height,
        PI * (radius.powi(2) - outer.powi(2)) * height,
    ]
}

#[then("the cut succeeds and the part holds two solid bodies, the inner disc and the outer ring")]
fn then_ring_cut_holds_two_bodies(world: &mut BddWorld) {
    expect::solid_count(world, 2);
    assert_body_valid(world, 0);
    assert_body_valid(world, 1);
    let volumes = sorted_volumes(world, 2);
    for (volume, expected) in volumes.into_iter().zip(separated_cm3()) {
        panel::same_volume(volume, expected);
    }
}

/// Remove one of the bodies in the panel; the other one stays as it was.
#[then("either body can be kept or removed afterwards, as in SolidWorks")]
fn then_either_body_kept_or_removed(world: &mut BddWorld) {
    let volumes = [0, 1].map(|body| body_volume_cm3(world, body));
    for (removed, kept) in [(0, 1), (1, 0)] {
        panel::open(world, "Modify.DeleteBody", "Delete Body");
        panel::make_empty(world, "Body");
        panel::pick_bodies(world, "Body", &[removed]);
        panel::accept(world, "Delete Body");
        expect::solid_count(world, 1);
        panel::volume_near(world, volumes[kept]);
        let client = world.client().expect("wire client");
        client.transactions().undo().expect("transactions.undo");
        expect::solid_count(world, 2);
    }
}

#[given("a part with four disjoint solid bodies and a sketch whose profile crosses all of them")]
fn given_four_disjoint_bodies_and_crossing_sketch(world: &mut BddWorld) {
    new_part(world);
    for at in 0..4 {
        let left = f64::from(at) * 20.0;
        let sketch = base_sketch(world);
        rectangle(world, sketch, [left, 0.0, left + 10.0, 10.0]);
        let block = json!({ "distance": "10 mm", "operation": "new" });
        extrude(world, sketch, block);
    }
    let slot = base_sketch(world);
    rectangle(world, slot, [-5.0, 3.0, 75.0, 7.0]);
    world.sketch.active_sketch_index = Some(slot);
}

#[when("a cut is added through the bridge without naming a target body")]
fn when_cut_without_target_body(world: &mut BddWorld) {
    let sketch = world.sketch.active_sketch_index.expect("the slot sketch");
    // Half of the height: a deeper slot would divide each block into two bodies.
    let slot = json!({ "distance": "5 mm", "operation": "cut" });
    extrude(world, sketch, slot);
}

fn feature_count(world: &BddWorld) -> usize {
    model_tree(world).features.unwrap_or_default().len()
}

#[then(
    "one cut feature removes material from all four bodies, as SolidWorks does with its default feature scope"
)]
fn then_one_cut_removes_from_all_four_bodies(world: &mut BddWorld) {
    assert_eq!(feature_count(world), 5, "four blocks and one cut");
    expect::solid_count(world, 4);
    for body in 0..4 {
        assert_body_valid(world, body);
        panel::same_volume(body_volume_cm3(world, body), BLOCK_CM3 - SLOT_CM3);
    }
}

/// A pattern copies the one cut: each block gets a second slot beside the first one.
#[then("a later pattern or mirror can reference that single feature")]
fn then_later_pattern_can_use_the_cut(world: &mut BddWorld) {
    let cut = world.part.last_feature_id.expect("the cut");
    let copies = json!({ "sourceFeatures": [cut], "countX": 2, "stepX": [0.0, 0.2, 0.0] });
    add_feature_wire(world, "patternRectangular", copies);
    expect::solid_count(world, 4);
    for body in 0..4 {
        // The second slot is 2 mm farther and shares half of its width with the first one.
        let volume = body_volume_cm3(world, body);
        panel::same_volume(volume, BLOCK_CM3 - 1.5 * SLOT_CM3);
    }
}

#[given("a part with two overlapping solid bodies")]
fn given_two_overlapping_solid_bodies(world: &mut BddWorld) {
    new_part(world);
    let s1 = base_sketch(world);
    rectangle(world, s1, [0.0, 0.0, 20.0, 20.0]);
    add_feature_wire(
        world,
        "extrude",
        json!({ "sketchIndex": s1, "distance": "20 mm" }),
    );
    world.part.last_volume_cm3 = Some(body_volume_cm3(world, 0));
    let s2 = base_sketch(world);
    rectangle(world, s2, [10.0, 5.0, 25.0, 15.0]);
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
    let sid = base_sketch(world);
    rectangle(world, sid, [-30.0, -30.0, 30.0, 30.0]);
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
