// SPDX-License-Identifier: GPL-2.0-only
use super::*;

/// The surface `z = bend x²/2 + rate x³/6` at x = 0, turned about the Y axis by `turn` radians.
fn profile(turn: f64, bend: f64, rate: f64) -> SurfaceJet {
    let up = [turn.sin(), 0.0, turn.cos()];
    SurfaceJet {
        first: [[turn.cos(), 0.0, -turn.sin()], [0.0, 1.0, 0.0]],
        second: [scale(up, bend), [0.0; 3], [0.0; 3]],
        third: [scale(up, rate), [0.0; 3], [0.0; 3], [0.0; 3]],
    }
}

const ACROSS: [f64; 3] = [1.0, 0.0, 0.0];

/// Two surfaces with the curvature 0.5 / cm and no difference.
fn smooth() -> JointDifference {
    JointDifference {
        curvatures: [0.5; 2],
        ..JointDifference::default()
    }
}

#[test]
fn each_difference_is_measured_alone() {
    let first = profile(0.0, 0.5, 2.0);
    let compare = |other| JointDifference::between(&first, &other, ACROSS).unwrap();
    assert_eq!(compare(profile(0.0, 0.5, 2.0)), smooth());
    assert_eq!(
        compare(profile(0.0, 0.4, 2.0)).curvature_ratio,
        0.5_f64.mul_add(1.0, -0.4) / 0.5
    );
    assert_eq!(compare(profile(0.0, 0.5, 1.0)).rate_ratio, 0.5);
    let turned = compare(profile(0.1, 0.5, 2.0)).angle_deg;
    assert!((turned - 0.1_f64.to_degrees()).abs() < 1e-9, "{turned}");
}

/// The parameters of the second surface go the other way in V, thus its normal is opposite.
#[test]
fn an_opposite_normal_is_not_a_difference() {
    let mut other = profile(0.0, 0.5, 2.0);
    other.first[1] = [0.0, -1.0, 0.0];
    let found = JointDifference::between(&profile(0.0, 0.5, 2.0), &other, ACROSS);
    assert_eq!(found, Some(smooth()));
}

#[test]
fn the_worst_difference_has_the_larger_of_each_value() {
    let of = |angle_deg, curvature_ratio, rate_ratio| JointDifference {
        angle_deg,
        curvature_ratio,
        rate_ratio,
        curvatures: [curvature_ratio, 0.0],
    };
    assert_eq!(
        of(1.0, 0.2, 0.3).worst(of(0.5, 0.4, 0.1)),
        of(1.0, 0.4, 0.3)
    );
}
