// SPDX-License-Identifier: GPL-2.0-only
//! Reads evaluated curve and surface geometry from the live process, so that a step can compare
//! the result of an operation with the geometry that its text describes (#4405).

use super::shared::list_model_features;
use crate::world::BddWorld;
use oblikovati_api::{
    json::{EmptyObject, JsonValue},
    wire::{
        BodyEdgeEvaluateArgs, BodyEdgeEvaluateResult, BodyInfo, EDGE_EVAL_CLOSEST_POINT,
        EDGE_EVAL_POINT, EditFeatureArgs, FACE_EVAL_CLOSEST_POINT, FACE_EVAL_NORMAL_AT_PARAM,
        FACE_EVAL_POINT_AT_PARAM, FaceEvaluateArgs, FaceEvaluateResult, ScalarEdit,
    },
};
use serde_json::Value;

/// A model point or vector in database units (cm).
pub(crate) type Point3 = [f64; 3];

/// Largest distance, in cm, between two points that are the same point (0.001 mm).
pub(crate) const SAME_POINT_CM: f64 = 1e-4;

/// Identity of the feature `name` in the live `model.tree`.
///
/// # Example
/// `let id = feature_id(world, "AssocC1");`
pub(crate) fn feature_id(world: &BddWorld, name: &str) -> u64 {
    let features = list_model_features(world);
    features
        .iter()
        .rev()
        .find(|f| f.name == name)
        .unwrap_or_else(|| panic!("expected feature {name:?} in model.tree, got {features:?}"))
        .id
}

/// The one evaluated body that the feature `name` made.
///
/// # Example
/// `let body = feature_body(world, "AssocSurface");`
pub(crate) fn feature_body(world: &BddWorld, name: &str) -> BodyInfo {
    let id = feature_id(world, name);
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject::default())
        .expect("body.list")
        .bodies
        .unwrap_or_default();
    let owners: Vec<_> = bodies.iter().map(|b| b.feature_name.clone()).collect();
    bodies
        .into_iter()
        .find(|b| b.feature_id == id)
        .unwrap_or_else(|| panic!("expected a body of feature {name:?}, got bodies of {owners:?}"))
}

/// Reference key of edge `index` of the body that the feature `name` made.
///
/// # Example
/// `let key = edge_key(world, "Panel1", 0);`
pub(crate) fn edge_key(world: &BddWorld, name: &str, index: usize) -> String {
    let keys = feature_body(world, name).edge_keys.unwrap_or_default();
    keys.get(index)
        .unwrap_or_else(|| panic!("edge {index} of {name:?}: expected below {}", keys.len()))
        .clone()
}

/// Reference key of the first face of the body that the feature `name` made.
///
/// # Example
/// `let key = face_key(world, "Panel1");`
pub(crate) fn face_key(world: &BddWorld, name: &str) -> String {
    let keys = feature_body(world, name).face_keys.unwrap_or_default();
    keys.first()
        .unwrap_or_else(|| panic!("expected a face on the body of {name:?}"))
        .clone()
}

/// Evaluate edge `index` of the feature `name` with `body.edgeEvaluate`.
///
/// # Example
/// `let bend = eval_edge(world, "Fillet1", 0, EDGE_EVAL_CURVATURE, vec![0.0, 1.0]);`
pub(crate) fn eval_edge(
    world: &BddWorld,
    name: &str,
    index: usize,
    mode: &str,
    inputs: Vec<f64>,
) -> BodyEdgeEvaluateResult {
    world
        .client()
        .expect("wire client")
        .body()
        .edge_evaluate(&BodyEdgeEvaluateArgs {
            body_key: feature_body(world, name).key,
            edge_key: edge_key(world, name, index),
            mode: mode.into(),
            inputs: Some(inputs),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("body.edgeEvaluate({name:?}, {index}, {mode:?}): {e}"))
}

/// Points of edge `index` of the feature `name` at `count` equal steps of its parameter range.
///
/// # Example
/// `let samples = edge_samples(world, "Stroke1", 0, 11);`
pub(crate) fn edge_samples(
    world: &BddWorld,
    name: &str,
    index: usize,
    count: usize,
) -> Vec<Point3> {
    assert!(count >= 2, "sample count {count}: expected at least 2");
    let [start, end] = eval_edge(world, name, index, EDGE_EVAL_POINT, Vec::new()).param_range;
    let step = (end - start) / (count - 1) as f64;
    let params = (0..count).map(|i| start + step * i as f64).collect();
    points(eval_edge(world, name, index, EDGE_EVAL_POINT, params).points)
}

/// Places on a curve that are nearest to a list of target points.
pub(crate) struct NearestOnEdge {
    /// Curve parameters, scaled to 0..1.
    pub(crate) params: Vec<f64>,
    /// Distance in cm from each target to the curve.
    pub(crate) distances: Vec<f64>,
}

/// Places on edge `index` of the feature `name` that are nearest to `targets`.
///
/// # Example
/// `let hit = nearest_on_edge(world, "Blend1", 0, &picked);`
pub(crate) fn nearest_on_edge(
    world: &BddWorld,
    name: &str,
    index: usize,
    targets: &[Point3],
) -> NearestOnEdge {
    let hit = eval_edge(
        world,
        name,
        index,
        EDGE_EVAL_CLOSEST_POINT,
        targets.concat(),
    );
    let [start, end] = hit.param_range;
    let params = hit.params.unwrap_or_default();
    NearestOnEdge {
        params: params.iter().map(|p| (p - start) / (end - start)).collect(),
        distances: gaps(&points(hit.points), targets),
    }
}

fn eval_face(world: &BddWorld, name: &str, mode: &str, inputs: Vec<f64>) -> FaceEvaluateResult {
    world
        .client()
        .expect("wire client")
        .body()
        .face_evaluate(&FaceEvaluateArgs {
            body_index: 0,
            body_key: feature_body(world, name).key,
            face_key: face_key(world, name),
            mode: mode.into(),
            inputs: Some(inputs),
        })
        .unwrap_or_else(|e| panic!("body.faceEvaluate({name:?}, {mode:?}): {e}"))
}

/// Point and unit normal of the first face of the feature `name` at `uv`.
///
/// # Example
/// `let (point, normal) = surface_at(world, "Panel1", [0.5, 0.5]);`
pub(crate) fn surface_at(world: &BddWorld, name: &str, uv: [f64; 2]) -> (Point3, Point3) {
    let at = eval_face(world, name, FACE_EVAL_POINT_AT_PARAM, uv.to_vec());
    let normal = eval_face(world, name, FACE_EVAL_NORMAL_AT_PARAM, uv.to_vec());
    (points(at.points)[0], points(normal.normals)[0])
}

/// Largest distance from `targets` to the first face of the feature `name`, and the unit normals
/// of the face at the nearest places.
///
/// # Example
/// `let (gap, normals) = nearest_on_surface(world, "Panel1", &boundary);`
pub(crate) fn nearest_on_surface(
    world: &BddWorld,
    name: &str,
    targets: &[Point3],
) -> (f64, Vec<Point3>) {
    let hit = eval_face(world, name, FACE_EVAL_CLOSEST_POINT, targets.concat());
    let uvs = hit.u_vs.unwrap_or_default();
    let normals = eval_face(world, name, FACE_EVAL_NORMAL_AT_PARAM, uvs).normals;
    (
        largest(&gaps(&points(hit.points), targets)),
        points(normals),
    )
}

/// Set scalar 0 of the feature `name` through `features.edit`.
///
/// # Example
/// `edit_first_scalar(world, "AssocC1", "10 mm");`
pub(crate) fn edit_first_scalar(world: &BddWorld, name: &str, value: &str) {
    let scalars = vec![ScalarEdit {
        index: 0,
        value: value.into(),
    }];
    edit_feature(
        world,
        &EditFeatureArgs {
            id: feature_id(world, name),
            scalars: Some(scalars),
            ..Default::default()
        },
    );
}

/// Replace arguments of the feature `name` through `features.edit`.
///
/// # Example
/// `edit_arguments(world, "Line1", &json!({"points": [[0, 0, 0], [2, 0, 0]]}));`
pub(crate) fn edit_arguments(world: &BddWorld, name: &str, args: &Value) {
    let args = JsonValue::parse(&args.to_string()).expect("valid feature args JSON");
    edit_feature(
        world,
        &EditFeatureArgs {
            id: feature_id(world, name),
            args,
            ..Default::default()
        },
    );
}

fn edit_feature(world: &BddWorld, args: &EditFeatureArgs) {
    world
        .client()
        .expect("wire client")
        .features()
        .edit(args)
        .unwrap_or_else(|e| panic!("features.edit({args:?}): {e}"));
}

/// Split a flat list of coordinates from the wire into points.
fn points(flat: Option<Vec<f64>>) -> Vec<Point3> {
    let flat = flat.unwrap_or_default();
    let (triples, rest) = flat.as_chunks::<3>();
    assert!(
        !triples.is_empty() && rest.is_empty(),
        "{} coordinates: expected one or more groups of three",
        flat.len()
    );
    triples.to_vec()
}

/// Vector from `b` to `a`.
pub(crate) fn minus(a: Point3, b: Point3) -> Point3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// Dot product of two vectors.
pub(crate) fn dot(a: Point3, b: Point3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Distance between two points.
pub(crate) fn distance(a: Point3, b: Point3) -> f64 {
    dot(minus(a, b), minus(a, b)).sqrt()
}

/// Distance between the points of two lists that have the same order.
pub(crate) fn gaps(a: &[Point3], b: &[Point3]) -> Vec<f64> {
    assert_eq!(a.len(), b.len(), "expected two point lists of one length");
    a.iter().zip(b).map(|(p, q)| distance(*p, *q)).collect()
}

/// Largest value of a list of distances.
pub(crate) fn largest(distances: &[f64]) -> f64 {
    distances.iter().copied().fold(0.0, f64::max)
}

/// Point at `t` of the single-span cubic with the control vertices `cvs`.
///
/// # Example
/// `let middle = cubic_point(&cvs, 0.5);`
pub(crate) fn cubic_point(cvs: &[Point3; 4], t: f64) -> Point3 {
    let s = 1.0 - t;
    let weights = [s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t];
    std::array::from_fn(|axis| weights.iter().zip(cvs).map(|(w, cv)| w * cv[axis]).sum())
}

/// Length of the polyline through `picked` up to each point, divided by the full length.
///
/// # Example
/// `assert_eq!(chord_params(&[[0.0; 3], [1.0, 0.0, 0.0]]), [0.0, 1.0]);`
pub(crate) fn chord_params(picked: &[Point3]) -> Vec<f64> {
    let mut lengths = vec![0.0];
    for pair in picked.windows(2) {
        lengths.push(lengths[lengths.len() - 1] + distance(pair[0], pair[1]));
    }
    let full = lengths[lengths.len() - 1];
    lengths.iter().map(|length| length / full).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cubic_starts_and_ends_on_its_outer_cvs() {
        let cvs = [[0.0; 3], [1.0, 2.0, 0.0], [2.0, 2.0, 0.0], [3.0, 0.0, 6.0]];
        assert_eq!(cubic_point(&cvs, 0.0), cvs[0]);
        assert_eq!(cubic_point(&cvs, 1.0), cvs[3]);
        assert!(distance(cubic_point(&cvs, 0.5), [1.5, 1.5, 0.75]) < 1e-12);
    }

    #[test]
    fn chord_params_follow_the_uneven_distances() {
        let picked = [[0.0; 3], [3.0, 4.0, 0.0], [3.0, 4.0, 15.0]];
        assert_eq!(chord_params(&picked), [0.0, 0.25, 1.0]);
    }

    #[test]
    fn the_largest_gap_is_the_worst_pair() {
        let (a, b) = ([[0.0; 3], [1.0; 3]], [[0.0; 3], [1.0, 1.0, 3.0]]);
        assert_eq!(largest(&gaps(&a, &b)), 2.0);
    }

    #[test]
    #[should_panic(expected = "4 coordinates")]
    fn a_broken_coordinate_list_is_refused() {
        points(Some(vec![0.0; 4]));
    }
}
