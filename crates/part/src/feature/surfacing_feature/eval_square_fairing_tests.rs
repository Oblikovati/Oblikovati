// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for polyharmonic interior CV displacement fairing (#4251).

use super::{fair_interior_deltas, fair_interior_deltas_with_budget};
use crate::tolerances::FINE_NUMERIC_TOL;

#[test]
fn harmonic_fairing_propagates_clamped_strip_without_disturbing_fixed_poles() {
    let n = 7;
    let mut fixed = vec![vec![false; n]; n];
    let mut delta = vec![vec![[0.0; 3]; n]; n];
    for iu in 0..n {
        for iv in 0..n {
            if iu <= 1 || iu + 2 >= n || iv <= 1 || iv + 2 >= n {
                fixed[iu][iv] = true;
                if iu > 0 && iu + 1 < n && iv > 0 && iv + 1 < n {
                    delta[iu][iv] = [0.0, 0.0, 2.0];
                }
            }
        }
    }
    fair_interior_deltas(&fixed, &mut delta, 1).expect("harmonic direct solve");
    assert!((delta[3][3][2] - 2.0).abs() < 1e-12);
    assert_eq!(delta[0][3], [0.0; 3]);
    assert_eq!(delta[1][3], [0.0, 0.0, 2.0]);
}

#[test]
fn biharmonic_fairing_reproduces_quadratic_dome_and_handles_free_border_side() {
    let n = 11;
    let quad = |iu: usize, iv: usize| {
        let u = iu as f64 / (n - 1) as f64;
        let v = iv as f64 / (n - 1) as f64;
        4.0 * u * (1.0 - u) + 4.0 * v * (1.0 - v)
    };
    let mut fixed = vec![vec![false; n]; n];
    let mut delta = vec![vec![[0.0; 3]; n]; n];
    for iu in 0..n {
        for iv in 0..n {
            if iu <= 2 || iu + 3 >= n || iv <= 2 || iv + 3 >= n {
                fixed[iu][iv] = true;
                delta[iu][iv] = [0.0, 0.0, quad(iu, iv)];
            }
        }
    }
    fair_interior_deltas(&fixed, &mut delta, 2).expect("biharmonic direct solve");
    assert!((delta[5][5][2] - quad(5, 5)).abs() < 1e-11);

    // Also verify a mixed grid where one border is free (G0) so dist-1 nodes use harmonic stencil.
    let mut mixed_fixed = vec![vec![false; 7]; 7];
    let mut mixed_delta = vec![vec![[0.0; 3]; 7]; 7];
    for iu in 0..7 {
        for iv in 0..7 {
            if iu == 0 || iu == 6 || iv == 0 || iv == 6 || iu >= 4 {
                mixed_fixed[iu][iv] = true;
                mixed_delta[iu][iv] = [0.0, 0.0, if (4..6).contains(&iu) { 1.0 } else { 0.0 }];
            }
        }
    }
    fair_interior_deltas(&mixed_fixed, &mut mixed_delta, 2).expect("mixed direct solve");
    assert!(mixed_delta[2][3][2].is_finite() && mixed_delta[2][3][2] > 0.0);
}

#[test]
fn large_interior_grid_converges_certified_for_harmonic_and_biharmonic() {
    let n = 20;
    let mut fixed = vec![vec![false; n]; n];
    let mut delta = vec![vec![[0.0; 3]; n]; n];
    for i in 0..n {
        for j in 0..n {
            if i == 0 || i + 1 == n || j == 0 || j + 1 == n {
                fixed[i][j] = true;
                delta[i][j] = [0.0, 0.0, 1.0];
            }
        }
    }
    fair_interior_deltas(&fixed, &mut delta, 1).expect("large harmonic iterative solve");
    assert!((delta[10][10][2] - 1.0).abs() < 1e-7);

    // Large biharmonic grid (23x23 -> 17x17 = 289 > 256 interior vars) must preserve biharmonic
    // thin-plate quadratic dome reproduction without downgrading to harmonic relaxation.
    let m = 23;
    let quad = |iu: usize, iv: usize| {
        let u = iu as f64 / (m - 1) as f64;
        let v = iv as f64 / (m - 1) as f64;
        4.0 * u * (1.0 - u) + 4.0 * v * (1.0 - v)
    };
    let mut bi_fixed = vec![vec![false; m]; m];
    let mut bi_delta = vec![vec![[0.0; 3]; m]; m];
    for iu in 0..m {
        for iv in 0..m {
            if iu <= 2 || iu + 3 >= m || iv <= 2 || iv + 3 >= m {
                bi_fixed[iu][iv] = true;
                bi_delta[iu][iv] = [0.0, 0.0, quad(iu, iv)];
            }
        }
    }
    fair_interior_deltas(&bi_fixed, &mut bi_delta, 2).expect("large biharmonic iterative solve");
    assert!(
        (bi_delta[11][11][2] - quad(11, 11)).abs() < 1e-5,
        "biharmonic dome center={}, expected {}",
        bi_delta[11][11][2],
        quad(11, 11)
    );
}

#[test]
fn large_interior_grid_reports_error_when_iteration_budget_exhausted() {
    let n = 20;
    let mut fixed = vec![vec![false; n]; n];
    let mut delta = vec![vec![[0.0; 3]; n]; n];
    for i in 0..n {
        for j in 0..n {
            if i == 0 || i + 1 == n || j == 0 || j + 1 == n {
                fixed[i][j] = true;
                delta[i][j] = [0.0, 0.0, 1.0];
            }
        }
    }
    let err = fair_interior_deltas_with_budget(&fixed, &mut delta, 1, 2, FINE_NUMERIC_TOL)
        .expect_err("exhausted budget must return error");
    assert!(err.contains("harmonic"), "err={err}");
    assert!(err.contains("324"), "err={err}");
    assert!(err.contains("2 iters"), "err={err}");
}
