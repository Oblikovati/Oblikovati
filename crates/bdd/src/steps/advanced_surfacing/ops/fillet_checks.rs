// SPDX-License-Identifier: GPL-2.0-only
//! Reads the cross-section of the fillet between set A (z = 0) and set B (y = 0) (#4405).

use crate::{
    steps::advanced_surfacing::geometry_probe::{
        Point3, SAME_POINT_CM, edge_key, edge_samples, eval_edge, feature_body,
    },
    world::BddWorld,
};
use oblikovati_api::wire::{BodyEdgeGeometryArgs, EDGE_EVAL_CURVATURE};

/// Largest curvature, in 1/cm, of a section end that joins a flat set with equal curvature.
const FLAT_CURVATURE: f64 = 1e-3;

/// True when a section goes from a place on one set to a place on the other set.
fn joins_both_sets(ends: [Point3; 2]) -> bool {
    let on_a = |p: Point3| p[2].abs() <= SAME_POINT_CM && p[1] > SAME_POINT_CM;
    let on_b = |p: Point3| p[1].abs() <= SAME_POINT_CM && p[2] > SAME_POINT_CM;
    let [first, last] = ends;
    (on_a(first) && on_b(last)) || (on_b(first) && on_a(last))
}

/// Indexes of the edges of the fillet `name` that are cross-sections between the two sets.
///
/// # Example
/// `let sections = section_edges(world, "SurfaceFillet1");`
pub(super) fn section_edges(world: &BddWorld, name: &str) -> Vec<usize> {
    let count = feature_body(world, name).edge_keys.map_or(0, |k| k.len());
    let is_section = |index: &usize| {
        let ends = edge_samples(world, name, *index, 2);
        joins_both_sets([ends[0], ends[1]])
    };
    let sections: Vec<_> = (0..count).filter(is_section).collect();
    assert_eq!(sections.len(), 2, "{name}: expected a section at each end");
    sections
}

/// Degree of edge `index` of the body of `name` as a B-spline.
///
/// # Example
/// `let degree = edge_degree(world, "SurfaceFillet1", 0);`
pub(super) fn edge_degree(world: &BddWorld, name: &str, index: usize) -> u64 {
    let geometry = world
        .client()
        .expect("wire client")
        .body()
        .edge_geometry(&BodyEdgeGeometryArgs {
            body_key: feature_body(world, name).key,
            edge_key: edge_key(world, name, index),
            as_nurbs: true,
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("body.edgeGeometry({name:?}, {index}): {e}"));
    let curve = serde_json::to_value(&geometry.curve).expect("serialize the curve");
    curve["bspline"]["degree"]
        .as_u64()
        .unwrap_or_else(|| panic!("edge {index} of {name:?}: expected a B-spline, got {curve}"))
}

/// Both ends of each section leave the flat sets in their plane and without curvature.
///
/// # Example
/// `assert_curvature_continuous(world, "SurfaceFillet1");`
pub(super) fn assert_curvature_continuous(world: &BddWorld, name: &str) {
    for index in section_edges(world, name) {
        let [start, end] = eval_edge(world, name, index, EDGE_EVAL_CURVATURE, vec![]).param_range;
        let bend = eval_edge(world, name, index, EDGE_EVAL_CURVATURE, vec![start, end]);
        let ends = edge_samples(world, name, index, 2);
        let tangents = bend.tangents.unwrap_or_default();
        for (at, tangent) in ends.iter().zip(tangents.as_chunks::<3>().0) {
            // The normal of set A is Z, and the normal of set B is Y.
            let normal = if at[2].abs() <= SAME_POINT_CM { 2 } else { 1 };
            let slant = tangent[normal].abs() / tangent[1].hypot(tangent[2]);
            assert!(slant <= 1e-3, "{name} at {at:?}: tangent {tangent:?}");
        }
        let curvatures = bend.curvatures.unwrap_or_default();
        assert!(
            curvatures.len() == 2 && curvatures.iter().all(|k| k.abs() <= FLAT_CURVATURE),
            "{name}, section {index}: expected no curvature at the flat sets, got {curvatures:?}"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_section_joins_the_two_sets_in_either_direction() {
        let (a, b) = ([5.0, 0.8, 0.0], [5.0, 0.0, 0.8]);
        assert!(joins_both_sets([a, b]) && joins_both_sets([b, a]));
        assert!(!joins_both_sets([a, a]) && !joins_both_sets([[0.0; 3], b]));
    }
}
