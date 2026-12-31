// SPDX-License-Identifier: GPL-2.0-only
use super::super::{align_surface_edge_with_options, measure_surface_edge_continuity};
use super::*;
use crate::surfacing::tool_contract::ContinuityOrder;

/// A bicubic patch from `x0` with `rows` CVs across its first edge, and with a wave of height 0.4.
fn patch(x0: f64, rows: usize) -> NurbsSurfacePatch {
    let knots = |count: usize| {
        let inner = (1..count - 3).map(|i| i as f64 / (count - 3) as f64);
        let ends = |at: f64| std::iter::repeat_n(at, 4);
        ends(0.0).chain(inner).chain(ends(1.0)).collect::<Vec<_>>()
    };
    let height = |i: usize, j: usize| 0.4 * ((i * 2 + j) % 3) as f64;
    let row = |i: usize| (0..4).map(move |j| [x0 + i as f64, j as f64, height(i, j)]);
    let cvs = (0..rows).map(|i| row(i).collect()).collect();
    NurbsSurfacePatch::new(3, 3, knots(rows), knots(4), cvs, None).unwrap()
}

fn align(
    moved: &NurbsSurfacePatch,
    order: ContinuityOrder,
    [lock_position, lock_tangent]: [bool; 2],
) -> Result<NurbsSurfacePatch, String> {
    let options = AlignSurfaceOptions {
        lock_position,
        lock_tangent,
        ..Default::default()
    };
    let (fixed, end) = (patch(-3.0, 4), SurfaceBoundaryEdge::UMax);
    let start = SurfaceBoundaryEdge::UMin;
    align_surface_edge_with_options(&fixed, end, moved, start, order, options)
}

#[test]
fn a_locked_row_keeps_its_cvs_and_the_free_rows_give_the_tangent() {
    // The fixed surface ends at x = 0 cm, thus the locked edge has a gap of 0.2 cm.
    let moved = patch(0.2, 6);
    let result = align(&moved, ContinuityOrder::G1Tangent, [true, false]).unwrap();
    assert_eq!(result.cv_grid[0], moved.cv_grid[0]);
    assert_ne!(result.cv_grid[1], moved.cv_grid[1]);
    let (end, start) = (SurfaceBoundaryEdge::UMax, SurfaceBoundaryEdge::UMin);
    let fixed = patch(-3.0, 4);
    let joint = measure_surface_edge_continuity(&fixed, end, &result, start, 17).unwrap();
    assert!(joint.max_position_gap_mm > 1.9, "{joint:?}");
    let before = measure_surface_edge_continuity(&fixed, end, &moved, start, 17).unwrap();
    assert!(
        joint.max_tangent_angle_deg < 0.5 * before.max_tangent_angle_deg,
        "{before:?} -> {joint:?}"
    );
}

#[test]
fn two_locked_rows_leave_the_third_row_for_the_curvature() {
    let moved = patch(0.0, 6);
    let result = align(&moved, ContinuityOrder::G2Curvature, [true, true]).unwrap();
    assert_eq!(result.cv_grid[..2], moved.cv_grid[..2]);
    assert_ne!(result.cv_grid[2], moved.cv_grid[2]);
    assert_eq!(result.cv_grid[3..], moved.cv_grid[3..]);
}

#[test]
fn too_few_rows_for_the_locks_are_refused() {
    let moved = patch(0.0, 4);
    let order = ContinuityOrder::G2Curvature;
    let cause = align(&moved, order, [true, true]).unwrap_err();
    assert!(cause.contains("insufficient free CV rows"), "{cause}");
    assert!(cause.contains("2 locked and 3 for"), "{cause}");
    align(&moved, order, [true, false]).unwrap();
    align(&moved, ContinuityOrder::G3CurvatureRate, [false, false]).unwrap();
}

#[test]
fn a_locked_row_with_another_weight_is_refused() {
    let mut moved = patch(0.0, 6);
    let mut weights = vec![vec![1.0; 4]; 6];
    weights[0][2] = 1.5;
    moved.weights = Some(weights);
    let cause = align(&moved, ContinuityOrder::G1Tangent, [true, false]).unwrap_err();
    assert!(cause.contains("the weight 1.5"), "{cause}");
    align(&moved, ContinuityOrder::G1Tangent, [false, true]).unwrap();
}
