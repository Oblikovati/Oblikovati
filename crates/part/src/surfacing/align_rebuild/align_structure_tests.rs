// SPDX-License-Identifier: GPL-2.0-only
use super::super::{
    AlignSurfaceOptions, align_surface_edge_with_options, measure_surface_edge_continuity,
};
use super::*;
use crate::{surfacing::tool_contract::ContinuityOrder, vec3};

const START: SurfaceBoundaryEdge = SurfaceBoundaryEdge::UMin;

/// A patch with one span and 4 x 4 CVs from `x0`, with a wave.
fn patch(x0: f64) -> NurbsSurfacePatch {
    let knots = || [vec![0.0; 4], vec![1.0; 4]].concat();
    let height = |i: usize, j: usize| 0.2 * ((i * 2 + j) % 3) as f64;
    let row = |i: usize| (0..4).map(move |j| [x0 + i as f64, j as f64, height(i, j)]);
    let net = (0..4).map(|i| row(i).collect()).collect();
    NurbsSurfacePatch::new(3, 3, knots(), knots(), net, None).unwrap()
}

fn structure(degree: usize, spans: usize) -> AlignStructure {
    AlignStructure {
        degree: Some(degree),
        spans: Some(spans),
    }
}

fn align(structure: AlignStructure, order: ContinuityOrder) -> Result<NurbsSurfacePatch, String> {
    let options = AlignSurfaceOptions {
        structure,
        ..Default::default()
    };
    let end = SurfaceBoundaryEdge::UMax;
    align_surface_edge_with_options(&patch(-3.0), end, &patch(0.3), START, order, options)
}

fn reached(result: &NurbsSurfacePatch) -> ContinuityOrder {
    let end = SurfaceBoundaryEdge::UMax;
    measure_surface_edge_continuity(&patch(-3.0), end, result, START, 17)
        .unwrap()
        .reached(Default::default())
}

#[test]
fn a_higher_degree_and_more_spans_keep_the_shape() {
    let source = patch(0.0);
    let shaped = structure(5, 3).shaped(&source, START).unwrap();
    assert_eq!([shaped.u_degree, shaped.v_degree], [5, 3]);
    assert_eq!([shaped.poles_u(), shaped.poles_v()], [8, 4]);
    for at in [0.05, 0.31, 0.5, 0.77, 0.98] {
        let apart = vec3::dist(source.eval(at, 0.4), shaped.eval(at, 0.4));
        assert!(apart < 1e-9, "{at}: {apart} cm"); // tol:display
    }
}

#[test]
fn the_result_has_the_degree_and_the_spans_of_the_user() {
    for (degree, spans) in [(3, 1), (3, 4), (5, 1), (6, 2)] {
        let result = align(structure(degree, spans), ContinuityOrder::G3CurvatureRate).unwrap();
        assert_eq!(result.u_degree, degree);
        assert_eq!(result.poles_u(), degree + spans);
        assert_eq!(reached(&result), ContinuityOrder::G3CurvatureRate);
    }
}

#[test]
fn a_low_degree_gives_a_lower_continuity() {
    let result = align(structure(2, 4), ContinuityOrder::G3CurvatureRate).unwrap();
    assert_eq!(result.u_degree, 2);
    assert_eq!(reached(&result), ContinuityOrder::G2Curvature);
}

#[test]
fn too_few_rows_are_refused() {
    let cause = align(structure(2, 1), ContinuityOrder::G3CurvatureRate).unwrap_err();
    assert!(cause.contains("Not enough rows"), "{cause}");
    assert!(
        cause.contains("it needs 4, and the surface has 3"),
        "{cause}"
    );
    let cause = align(structure(10, 1), ContinuityOrder::G1Tangent).unwrap_err();
    assert!(cause.contains("align degree 10"), "{cause}");
    let cause = align(structure(3, 65), ContinuityOrder::G1Tangent).unwrap_err();
    assert!(cause.contains("align spans 65"), "{cause}");
}

#[test]
fn a_surface_with_weights_keeps_its_shape() {
    let mut source = patch(0.0);
    let mut weights = vec![vec![1.0; 4]; 4];
    weights[1][2] = 2.0;
    source.weights = Some(weights);
    let shaped = structure(4, 2).shaped(&source, START).unwrap();
    for at in [0.1, 0.45, 0.9] {
        let apart = vec3::dist(source.eval(at, 0.6), shaped.eval(at, 0.6));
        assert!(apart < 1e-9, "{at}: {apart} cm"); // tol:display
    }
}
