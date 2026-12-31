// SPDX-License-Identifier: GPL-2.0-only
use super::super::{align_surface_edge_with_options, measure_surface_edge_continuity};
use super::*;

const END: SurfaceBoundaryEdge = SurfaceBoundaryEdge::UMax;
const START: SurfaceBoundaryEdge = SurfaceBoundaryEdge::UMin;

/// A patch with one span and 4 x 4 CVs from `x0`, with a wave.
fn patch(x0: f64) -> NurbsSurfacePatch {
    let knots = || [vec![0.0; 4], vec![1.0; 4]].concat();
    let height = |i: usize, j: usize| 0.2 * ((i * 2 + j) % 3) as f64;
    let row = |i: usize| (0..4).map(move |j| [x0 + i as f64, j as f64, height(i, j)]);
    let net = (0..4).map(|i| row(i).collect()).collect();
    NurbsSurfacePatch::new(3, 3, knots(), knots(), net, None).unwrap()
}

fn ends(start: f64, end: f64) -> AlignSurfaceOptions {
    AlignSurfaceOptions {
        tangent_scale_ends: Some([start, end]),
        ..Default::default()
    }
}

/// The length of the tangent changes, and its plane does not.
#[test]
fn different_scales_keep_the_requested_continuity() {
    for order in [
        ContinuityOrder::G1Tangent,
        ContinuityOrder::G2Curvature,
        ContinuityOrder::G3CurvatureRate,
    ] {
        let (fixed, moved) = (patch(-3.0), patch(0.3));
        let options = ends(2.0, 0.5);
        let result =
            align_surface_edge_with_options(&fixed, END, &moved, START, order, options).unwrap();
        let report = measure_surface_edge_continuity(&fixed, END, &result, START, 17).unwrap();
        let reached = report.reached(Default::default());
        assert_eq!(reached, order, "{report:?}");
    }
}

#[test]
fn the_lines_go_to_the_second_row_of_the_result() {
    let (fixed, moved) = (patch(-3.0), patch(0.3));
    let (order, options) = (ContinuityOrder::G1Tangent, ends(2.0, 0.5));
    let result =
        align_surface_edge_with_options(&fixed, END, &moved, START, order, options).unwrap();
    let lines = tangent_lines([(&fixed, END), (&moved, START)], order, options).unwrap();
    let last = result.poles_v() - 1;
    for (line, column) in lines.iter().zip([0, last]) {
        let tip = vec3::add(line.base, vec3::scale(line.step, line.scale));
        assert!(vec3::dist(line.base, result.cv_grid[0][column]) < 1e-9); // tol:display
        assert!(
            vec3::dist(tip, result.cv_grid[1][column]) < 1e-9,
            "{line:?}"
        ); // tol:display
    }
    assert_eq!([lines[0].scale, lines[1].scale], [2.0, 0.5]);
}

#[test]
fn an_alignment_of_the_position_has_no_tangent() {
    let (fixed, moved) = (patch(-3.0), patch(0.3));
    let sides = [(&fixed, END), (&moved, START)];
    let lines = tangent_lines(sides, ContinuityOrder::G0Position, Default::default());
    assert!(lines.unwrap().is_empty());
    let refused = tangent_lines(sides, ContinuityOrder::G1Tangent, ends(1.0, 0.0));
    assert!(refused.unwrap_err().contains("tangent_scale (0)"));
}
