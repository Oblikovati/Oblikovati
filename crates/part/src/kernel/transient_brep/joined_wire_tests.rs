// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::kernel::{body_queries::count_unique_shapes, transient_brep::build_nurbs_edge};
use martensite_tkbrep::topods::Shape;
use martensite_tkg3d::top_abs::ShapeEnum;

fn line(from: [f64; 3], to: [f64; 3]) -> Edge {
    let line = crate::surfacing::NurbsCurve3D::line(from, to).to_brep_body_model();
    build_nurbs_edge(line.edges[0].curve.bspline.as_ref().unwrap()).unwrap()
}

fn edge_count(wire: Wire) -> usize {
    count_unique_shapes(&Shape::from(wire), ShapeEnum::Edge, ShapeEnum::Shape).unwrap()
}

/// The second edge does not touch the first one.
#[test]
fn a_wire_has_all_edges_also_when_their_sequence_is_mixed() {
    let corners = [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
    ];
    let sides =
        [(0, 1), (2, 3), (1, 2), (3, 0)].map(|(a, b): (usize, usize)| line(corners[a], corners[b]));
    assert_eq!(edge_count(joined_wire(&sides, "test").unwrap()), 4);
}

#[test]
fn an_edge_that_is_apart_is_refused() {
    let sides = [
        line([0.0; 3], [1.0, 0.0, 0.0]),
        line([5.0; 3], [6.0, 5.0, 5.0]),
    ];
    let refused = joined_wire(&sides, "test").unwrap_err();
    assert!(refused.contains("edges [1] of 2"), "{refused}");
}
