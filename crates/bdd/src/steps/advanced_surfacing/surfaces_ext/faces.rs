// SPDX-License-Identifier: GPL-2.0-only
//! Counts and extents of the faces that a surfacing tool made (review of #4453).

use crate::{
    steps::advanced_surfacing::{
        assertions::live_bodies,
        audit::collections::body_box,
        geometry_probe::{
            Point3, SAME_POINT_CM, body_edges, distance, edge_degree, edge_spans, feature_body,
            nearest_on_face,
        },
        shared::add_named_feature,
    },
    world::BddWorld,
};
use oblikovati_api::wire::{BodyInfo, BodyPhysicalPropertiesArgs};
use serde_json::json;

/// Largest difference in cm between a measured extent and its value in a step (0.01 mm).
const EXTENT_CM: f64 = 1e-3;

/// Number of faces of the body that the feature `name` made.
///
/// # Example
/// `assert_eq!(face_count(world, "Fill1"), 5);`
pub(crate) fn face_count(world: &BddWorld, name: &str) -> usize {
    usize::try_from(feature_body(world, name).faces).expect("a face count")
}

/// Points of each edge of the body that the feature `name` made.
///
/// # Example
/// `let edges = edges_of(world, "Fill1");`
pub(crate) fn edges_of(world: &BddWorld, name: &str) -> Vec<Vec<Point3>> {
    body_edges(world, feature_body(world, name), 9)
}

/// One vertex of the feature `name` has `count` or more edges.
///
/// # Example
/// `assert_faces_meet(world, "Fill1", 5);`
pub(crate) fn assert_faces_meet(world: &BddWorld, name: &str, count: usize) {
    let edges = edges_of(world, name);
    let most = most_ends_in_one_place(&edges);
    assert!(
        most >= count,
        "{name:?}: expected {count} edges at one vertex, got {most}"
    );
}

fn most_ends_in_one_place(edges: &[Vec<Point3>]) -> usize {
    let ends: Vec<Point3> = edges.iter().flat_map(|e| [e[0], e[e.len() - 1]]).collect();
    let same = |at: &Point3| {
        ends.iter()
            .filter(|end| distance(**end, *at) <= SAME_POINT_CM)
            .count()
    };
    ends.iter().map(same).max().unwrap_or(0)
}

/// The feature `name` goes from `low` to `high` cm along the axis with the number `axis`.
///
/// # Example
/// `assert_extent(world, "Bevel1", 2, [0.0, 0.7]);`
pub(crate) fn assert_extent(world: &BddWorld, name: &str, axis: usize, [low, high]: [f64; 2]) {
    let read = body_box(world, name).map(|corner| corner[axis]);
    let miss = (read[0] - low).abs().max((read[1] - high).abs());
    assert!(
        miss <= EXTENT_CM,
        "{name:?}: expected {low} to {high} cm along axis {axis}, got {read:?}"
    );
}

/// Two or more edges of the feature `name` have this degree and this number of spans.
///
/// # Example
/// `assert_edge_shape(world, "BridgeFillet1", 5, 1);`
pub(crate) fn assert_edge_shape(world: &BddWorld, name: &str, degree: u64, spans: u64) {
    let shape = |index| {
        (
            edge_degree(world, name, index),
            edge_spans(world, name, index),
        )
    };
    let count = feature_body(world, name).edge_keys.map_or(0, |k| k.len());
    let shapes: Vec<(u64, u64)> = (0..count).map(shape).collect();
    let fits = shapes
        .iter()
        .filter(|shape| **shape == (degree, spans))
        .count();
    assert!(
        fits >= 2,
        "{name:?}: expected degree {degree} with {spans} spans, got {shapes:?}"
    );
}

/// The one body of the model, when a tool must have replaced all others.
///
/// # Example
/// `let shell = only_body(world);`
pub(crate) fn only_body(world: &BddWorld) -> BodyInfo {
    let mut bodies = live_bodies(world);
    assert_eq!(bodies.len(), 1, "expected one body, got {bodies:?}");
    bodies.remove(0)
}

/// Volume in cm³ of a closed body.
///
/// # Example
/// `let volume = volume_of(world, &only_body(world));`
pub(crate) fn volume_of(world: &BddWorld, body: &BodyInfo) -> f64 {
    let args = BodyPhysicalPropertiesArgs {
        body_index: body.index,
        accuracy: "high".into(),
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let read = client.body().physical_properties(&args);
    let read = read.unwrap_or_else(|e| panic!("body.physicalProperties({args:?}): {e}"));
    read.volume_mm3 / 1000.0
}

/// Each of `places` is on a face of the model.
///
/// # Example
/// `assert_on_model(world, &[[5.0, 9.85, 9.85]]);`
pub(crate) fn assert_on_model(world: &BddWorld, places: &[Point3]) {
    let bodies = live_bodies(world);
    for at in places {
        let gaps = bodies.iter().flat_map(|body| {
            let faces = body.face_keys.as_deref().unwrap_or_default().iter();
            faces.map(|face| distance(nearest_on_face(world, &body.key, face, *at).0, *at))
        });
        let gap = gaps.fold(f64::INFINITY, f64::min);
        assert!(
            gap <= EXTENT_CM,
            "{at:?} cm is {gap} cm from the nearest face"
        );
    }
}

/// Add six flat surfaces around the cube with its lowest corner at `low` and sides of `side` cm.
/// They have the names `{name}0` to `{name}5`.
///
/// # Example
/// `add_cube_faces(world, "BoxFace", [0.0; 3], 10.0);`
pub(crate) fn add_cube_faces(world: &mut BddWorld, name: &str, low: Point3, side: f64) {
    for index in 0..6 {
        add_box_face(world, name, [low, [side; 3]], index);
    }
}

/// Add face `index` of the box `[low, size]` as the surface with the name `name` and the index.
///
/// # Example
/// `add_box_face(world, "Side", [[0.0; 3], [1.0, 2.0, 3.0]], 5);`
pub(crate) fn add_box_face(world: &mut BddWorld, name: &str, sides: [Point3; 2], index: usize) {
    let args = json!({ "uCurves": box_face(sides, index) });
    add_named_feature(world, "networkSurface", args, &format!("{name}{index}"));
}

/// Three lines of three points on face `index` of a box: two faces for each axis.
fn box_face([low, size]: [Point3; 2], index: usize) -> [[Point3; 3]; 3] {
    let (axis, is_far) = (index / 2, index % 2 == 1);
    let steps = [0.0, 0.5, 1.0];
    steps.map(|v| {
        steps.map(|u| {
            let mut at = low;
            at[axis] += if is_far { size[axis] } else { 0.0 };
            at[(axis + 1) % 3] += u * size[(axis + 1) % 3];
            at[(axis + 2) % 3] += v * size[(axis + 2) % 3];
            at
        })
    })
}

/// Add a closed cube as one body with the name `name`, stitched from six flat surfaces.
///
/// # Example
/// `add_cube(world, "ShellA", [0.0; 3], 10.0);`
pub(crate) fn add_cube(world: &mut BddWorld, name: &str, low: Point3, side: f64) {
    add_box(world, name, [low, [side; 3]]);
}

/// Add a closed box as one body with the name `name`, from its lowest corner and its size in cm.
///
/// # Example
/// `add_box(world, "Shell", [[0.0; 3], [1.0, 2.0, 3.0]]);`
pub(crate) fn add_box(world: &mut BddWorld, name: &str, sides: [Point3; 2]) {
    let part = format!("{name}Face");
    for index in 0..6 {
        add_box_face(world, &part, sides, index);
    }
    let names: Vec<String> = (0..6).map(|index| format!("{part}{index}")).collect();
    let keys = names.iter().map(|name| feature_body(world, name).key);
    let args = json!({
        "surfaces": keys.collect::<Vec<_>>(), "tolerance": "0.01 mm", "maintainAsSurface": false
    });
    add_named_feature(world, "stitch", args, name);
    assert!(
        feature_body(world, name).solid,
        "{name:?}: expected a closed body"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_vertex_with_the_most_edges_is_found() {
        let spoke = |x: f64, y: f64| vec![[0.0; 3], [x, y, 0.0]];
        let edges = [spoke(1.0, 0.0), spoke(0.0, 1.0), spoke(-1.0, 0.0)];
        assert_eq!(most_ends_in_one_place(&edges), 3);
        assert_eq!(most_ends_in_one_place(&[]), 0);
    }

    #[test]
    fn the_six_faces_enclose_the_cube() {
        let faces = [0, 1, 2, 3, 4, 5].map(|index| box_face([[1.0; 3], [2.0; 3]], index));
        let middles = faces.map(|face| face[1][1]);
        assert_eq!(middles[0], [1.0, 2.0, 2.0]);
        assert_eq!(middles[5], [2.0, 2.0, 3.0]);
    }

    #[test]
    fn a_box_has_a_size_along_each_axis() {
        let top = box_face([[0.0; 3], [1.0, 2.0, 3.0]], 5);
        assert_eq!(top[2][2], [1.0, 2.0, 3.0]);
        assert_eq!(top[0][0], [0.0, 0.0, 3.0]);
    }
}
