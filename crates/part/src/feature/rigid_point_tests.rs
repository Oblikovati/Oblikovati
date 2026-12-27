// SPDX-License-Identifier: GPL-2.0-only
use crate::feature::move_body::ResolvedBodyMotion;

fn assert_near(actual: [f64; 3], expected: [f64; 3]) {
    let is_near = |(a, b): (f64, f64)| (a - b).abs() < 1e-12; // tol:test
    assert!(
        actual.into_iter().zip(expected).all(is_near),
        "{actual:?} != {expected:?}"
    );
}

#[test]
fn a_motion_without_a_turn_follows_the_circle_of_its_base() {
    let turn = ResolvedBodyMotion::Rotation {
        origin: [0.0; 3],
        direction: [0.0, 0.0, 1.0],
        radians: std::f64::consts::PI,
    };
    let followed = turn.without_turn([3.0, 0.0, 0.0]);
    assert_near(followed.moved([4.0, 0.0, 0.0]), [-2.0, 0.0, 0.0]);
    let on_the_axis = turn.without_turn([0.0, 0.0, 2.0]);
    assert_near(on_the_axis.moved([4.0, 0.0, 0.0]), [-4.0, 0.0, 0.0]);
}

/// The boundary of a pattern did not turn the point of an occurrence (#4432).
#[test]
fn each_motion_moves_a_point() {
    let turn = ResolvedBodyMotion::Rotation {
        origin: [1.0, 0.0, 0.0],
        direction: [0.0, 0.0, 2.0],
        radians: std::f64::consts::FRAC_PI_2,
    };
    assert_near(turn.moved([2.0, 0.0, 5.0]), [1.0, 1.0, 5.0]);
    let step = ResolvedBodyMotion::Translation([1.0, 2.0, 3.0]);
    assert_near(step.moved([1.0; 3]), [2.0, 3.0, 4.0]);
    let mirror = ResolvedBodyMotion::Reflection {
        origin: [0.0, 1.0, 0.0],
        normal: [0.0, 3.0, 0.0],
    };
    assert_near(mirror.moved([4.0, 3.0, 0.0]), [4.0, -1.0, 0.0]);
}
