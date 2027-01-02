// SPDX-License-Identifier: GPL-2.0-only
//! A stretch scales the curve about the end that stays.
use super::{super::test_curves::*, stretch_curve};

/// Scenario curve-stretch-20.
#[test]
fn a_line_becomes_two_times_as_long() {
    let line = curve(&[[0.0; 3], [1.0, 0.0, 0.0]]);
    let longer = stretch_curve(&line, false, [2.0, 0.0, 0.0], false).expect("stretch");
    assert_eq!(ends(&longer), [[0.0; 3], [2.0, 0.0, 0.0]]);
    assert_eq!(longer.knots, line.knots);
}

#[test]
fn the_form_turns_with_the_moved_start() {
    let longer = stretch_curve(&bow(), true, [3.0, 6.0, 0.0], false).expect("stretch");
    assert_at(ends(&longer)[0], [3.0, 6.0, 0.0]);
    assert_at(ends(&longer)[1], [3.0, 0.0, 0.0]);
    let (before, after) = (bow().arc_length(64), longer.arc_length(64));
    assert!((after - 2.0 * before).abs() < 1e-9, "{before} {after}");
}

#[test]
fn a_floating_curve_gets_a_longer_parameter_range() {
    let longer = stretch_curve(&bow(), false, [6.0, 0.0, 0.0], true).expect("stretch");
    assert_eq!(longer.domain(), (0.0, 2.0));
    assert_at(
        longer.eval(1.0),
        stretch_curve(&bow(), false, [6.0, 0.0, 0.0], false)
            .expect("same")
            .eval(0.5),
    );
}

#[test]
fn a_stretch_to_the_other_end_and_a_closed_curve_are_refused() {
    let closed = curve(&[[0.0; 3], [1.0, 1.0, 0.0], [2.0, -1.0, 0.0], [0.0; 3]]);
    for refused in [
        stretch_curve(&bow(), false, [0.0; 3], false),
        stretch_curve(&closed, false, [1.0; 3], false),
    ] {
        assert!(refused.expect_err("refused").contains("expected"));
    }
}
