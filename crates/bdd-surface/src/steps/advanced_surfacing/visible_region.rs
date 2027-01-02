// SPDX-License-Identifier: GPL-2.0-only
//! Reads which part of a flat surface the application draws, from the facets of the live body, so
//! that a step can see a hole, a trimmed side or a restored region (#4405).

use super::{
    assertions::live_bodies,
    geometry_probe::{Point3, feature_body, feature_id},
};
use crate::world::BddWorld;
use oblikovati_api::wire::{BodyInfo, CalculateFacetsArgs};

/// A place in cm in the XY plane.
pub(crate) type Place = [f64; 2];

/// Triangles of each face of a body, with their corners in cm.
pub(crate) type FaceTriangles = Vec<Vec<[Point3; 3]>>;

/// Triangles that the application draws for each face of the body that the feature `name` made.
///
/// # Example
/// `let faces = drawn_triangles(world, "Trim1");`
pub(crate) fn drawn_triangles(world: &BddWorld, name: &str) -> FaceTriangles {
    triangles_of(world, &feature_body(world, name))
}

fn triangles_of(world: &BddWorld, body: &BodyInfo) -> FaceTriangles {
    let args = CalculateFacetsArgs {
        body_index: body.index,
        tolerance: 0.001,
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let facets = client.body().calculate_facets(&args);
    let facets = facets.unwrap_or_else(|e| panic!("body.calculateFacets({args:?}): {e}"));
    split_faces(
        &facets.vertex_coordinates.unwrap_or_default(),
        &facets.vertex_indices.unwrap_or_default(),
        &facets.index_count_per_face.unwrap_or_default(),
    )
}

fn split_faces(flat: &[f64], indices: &[i64], counts: &[i64]) -> FaceTriangles {
    let (points, _) = flat.as_chunks::<3>();
    let corner = |index: &i64| points[usize::try_from(*index).expect("a vertex index")];
    let corners: Vec<Point3> = indices.iter().map(corner).collect();
    let (triangles, _) = corners.as_chunks::<3>();
    let mut rest = triangles.iter().copied();
    let sizes = counts
        .iter()
        .map(|n| usize::try_from(*n).expect("a count") / 3);
    sizes
        .map(|size| rest.by_ref().take(size).collect())
        .collect()
}

/// Twice the signed area of the triangle `a`, `b`, `c`.
fn turn(a: Place, b: Place, c: Place) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

fn holds(triangle: &[Point3; 3], at: Place) -> bool {
    let [a, b, c] = triangle.map(|corner| [corner[0], corner[1]]);
    let sides = [turn(a, b, at), turn(b, c, at), turn(c, a, at)];
    turn(a, b, c) != 0.0 && (sides.iter().all(|s| *s >= 0.0) || sides.iter().all(|s| *s <= 0.0))
}

/// The surfaces that the feature `name` made are drawn at each place of `shown`, and at no place of
/// `hidden`.
///
/// # Example
/// `assert_drawn_at(world, "Trim1", &[[1.0, 1.0]], &[[5.0, 5.0]]);`
pub(crate) fn assert_drawn_at(world: &BddWorld, name: &str, shown: &[Place], hidden: &[Place]) {
    let id = feature_id(world, name);
    let bodies = live_bodies(world)
        .into_iter()
        .filter(|b| b.feature_id == id);
    let faces: FaceTriangles = bodies.flat_map(|b| triangles_of(world, &b)).collect();
    let is_drawn = |at: &Place| faces.iter().flatten().any(|t| holds(t, *at));
    let absent: Vec<_> = shown.iter().filter(|at| !is_drawn(at)).collect();
    let extra: Vec<_> = hidden.iter().filter(|at| is_drawn(at)).collect();
    assert!(
        absent.is_empty() && extra.is_empty(),
        "{name:?}: expected it at {absent:?} cm, and not at {extra:?} cm"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    const SQUARE: [f64; 12] = [0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 2.0, 2.0, 0.0, 0.0, 2.0, 0.0];

    #[test]
    fn facets_are_divided_by_face() {
        let faces = split_faces(&SQUARE, &[0, 1, 2, 0, 2, 3], &[3, 3]);
        assert_eq!(faces.len(), 2);
        assert_eq!(faces[1][0][2], [0.0, 2.0, 0.0]);
    }

    #[test]
    fn a_place_is_in_the_triangle_that_covers_it() {
        let faces = split_faces(&SQUARE, &[0, 1, 2], &[3]);
        assert!(holds(&faces[0][0], [1.5, 0.5]));
        assert!(!holds(&faces[0][0], [0.5, 1.5]));
    }
}
