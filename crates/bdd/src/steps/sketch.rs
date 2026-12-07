// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D & 3D Sketch Cucumber steps using typed `oblikovati_api::client::Client`.

use crate::{input::InputChannelProvenance, world::BddWorld};
use cucumber::{then, when};
use oblikovati_api::wire::{AddConstraintArgs, AddSketchEntityArgs, CreateSketchArgs, SketchArgs};

#[when(expr = "I create a 2D sketch on the {word} plane")]
fn create_sketch(world: &mut BddWorld, plane: String) {
    world
        .record_input(
            format!("sketch.create({plane})"),
            InputChannelProvenance::PublicWireApi,
        )
        .expect("record provenance");
    let res = world
        .client()
        .expect("wire client")
        .sketch()
        .create(&CreateSketchArgs {
            plane,
            ..Default::default()
        })
        .expect("sketch.create should succeed");
    world.sketch.active_sketch_index = Some(res.sketch_index);
}

#[when(expr = "I draw a closed {float} by {float} mm rectangle in the active sketch")]
fn draw_closed_rectangle(world: &mut BddWorld, width: f64, height: f64) {
    let sid = world
        .sketch
        .active_sketch_index
        .expect("active sketch index");
    world
        .record_input(
            format!("sketch.addRectangle({width}x{height})"),
            InputChannelProvenance::PublicWireApi,
        )
        .expect("record provenance");
    let client = world.client().expect("wire client");
    let segments = [
        ([0.0, 0.0], [width, 0.0]),
        ([width, 0.0], [width, height]),
        ([width, height], [0.0, height]),
        ([0.0, height], [0.0, 0.0]),
    ];
    for (a, b) in segments {
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: sid,
                kind: "line".into(),
                points: Some(vec![Some(a.to_vec()), Some(b.to_vec())]),
                ..Default::default()
            })
            .expect("sketch.addEntity(line) should succeed");
    }
}

#[when(expr = "I add a {word} constraint on sketch entity {int}")]
fn add_single_entity_constraint(world: &mut BddWorld, kind: String, entity_id: u64) {
    let sid = world
        .sketch
        .active_sketch_index
        .expect("active sketch index");
    world
        .record_input(
            format!("constrain.add({kind})"),
            InputChannelProvenance::PublicWireApi,
        )
        .expect("record provenance");
    world
        .client()
        .expect("wire client")
        .constrain()
        .add(&AddConstraintArgs {
            sketch_index: sid,
            kind,
            entities: Some(vec![entity_id]),
            ..Default::default()
        })
        .expect("constrain.add should succeed");
}

#[then(expr = "the active sketch has at least {int} entities")]
fn assert_sketch_entity_count(world: &mut BddWorld, minimum: usize) {
    let sid = world
        .sketch
        .active_sketch_index
        .expect("active sketch index");
    let res = world
        .client()
        .expect("wire client")
        .sketch()
        .entities(&SketchArgs { sketch_index: sid })
        .expect("sketch.entities should succeed");
    let count = res.entities.unwrap_or_default().len();
    world.sketch.entity_count = count;
    assert!(
        count >= minimum,
        "expected at least {minimum} sketch entities, got {count}"
    );
}

#[then("the active sketch constraint status reports a non-negative DOF")]
fn assert_sketch_constraint_status(world: &mut BddWorld) {
    let sid = world
        .sketch
        .active_sketch_index
        .expect("active sketch index");
    let res = world
        .client()
        .expect("wire client")
        .sketch()
        .constraint_status(&SketchArgs { sketch_index: sid })
        .expect("sketch.constraintStatus should succeed");
    world.sketch.last_dof = Some(res.dof);
    world.sketch.last_status = Some(res.status.clone());
    assert!(res.dof >= 0, "expected non-negative DOF, got {}", res.dof);
    assert!(!res.status.is_empty(), "expected non-empty status string");
}
