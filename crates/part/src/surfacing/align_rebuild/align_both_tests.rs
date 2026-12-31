// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::surfacing::{
    ClassAContinuityTolerances, align_rebuild::measure_surface_edge_continuity,
};
use ContinuityOrder::{G0Position, G1Tangent, G2Curvature};
use SurfaceBoundaryEdge::{UMax, UMin};

const GAP: f64 = 0.2;

/// A bicubic patch along U from `start`, with the height `rise` * u and a small curvature.
fn patch(start: f64, rise: f64) -> NurbsSurfacePatch {
    let row = |u: f64| {
        let height = move |v: f64| rise * u + 0.02 * u * u + 0.1 * v;
        [0.0, 2.0, 4.0, 6.0]
            .map(|v| [start + u, v, height(v)])
            .to_vec()
    };
    let cvs = [0.0, 2.0, 4.0, 6.0].map(row).to_vec();
    let knots = || vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    NurbsSurfacePatch::new(3, 3, knots(), knots(), cvs, None).unwrap()
}

/// The fixed surface ends at x = 6 cm, and the other one starts `GAP` behind it.
fn pair() -> (NurbsSurfacePatch, NurbsSurfacePatch) {
    let flat = |mut it: NurbsSurfacePatch| {
        it.cv_grid.iter_mut().flatten().for_each(|cv| cv[2] = 0.0);
        it
    };
    (flat(patch(0.0, 0.0)), patch(6.0 + GAP, 0.3))
}

/// The two surfaces after the alignment.
fn aligned(order: ContinuityOrder, options: AlignSurfaceOptions) -> [NurbsSurfacePatch; 2] {
    let (fixed, moved) = pair();
    let first = options.for_fixed_surface().unwrap();
    let new_fixed = align_sides((&moved, UMin), (&fixed, UMax), order, first).unwrap();
    let new_moved = align_sides((&fixed, UMax), (&moved, UMin), order, options).unwrap();
    [new_fixed, new_moved]
}

fn both(intersection: AlignIntersection) -> AlignSurfaceOptions {
    AlignSurfaceOptions {
        both: Some(intersection),
        ..Default::default()
    }
}

fn assert_x(surface: &NurbsSurfacePatch, row: usize, expected: f64) {
    for cv in &surface.cv_grid[row] {
        let gap = (cv[0] - expected).abs();
        assert!(gap < 1e-9, "{cv:?}: x is not {expected}"); // tol:display
    }
}

#[test]
fn the_influence_divides_the_gap_between_the_two_surfaces() {
    for influence in [1.0, 0.5] {
        let options = AlignSurfaceOptions {
            position_influence: Some(influence),
            ..Default::default()
        };
        let [fixed, moved] = aligned(G0Position, options);
        let meet = 6.0 + 0.5 * influence * GAP;
        assert_x(&fixed, 3, meet);
        assert_x(&moved, 0, meet);
        assert_eq!(fixed.cv_grid[..3], pair().0.cv_grid[..3]);
        assert_eq!(moved.cv_grid[1..], pair().1.cv_grid[1..]);
    }
    let none = AlignSurfaceOptions {
        position_influence: Some(0.0),
        ..Default::default()
    };
    assert_eq!(none.for_fixed_surface(), None);
}

#[test]
fn the_two_surfaces_have_the_continuity_and_both_change() {
    let limits = ClassAContinuityTolerances::default();
    for order in [G1Tangent, G2Curvature] {
        for (intersection, edge) in [
            (AlignIntersection::Fixed, 6.0),
            (AlignIntersection::Free, 6.0 + 0.5 * GAP),
        ] {
            let [fixed, moved] = aligned(order, both(intersection));
            let joint = measure_surface_edge_continuity(&fixed, UMax, &moved, UMin, 17).unwrap();
            assert!(
                joint.meets(order, limits),
                "{order:?} {intersection:?}: {joint:?}"
            );
            assert_x(&fixed, 3, edge);
            // The fixed surface was level. Its last step now goes up with the other surface.
            let rise = fixed.cv_grid[3][0][2] - fixed.cv_grid[2][0][2];
            assert!(rise > 0.1, "{order:?} {intersection:?}: {rise}");
            assert_eq!(fixed.cv_grid[0], pair().0.cv_grid[0]);
        }
    }
}

#[test]
fn a_weight_in_the_fixed_edge_is_refused() {
    let (mut fixed, moved) = pair();
    let mut weights = vec![vec![1.0; 4]; 4];
    weights[3][1] = 2.0;
    fixed.weights = Some(weights);
    let options = both(AlignIntersection::Free);
    let cause = align_sides((&fixed, UMax), (&moved, UMin), G0Position, options).unwrap_err();
    assert!(cause.contains("expected 1 in each CV"), "{cause}");
}
