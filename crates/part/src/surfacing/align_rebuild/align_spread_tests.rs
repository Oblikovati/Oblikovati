// SPDX-License-Identifier: GPL-2.0-only
use super::super::{AlignIntersection, align_surface_edge_with_options, measure_part_of_edge};
use super::*;
use crate::surfacing::tool_contract::ContinuityOrder;

const END: SurfaceBoundaryEdge = SurfaceBoundaryEdge::UMax;
const START: SurfaceBoundaryEdge = SurfaceBoundaryEdge::UMin;

/// A bicubic patch from `x0` with `rows` x 6 CVs and a wave.
fn patch(x0: f64, rows: usize) -> NurbsSurfacePatch {
    let height = |i: usize, j: usize| 0.2 * ((i * 2 + j) % 3) as f64;
    let row = |i: usize| (0..6).map(move |j| [x0 + i as f64, j as f64, height(i, j)]);
    let net = (0..rows).map(|i| row(i).collect()).collect();
    let knots = |count: usize| {
        let inner = (1..count - 3).map(|i| i as f64 / (count - 3) as f64);
        let ends = |at: f64| std::iter::repeat_n(at, 4);
        ends(0.0).chain(inner).chain(ends(1.0)).collect::<Vec<_>>()
    };
    NurbsSurfacePatch::new(3, 3, knots(rows), knots(6), net, None).unwrap()
}

fn align(
    moved: &NurbsSurfacePatch,
    options: AlignSurfaceOptions,
) -> Result<NurbsSurfacePatch, String> {
    let order = ContinuityOrder::G1Tangent;
    align_surface_edge_with_options(&patch(-3.0, 4), END, moved, START, order, options)
}

fn spread(extra_rows: usize, range: Option<[f64; 2]>) -> AlignSurfaceOptions {
    AlignSurfaceOptions {
        spread: AlignSpread { extra_rows, range },
        ..Default::default()
    }
}

fn level(result: &NurbsSurfacePatch, part: [f64; 2]) -> ContinuityOrder {
    let sides = [(&patch(-3.0, 4), END), (result, START)];
    let report = measure_part_of_edge(sides, part, 17).unwrap();
    report.reached(Default::default())
}

#[test]
fn the_extra_rows_follow_less_and_less() {
    let moved = patch(0.4, 7);
    let result = align(&moved, spread(2, None)).unwrap();
    assert_eq!(level(&result, [0.0, 1.0]), ContinuityOrder::G1Tangent);
    let change = |depth: usize, column: usize| {
        vec3::dist(result.cv_grid[depth][column], moved.cv_grid[depth][column])
    };
    for column in 0..6 {
        let full = change(1, column);
        assert!(full > 0.01, "column {column}");
        for (depth, share) in [(2, 20.0 / 27.0), (3, 7.0 / 27.0), (4, 0.0), (6, 0.0)] {
            let error = (change(depth, column) - share * full).abs();
            assert!(error < 1e-9, "row {depth}, column {column}: {error}"); // tol:display
        }
    }
}

#[test]
fn a_part_of_the_edge_is_aligned_and_the_remainder_keeps_its_shape() {
    let moved = patch(0.4, 5);
    let result = align(&moved, spread(1, Some([0.4, 0.6]))).unwrap();
    let part = aligned_part(
        (&moved, START),
        AlignSpread {
            extra_rows: 1,
            range: Some([0.4, 0.6]),
        },
    );
    let part = part.unwrap();
    assert_eq!(level(&result, part), ContinuityOrder::G1Tangent);
    assert_eq!(level(&result, [0.0, 1.0]), ContinuityOrder::FreeBoundary);
    for (u, v) in [
        (0.0, 0.0),
        (0.0, 0.1),
        (0.2, 0.05),
        (0.0, 1.0),
        (0.3, 0.97),
        (1.0, 0.5),
    ] {
        let apart = vec3::dist(moved.eval(u, v), result.eval(u, v));
        assert!(apart < 1e-9, "({u}, {v}): {apart} cm"); // tol:display
    }
}

#[test]
fn the_part_is_a_fraction_of_the_length() {
    let moved = patch(0.4, 4);
    let spread = AlignSpread {
        extra_rows: 0,
        range: Some([0.25, 1.0]),
    };
    let [start, end] = aligned_part((&moved, START), spread).unwrap();
    assert_eq!(end, 1.0);
    let curve = extract_boundary_curve(&moved, START).unwrap();
    let length = |to: f64| curve.arc_length_between(0.0, to, 64);
    assert!((length(start) / length(1.0) - 0.25).abs() < 1e-6, "{start}"); // tol:display
}

#[test]
fn a_spread_that_cannot_be_is_refused() {
    let refused = |moved: &NurbsSurfacePatch, options, cause: &str| {
        let text = align(moved, options).unwrap_err();
        assert!(text.contains(cause), "{text}");
    };
    refused(
        &patch(0.4, 4),
        spread(3, None),
        "2 for the continuity and 3 for the blending",
    );
    refused(&patch(0.4, 7), spread(11, None), "11 blending rows");
    refused(
        &patch(0.4, 7),
        spread(0, Some([0.6, 0.4])),
        "aligned part 0.6 to 0.4",
    );
    let project = AlignSurfaceOptions {
        modify: AlignModifyMode::Project,
        ..spread(1, None)
    };
    refused(&patch(0.4, 7), project, "expected the mode edge");
    let both = AlignSurfaceOptions {
        both: Some(AlignIntersection::Free),
        ..spread(0, Some([0.2, 0.8]))
    };
    refused(&patch(0.4, 7), both, "one surface that changes");
}
