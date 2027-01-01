// SPDX-License-Identifier: GPL-2.0-only
//! A blend curve from an arc of a 2D sketch to an edge of a surface follows the arc (#4405).

use crate::{
    steps::advanced_surfacing::{
        audit::{checks::bend_at, collections::add_flat_patch},
        geometry_probe::{Point3, distance, dot, edge_key, edge_samples},
        shared::{add_named_feature, ensure_part_doc},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{
    AddConstraintArgs, AddDimensionArgs, AddSketchEntityArgs, CreateSketchArgs, DriveDimensionArgs,
};
use serde_json::json;

const PATCH: &str = "EdgeSrf1";
const BLEND: &str = "Blend Curve1";
/// Radius in cm of the arc around the origin, before and after the change.
const RADII: [f64; 2] = [2.0, 3.0];
/// The edge of the patch goes from this corner along -X.
const CORNER: Point3 = [-6.0, 6.0, 0.0];
const SAME_CM: f64 = 1e-4; // tol:display
/// Largest sine of the angle between two tangents (0.01 degrees).
const SAME_DIRECTION: f64 = 1.7e-4;
/// Largest difference in 1/cm between two equal curvatures.
const SAME_CURVATURE: f64 = 1e-3;

fn add_dimensioned_arc(world: &BddWorld) {
    let client = world.client().expect("wire client");
    let plane = CreateSketchArgs {
        plane: "xy".into(),
        ..Default::default()
    };
    let sketch = client.sketch().create(&plane).expect("sketch.create");
    let radius = RADII[0];
    let places = [[0.0, 0.0], [radius, 0.0], [0.0, radius]];
    let arc = AddSketchEntityArgs {
        sketch_index: sketch.sketch_index,
        kind: "arc".into(),
        points: Some(places.map(|at| Some(at.to_vec())).to_vec()),
        ccw: true,
        ..Default::default()
    };
    let arc = client.sketch().add_entity(&arc).expect("sketch.addEntity");
    let centre = arc.point_i_ds.expect("the points of the arc")[0];
    hold_centre(world, sketch.sketch_index, centre);
    let size = AddDimensionArgs {
        sketch_index: sketch.sketch_index,
        kind: "radius".into(),
        entities: Some(vec![arc.entity_id]),
        expression: format!("{radius} cm"),
        ..Default::default()
    };
    client.dimension().add(&size).expect("sketch.addDimension");
}

fn hold_centre(world: &BddWorld, sketch: i64, centre: u64) {
    let fixed = AddConstraintArgs {
        sketch_index: sketch,
        kind: "ground".into(),
        entities: Some(vec![centre]),
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let held = client.constrain().add(&fixed);
    held.unwrap_or_else(|cause| panic!("sketch.addConstraint({fixed:?}): {cause}"));
}

#[given("a finished 2D sketch containing a dimensioned arc and a surface body edge")]
fn given_arc_and_edge(world: &mut BddWorld) {
    ensure_part_doc(world);
    add_dimensioned_arc(world);
    add_flat_patch(world, PATCH, [-10.0, -6.0], [6.0, 10.0]);
}

/// The reference of the lower edge of the patch, and its end at the corner.
fn lower_edge(world: &BddWorld) -> (String, &'static str) {
    for index in 0..4 {
        let ends = edge_samples(world, PATCH, index, 2);
        if ends.iter().all(|at| (at[1] - CORNER[1]).abs() <= SAME_CM) {
            let is_start = distance(ends[0], CORNER) <= SAME_CM;
            let end = if is_start { "start" } else { "end" };
            return (edge_key(world, PATCH, index), end);
        }
    }
    panic!("{PATCH}: expected an edge at y = {} cm", CORNER[1])
}

#[when(
    "I create a 3D Blend Curve snapping end 1 to the 2D sketch arc with G2 Curvature and end 2 to the surface edge with G2 Curvature"
)]
fn when_blend_arc_and_edge(world: &mut BddWorld) {
    let (edge, end) = lower_edge(world);
    let args = json!({
        "curveA": { "sketchIndex": 0, "entityId": 0 },
        "curveB": { "referenceKey": edge },
        "atA": "end",
        "atB": end,
        "continuityA": "g2",
        "continuityB": "g2"
    });
    add_named_feature(world, "blendCurve", args, BLEND);
}

/// The first end is on the circle with its tangent and curvature, and the second end is at the
/// corner with the direction of the straight edge.
fn assert_ends_g2(world: &BddWorld, radius: f64) {
    let ends = edge_samples(world, BLEND, 0, 2);
    let [(along_arc, arc_bend), (along_edge, edge_bend)] =
        [false, true].map(|at_end| bend_at(world, BLEND, at_end));
    let reach = distance(ends[0], [0.0; 3]);
    assert!(
        (reach - radius).abs() <= SAME_CM,
        "starts {reach} cm from the centre"
    );
    let slope = dot(along_arc, ends[0]) / reach;
    assert!(
        slope.abs() <= SAME_DIRECTION,
        "the arc is not tangent: {slope}"
    );
    let bend = arc_bend.abs() - 1.0 / radius;
    assert!(
        bend.abs() <= SAME_CURVATURE,
        "curvature at the arc: {arc_bend} per cm"
    );
    assert!(
        distance(ends[1], CORNER) <= SAME_CM,
        "ends at {:?} cm",
        ends[1]
    );
    let side = along_edge[1].hypot(along_edge[2]);
    assert!(
        side <= SAME_DIRECTION,
        "direction at the edge: {along_edge:?}"
    );
    assert!(
        edge_bend.abs() <= SAME_CURVATURE,
        "curvature at the edge: {edge_bend} per cm"
    );
    assert_bends_to_centre(world, ends[0]);
}

/// The curvature has no sign, thus the next place of the curve tells its side: it is nearer to
/// the centre than the tangent line.
fn assert_bends_to_centre(world: &BddWorld, start: Point3) {
    let next = edge_samples(world, BLEND, 0, 101)[1];
    let inward = dot(next, start) - dot(start, start);
    assert!(
        inward < 0.0,
        "the curve bends away from the centre: {next:?} cm"
    );
}

#[then("the Blend Curve satisfies G2 continuity at both ends within Class-A tolerance")]
fn then_ends_are_g2(world: &mut BddWorld) {
    assert_ends_g2(world, RADII[0]);
}

#[when("I change the 2D sketch arc radius dimension")]
fn when_change_radius(world: &mut BddWorld) {
    let change = DriveDimensionArgs {
        sketch_index: 0,
        dimension_index: 0,
        expression: format!("{} cm", RADII[1]),
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let changed = client.dimension().edit(&change);
    changed.unwrap_or_else(|cause| panic!("sketch.driveDimension({change:?}): {cause}"));
}

#[then("the 3D Blend Curve recomputes while maintaining G2 continuity at both ends")]
fn then_ends_stay_g2(world: &mut BddWorld) {
    assert_ends_g2(world, RADII[1]);
}
