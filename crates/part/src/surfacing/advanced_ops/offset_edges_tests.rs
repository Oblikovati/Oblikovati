// SPDX-License-Identifier: GPL-2.0-only
//! The fit of the edges keeps the corners and the interior (#4405).

use super::*;

/// A flat 3 x 3 pole net over 1 x 1 cm, with these weights.
fn flat(weights: Option<Vec<Vec<f64>>>) -> NurbsSurfacePatch {
    let place = |i: usize| i as f64 / 2.0;
    let row = |i: usize| (0..3).map(|j| [place(i), place(j), 0.0]).collect();
    let knots = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    let poles = (0..3).map(row).collect();
    NurbsSurfacePatch::new(2, 2, knots.clone(), knots, poles, weights).expect("a net")
}

#[test]
fn an_edge_that_the_structure_can_have_becomes_exact() {
    let weights = vec![vec![1.0, 2.0, 1.0], vec![1.0; 3], vec![1.0, 2.0, 1.0]];
    for weights in [None, Some(weights)] {
        let mut wanted = flat(weights.clone());
        for (i, j) in [(0, 1), (1, 0), (1, 2), (2, 1)] {
            wanted.cv_grid[i][j][2] = 0.3;
        }
        let fitted = with_accurate_edges(flat(weights), &|u, v| Ok(wanted.eval(u, v)));
        let fitted = fitted.expect("a fit");
        for (row, expected) in fitted.cv_grid.iter().zip(&wanted.cv_grid) {
            for (pole, expected) in row.iter().zip(expected) {
                assert!(vec3::dist(*pole, *expected) < 1e-9, "{pole:?} {expected:?}");
            }
        }
    }
}

#[test]
fn an_edge_with_two_poles_stays() {
    let edge = EdgeCurve::new(1, &[0.0, 0.0, 1.0, 1.0], None);
    let poles = vec![[0.0; 3], [1.0, 0.0, 0.0]];
    let fitted = edge.fitted(poles.clone(), &|_| Ok([9.0; 3]));
    assert_eq!(fitted.expect("no free pole"), poles);
}
