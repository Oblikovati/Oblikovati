// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn continuity_degree_and_tolerance_defaults_match_spec() {
    assert_eq!(ContinuityOrder::G0Position.minimum_cross_degree(), 1);
    assert_eq!(ContinuityOrder::G1Tangent.minimum_cross_degree(), 3);
    assert_eq!(ContinuityOrder::G2Curvature.minimum_cross_degree(), 5);
    assert_eq!(ContinuityOrder::G3CurvatureRate.minimum_cross_degree(), 7);

    let tol = ClassAContinuityTolerances::default();
    assert!(tol.passes_g0(0.01));
    assert!(!tol.passes_g0(0.011));
    assert!(tol.passes_g1(0.1));
    assert!(!tol.passes_g1(0.15));
}
