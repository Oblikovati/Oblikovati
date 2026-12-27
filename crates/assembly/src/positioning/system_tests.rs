// SPDX-License-Identifier: GPL-2.0-only
//! The rule that ends the rounds of a system without a solution.
use super::Round;

fn round(residual: f64) -> Round {
    Round {
        motions: Default::default(),
        residual,
    }
}

#[test]
fn a_round_without_progress_ends_the_solve() {
    assert!(round(1.0).is_stuck(1.0));
    assert!(round(0.9).is_stuck(1.0));
}

/// Components that go away without an end bring the residual down like 1/n (#4428).
#[test]
fn a_round_with_ever_less_progress_ends_the_solve() {
    let measured = [2.9e-2, 1.56e-2, 1.05e-2];
    assert!(round(measured[1]).is_stuck(measured[0]));
    assert!(round(measured[2]).is_stuck(measured[1]));
}

#[test]
fn a_first_round_and_a_round_with_progress_go_on() {
    assert!(!round(1.0).is_stuck(f64::INFINITY));
    assert!(!round(0.1).is_stuck(1.0));
}
