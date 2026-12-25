// SPDX-License-Identifier: GPL-2.0-only
//! Blocks with pockets, made through the API as the input of a scenario (#4432).

use crate::{
    mm_point,
    steps::part::{shared::add_feature_wire, shared_fixtures::new_part},
    world::BddWorld,
};
use oblikovati_api::wire::{AddSketchEntityArgs, CreateSketchArgs};
use serde_json::json;
use std::f64::consts::PI;

/// The height of the top face above the XY plane (cm).
pub(super) const TOP: f64 = 1.0;

/// A part of a closed profile, in millimeters.
#[derive(Clone, Copy)]
pub(super) enum Side {
    Line([f64; 2], [f64; 2]),
    /// The center, the start, and the end; the direction is counterclockwise.
    Arc([f64; 2], [f64; 2], [f64; 2]),
}

pub(super) fn rectangle([left, low]: [f64; 2], [right, high]: [f64; 2]) -> Vec<Side> {
    let corners = [[left, low], [right, low], [right, high], [left, high]];
    (0..4)
        .map(|i| Side::Line(corners[i], corners[(i + 1) % 4]))
        .collect()
}

/// A rectangle about the origin with a round corner of `radius`: eight sides.
pub(super) fn rounded_rectangle([width, height]: [f64; 2], radius: f64) -> Vec<Side> {
    let (x, y) = (width / 2.0, height / 2.0);
    let (a, b) = (x - radius, y - radius);
    vec![
        Side::Line([-a, -y], [a, -y]),
        Side::Arc([a, -b], [a, -y], [x, -b]),
        Side::Line([x, -b], [x, b]),
        Side::Arc([a, b], [x, b], [a, y]),
        Side::Line([a, y], [-a, y]),
        Side::Arc([-a, b], [-a, y], [-x, b]),
        Side::Line([-x, b], [-x, -b]),
        Side::Arc([-a, -b], [-x, -b], [-a, -y]),
    ]
}

/// A new part with a block about the origin; its top face is 10 mm above the XY plane.
pub(super) fn block(world: &mut BddWorld, [width, height]: [f64; 2]) {
    new_part(world);
    let (x, y) = (width / 2.0, height / 2.0);
    let sketch = profile(world, &rectangle([-x, -y], [x, y]));
    let args = json!({ "sketchIndex": sketch, "distance": "20 mm", "direction": "symmetric" });
    add_feature_wire(world, "extrude", args);
}

/// Cut a pocket from the top face down to the XY plane.
pub(super) fn cut(world: &mut BddWorld, sides: &[Side]) {
    cut_along(world, sides, ["10 mm", "positive"]);
}

/// Cut a pocket through the block. A fillet of its rim needs a wall that is higher than the
/// radius, because the kernel cannot round a wall that disappears fully (#4432).
pub(super) fn cut_through(world: &mut BddWorld, sides: &[Side]) {
    cut_along(world, sides, ["20 mm", "symmetric"]);
}

fn cut_along(world: &mut BddWorld, sides: &[Side], [distance, direction]: [&str; 2]) {
    let sketch = profile(world, sides);
    let args = json!({
        "sketchIndex": sketch,
        "distance": distance,
        "direction": direction,
        "operation": "cut",
    });
    add_feature_wire(world, "extrude", args);
}

/// The volume (cm3) that a fillet removes from the rim of a pocket: the corner between the two
/// faces goes along the straight sides, and it turns outside of the round ones (theorem of
/// Pappus). `turn` is the radius of the round sides, which make one full turn.
pub(super) fn rim_volume(fillet: f64, straight: f64, turn: f64) -> f64 {
    let area = (1.0 - PI / 4.0) * fillet * fillet;
    let outside = fillet * (10.0 - 3.0 * PI) / (3.0 * (4.0 - PI));
    area * (straight + 2.0 * PI * (turn + outside))
}

fn profile(world: &BddWorld, sides: &[Side]) -> i64 {
    let client = world.client().expect("wire client");
    let plane = CreateSketchArgs {
        plane: "xy".into(),
        ..Default::default()
    };
    let sketch = client.sketch().create(&plane).expect("sketch.create");
    let sketch_index = sketch.sketch_index;
    // A line takes the points that are at its ends, but an arc makes its own points. Thus the
    // arcs come first, and the profile is closed.
    let is_arc = |side: &&Side| matches!(side, Side::Arc(..));
    let (arcs, lines): (Vec<&Side>, Vec<&Side>) = sides.iter().partition(is_arc);
    for side in arcs.into_iter().chain(lines) {
        let (kind, points) = match *side {
            Side::Line(start, end) => ("line", vec![start, end]),
            Side::Arc(center, start, end) => ("arc", vec![center, start, end]),
        };
        let args = AddSketchEntityArgs {
            sketch_index,
            kind: kind.into(),
            points: Some(points.into_iter().map(mm_point).collect()),
            ccw: true,
            ..Default::default()
        };
        client.sketch().add_entity(&args).expect("sketch.addEntity");
    }
    sketch_index
}
