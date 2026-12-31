// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::surfacing::tool_contract::ClassAContinuityTolerances;

const GAP: f64 = 0.1;

/// A bicubic patch that starts `GAP` before the plane y = 0 and is not square to it. V goes away
/// from the plane.
fn patch() -> NurbsSurfacePatch {
    let height = |u: f64, v: f64| 0.3 * v + 0.2 * u * u - 0.1 * v * v;
    let row = |u: usize| {
        (0..4).map(move |v| {
            let (u, v) = (u as f64, v as f64);
            [2.0 * u + 0.1 * v, GAP + 2.0 * v, height(u, v)]
        })
    };
    let knots = || vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    let cvs = (0..4).map(|u| row(u).collect()).collect();
    NurbsSurfacePatch::new(3, 3, knots(), knots(), cvs, None).unwrap()
}

fn align(continuity: ContinuityOrder) -> SymmetryAlign {
    SymmetryAlign {
        plane: SymmetryPlane::new([0.0; 3], [0.0, 1.0, 0.0]).unwrap(),
        edge: None,
        continuity,
        project_position: true,
        tangent_scale: 1.0,
    }
}

#[test]
fn the_nearest_side_gets_each_continuity_with_the_image() {
    for order in [
        ContinuityOrder::G0Position,
        ContinuityOrder::G1Tangent,
        ContinuityOrder::G2Curvature,
        ContinuityOrder::G3CurvatureRate,
    ] {
        let align = align(order);
        assert_eq!(align.side_of(&patch()), SurfaceBoundaryEdge::VMin);
        let result = align_to_mirror(&patch(), &align).unwrap();
        let side = SurfaceBoundaryEdge::VMin;
        let joint = measure_mirror_joint(&result, &align.plane, side, 17).unwrap();
        let limits = ClassAContinuityTolerances::default();
        assert!(joint.meets(order, limits), "{order:?}: {joint:?}");
        let before = measure_mirror_joint(&patch(), &align.plane, side, 17).unwrap();
        assert!(
            !before.meets(ContinuityOrder::G0Position, limits),
            "{before:?}"
        );
    }
}

#[test]
fn only_the_rows_of_the_continuity_change() {
    let result = align_to_mirror(&patch(), &align(ContinuityOrder::G1Tangent)).unwrap();
    for (row, before) in result.cv_grid.iter().zip(&patch().cv_grid) {
        assert_eq!(row[2..], before[2..]);
        assert_eq!(row[0][1], 0.0);
        assert_eq!([row[0][0], row[0][2]], [before[0][0], before[0][2]]);
    }
}

#[test]
fn without_a_projection_the_gap_stays_and_the_tangent_is_normal_to_the_plane() {
    let mut align = align(ContinuityOrder::G1Tangent);
    align.project_position = false;
    align.tangent_scale = 1.5;
    let result = align_to_mirror(&patch(), &align).unwrap();
    for (row, before) in result.cv_grid.iter().zip(&patch().cv_grid) {
        assert_eq!(row[0], before[0]);
        let step = vec3::sub(row[1], row[0]);
        // The CVs before are 2 cm apart along the normal.
        let gap = vec3::dist(step, [0.0, 3.0, 0.0]);
        assert!(gap < 1e-12, "{step:?}"); // tol:display
    }
}

#[test]
fn a_side_that_the_alignment_cannot_change_is_refused() {
    let mut turned = align(ContinuityOrder::G1Tangent);
    turned.plane = SymmetryPlane::new([0.0; 3], [0.0, 0.0, 1.0]).unwrap();
    let mut flat = patch();
    let all = flat.cv_grid.iter_mut().flatten();
    all.for_each(|at| at[2] = 1.0);
    let cause = align_to_mirror(&flat, &turned).unwrap_err();
    assert!(cause.contains("parallel to the symmetry plane"), "{cause}");

    let knots = || vec![0.0, 0.0, 1.0, 1.0];
    let cvs = vec![
        vec![[0.0; 3], [0.0, 1.0, 0.0]],
        vec![[1.0, 0.0, 0.0], [1.0, 1.0, 0.0]],
    ];
    let line = NurbsSurfacePatch::new(1, 1, knots(), knots(), cvs, None).unwrap();
    let cause = align_to_mirror(&line, &align(ContinuityOrder::G2Curvature)).unwrap_err();
    assert!(cause.contains("insufficient free CV rows"), "{cause}");
}
