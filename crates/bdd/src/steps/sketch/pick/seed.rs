// SPDX-License-Identifier: GPL-2.0-only
//! The sketch curves that the steps "the user creates ..." of the viewport suite name (#4401).

use super::super::shared::{ensure_active_sketch, seed_line};
use crate::{mm_point, world::BddWorld};
use oblikovati_api::wire::{AddDimensionArgs, AddSketchEntityArgs, SketchRectangleArgs};

/// A rectangle of 40 mm by 30 mm from the origin, with its two size dimensions.
///
/// # Example
/// `pick::seed_rectangle(world)`
pub(in crate::steps::sketch) fn seed_rectangle(world: &mut BddWorld) {
    let sketch_index = ensure_active_sketch(world);
    let size = SketchRectangleArgs {
        sketch_index,
        width: "40 mm".into(),
        height: "30 mm".into(),
    };
    let client = world.client().expect("wire client");
    client.sketch().rectangle(&size).expect("sketch.rectangle");
}

/// The rectangle, and a horizontal line that crosses its two vertical sides.
///
/// # Example
/// `pick::seed_crossed_rectangle(world)`
pub(in crate::steps::sketch) fn seed_crossed_rectangle(world: &mut BddWorld) {
    seed_rectangle(world);
    seed_line(world, [-20.0, 12.0], [60.0, 12.0]);
}

/// The rectangle, and a circle that does not touch it.
///
/// # Example
/// `pick::seed_rectangle_and_circle(world)`
pub(in crate::steps::sketch) fn seed_rectangle_and_circle(world: &mut BddWorld) {
    seed_rectangle(world);
    let circle = AddSketchEntityArgs {
        kind: "circle".into(),
        points: Some(vec![mm_point([70.0, 15.0])]),
        radius: "10 mm".into(),
        ..Default::default()
    };
    add(world, circle);
}

/// A separate line.
///
/// # Example
/// `pick::seed_separate_line(world)`
pub(in crate::steps::sketch) fn seed_separate_line(world: &mut BddWorld) {
    seed_line(world, [-20.0, 5.0], [20.0, 5.0]);
}

/// An arc with a radius of 20 mm, and its radius dimension.
///
/// # Example
/// `pick::seed_dimensioned_arc(world)`
pub(in crate::steps::sketch) fn seed_dimensioned_arc(world: &mut BddWorld) {
    let places = [[0.0, 0.0], [20.0, 0.0], [0.0, 20.0]];
    let arc = AddSketchEntityArgs {
        kind: "arc".into(),
        points: Some(places.map(mm_point).to_vec()),
        ccw: true,
        ..Default::default()
    };
    let arc = add(world, arc);
    let radius = AddDimensionArgs {
        sketch_index: ensure_active_sketch(world),
        kind: "radius".into(),
        entities: Some(vec![arc]),
        expression: "20 mm".into(),
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    client
        .dimension()
        .add(&radius)
        .expect("dimension.add(radius)");
}

fn add(world: &mut BddWorld, shape: AddSketchEntityArgs) -> u64 {
    let sketch_index = ensure_active_sketch(world);
    let args = AddSketchEntityArgs {
        sketch_index,
        ..shape
    };
    let client = world.client().expect("wire client");
    let added = client.sketch().add_entity(&args);
    added.expect("sketch.addEntity").entity_id
}
