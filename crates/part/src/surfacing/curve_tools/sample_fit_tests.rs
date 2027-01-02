// SPDX-License-Identifier: GPL-2.0-only
//! The number of places of a fit (#4405).
use super::sample_fit::*;

/// A curve with zero curvature at its ends would need 129 places for this bow (#4405).
#[test]
fn a_bow_that_is_round_to_its_ends_needs_few_places() {
    let round = |r: f64| Ok([4.0 * (2.0 * r).cos(), 4.0 * (2.0 * r).sin(), 0.0]);
    let fitted = fit_through(round).expect("fit");
    assert!(
        fitted.control_points.len() <= 33,
        "{}",
        fitted.control_points.len()
    );
    assert!(
        (fitted.curvature(0.0) - 0.25).abs() < 1e-2,
        "{}",
        fitted.curvature(0.0)
    );
}

#[test]
fn a_rule_with_a_step_is_refused() {
    let refusal = fit_through(|r| Ok([r, f64::from(r > 0.51), 0.0])).expect_err("a step");
    assert!(refusal.contains("cm away from its places"), "{refusal}");
}
