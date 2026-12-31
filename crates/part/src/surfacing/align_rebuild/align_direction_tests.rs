// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::surfacing::align_rebuild::align_surface_edge_with_options;

/// A bicubic patch from `x0` with a wave of height 0.4.
fn patch(x0: f64) -> NurbsSurfacePatch {
    let height = |i: usize, j: usize| 0.4 * ((i * 2 + j) % 3) as f64;
    let row = |i: usize| (0..4).map(move |j| [x0 + i as f64, j as f64, height(i, j)]);
    let cvs = (0..4).map(|i| row(i).collect()).collect();
    let knots = || [[0.0; 4], [1.0; 4]].concat();
    NurbsSurfacePatch::new(3, 3, knots(), knots(), cvs, None).unwrap()
}

const FIXED: SurfaceBoundaryEdge = SurfaceBoundaryEdge::UMax;
const MOVED: SurfaceBoundaryEdge = SurfaceBoundaryEdge::UMin;

fn align(order: ContinuityOrder, direction: AlignDirection) -> Result<NurbsSurfacePatch, String> {
    let options = AlignSurfaceOptions {
        direction,
        lock_position: direction == AlignDirection::Colinear,
        ..Default::default()
    };
    align_surface_edge_with_options(&patch(-3.0), FIXED, &patch(0.2), MOVED, order, options)
}

/// The vectors from the first CV row to the second one.
fn tangent_row(surface: &NurbsSurfacePatch, [edge, next]: [usize; 2]) -> Vec<[f64; 3]> {
    let rows = surface.cv_grid[edge].iter().zip(&surface.cv_grid[next]);
    rows.map(|(start, end)| vec3::sub(*end, *start)).collect()
}

fn assert_parallel(found: [f64; 3], expected: [f64; 3]) {
    let cosine = vec3::dot(found, expected) / (vec3::norm(found) * vec3::norm(expected));
    assert!((cosine - 1.0).abs() < 1e-12, "{found:?}, {expected:?}");
}

#[test]
fn colinear_continues_the_lines_through_the_cvs_of_the_fixed_surface() {
    // The locked edge row does not touch the fixed surface, and the lines stay parallel.
    let aligned = align(ContinuityOrder::G2Curvature, AlignDirection::Colinear).unwrap();
    let reference = tangent_row(&patch(-3.0), [2, 3]);
    for (found, expected) in tangent_row(&aligned, [0, 1]).into_iter().zip(reference) {
        assert_parallel(found, expected);
    }
}

#[test]
fn directional_turns_the_tangent_row_to_the_vector() {
    let cases = [
        ([1.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
        // The surface stays on its side of the edge.
        ([-2.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
        ([1.0, 0.0, 1.0], [1.0, 0.0, 1.0]),
    ];
    for (vector, expected) in cases {
        let direction = AlignDirection::Directional(vector);
        let aligned = align(ContinuityOrder::G1Tangent, direction).unwrap();
        for found in tangent_row(&aligned, [0, 1]) {
            assert_parallel(found, expected);
        }
    }
}

#[test]
fn a_vector_normal_to_the_fixed_surface_keeps_its_sense_at_each_edge() {
    let across = |edge_sign: f64| vec![vec![[0.0; 3], [2.0 * edge_sign, 0.0, 0.0]]];
    for away in [1.0, -1.0] {
        let mut targets = across(away);
        let up = AlignDirection::Directional([0.0, 0.0, 3.0]);
        turn(&mut targets, up, away, &[[0.0, 1.0, 0.0]]).unwrap();
        assert_eq!(targets[0][1], [0.0, 0.0, 2.0 * away]);
    }
}

#[test]
fn a_direction_without_a_result_is_refused() {
    use ContinuityOrder::{G0Position, G1Tangent, G2Curvature};
    let up = AlignDirection::Directional([0.0, 0.0, 1.0]);
    let cases = [
        (G2Curvature, up, "expected G1"),
        (
            G0Position,
            AlignDirection::Colinear,
            "expected G1, G2, or G3",
        ),
        (
            G1Tangent,
            AlignDirection::Directional([0.0; 3]),
            "more than 0",
        ),
    ];
    for (order, direction, expected) in cases {
        let refused = align(order, direction).unwrap_err();
        assert!(refused.contains(expected), "{refused}");
    }
    let along = AlignDirection::Directional([0.0, 1.0, 0.0]);
    let mut targets = vec![vec![[0.0; 3], [1.0, 0.0, 0.0]]];
    let refused = turn(&mut targets, along, 1.0, &[[0.0, 2.0, 0.0]]).unwrap_err();
    assert!(refused.contains("parallel to the edge"), "{refused}");
}

#[test]
fn a_weight_prevents_colinear_cvs() {
    let mut round = patch(-3.0);
    round.weights = Some(vec![vec![1.0, 0.5, 1.0, 1.0]; 4]);
    let options = AlignSurfaceOptions {
        direction: AlignDirection::Colinear,
        ..Default::default()
    };
    let order = ContinuityOrder::G1Tangent;
    let refused =
        align_surface_edge_with_options(&round, FIXED, &patch(0.0), MOVED, order, options);
    assert!(refused.unwrap_err().contains("weight 0.5"));
}
