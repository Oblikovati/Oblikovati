// SPDX-License-Identifier: GPL-2.0-only
//! The sketch curves that the steps "the user creates ..." of the viewport suite name (#4401).

use super::super::{
    shared::{ensure_active_sketch, seed_line},
    shared_asserts::{active_sketch_entities, entity_points_cm},
};
use crate::{mm_point, world::BddWorld};
use oblikovati_api::wire::{
    AddConstraintArgs, AddDimensionArgs, AddSketchEntityArgs, SketchEntityInfo, SketchRectangleArgs,
};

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

/// The rectangle with a Parallel relation between the two sides of each pair.
///
/// # Example
/// `pick::seed_parallel_rectangle(world)`
pub(in crate::steps::sketch) fn seed_parallel_rectangle(world: &mut BddWorld) {
    seed_rectangle(world);
    let lines = active_sketch_entities(world).into_iter();
    let lines: Vec<_> = lines.filter(|row| row.kind == "line").collect();
    let is_level = |row: &SketchEntityInfo| {
        let ends = entity_points_cm(row);
        (ends[0][1] - ends[1][1]).abs() < 1e-6
    };
    let (level, upright): (Vec<_>, Vec<_>) = lines.iter().partition(|row| is_level(row));
    for pair in [level, upright] {
        relate(world, "parallel", pair.iter().map(|row| row.id).collect());
    }
}

/// An ellipse of 40 mm by 20 mm around the origin, with a Horizontal relation on its long axis.
///
/// # Example
/// `pick::seed_level_ellipse(world)`
pub(in crate::steps::sketch) fn seed_level_ellipse(world: &mut BddWorld) {
    let ellipse = AddSketchEntityArgs {
        kind: "ellipse".into(),
        points: Some(vec![mm_point([0.0, 0.0])]),
        axis: Some(vec![1.0, 0.0]),
        major_radius: "20 mm".into(),
        minor_radius: "10 mm".into(),
        ..Default::default()
    };
    let ellipse = add(world, ellipse);
    relate(world, "horizontal", vec![ellipse]);
}

fn relate(world: &mut BddWorld, kind: &str, entities: Vec<u64>) {
    let relation = AddConstraintArgs {
        sketch_index: ensure_active_sketch(world),
        kind: kind.into(),
        entities: Some(entities),
        ..Default::default()
    };
    let added = world
        .client()
        .expect("wire client")
        .constrain()
        .add(&relation);
    added.unwrap_or_else(|cause| panic!("constrain.add({kind}): {cause}"));
}

/// A circle on the right of the other shapes.
///
/// # Example
/// `pick::seed_circle(world)`
pub(in crate::steps::sketch) fn seed_circle(world: &mut BddWorld) {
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
    seed_dimensioned_arc_at(world, [0.0, 0.0]);
}

/// The end of an arc of 70 degrees. The leader touches the arc at 45 degrees, thus the middle of the
/// arc is a place of the arc only.
const ARC_END_MM: [f64; 2] = [6.840_403, 18.793_852];

/// The dimensioned arc with its center at `center`, in millimetres.
///
/// # Example
/// `pick::seed_dimensioned_arc_at(world, [70.0, 0.0])`
pub(in crate::steps::sketch) fn seed_dimensioned_arc_at(world: &mut BddWorld, center: [f64; 2]) {
    let [x, y] = center;
    let places = [
        [x, y],
        [x + 20.0, y],
        [x + ARC_END_MM[0], y + ARC_END_MM[1]],
    ];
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
