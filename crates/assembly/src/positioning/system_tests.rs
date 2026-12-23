// SPDX-License-Identifier: GPL-2.0-only
//! The rule that ends the rounds of a system without a solution.
use super::Round;

fn round(has_stalled: bool, residual: f64) -> Round {
    Round {
        motions: Default::default(),
        has_stalled,
        residual,
    }
}

#[test]
fn a_stalled_round_without_progress_ends_the_solve() {
    assert!(round(true, 1.0).is_stuck(1.0));
    assert!(round(true, 0.9).is_stuck(1.0));
}

#[test]
fn a_first_round_and_a_round_with_progress_go_on() {
    assert!(!round(true, 1.0).is_stuck(f64::INFINITY));
    assert!(!round(true, 0.1).is_stuck(1.0));
    assert!(!round(false, 1.0).is_stuck(1.0));
}
