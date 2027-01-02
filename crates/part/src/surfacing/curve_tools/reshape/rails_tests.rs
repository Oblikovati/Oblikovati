// SPDX-License-Identifier: GPL-2.0-only
//! A profile on two rails.
use super::{super::test_curves::*, RailTransform, transform_to_rails};
use crate::surfacing::curves::NurbsCurve3D;
use crate::vec3;

/// Two rails along Y, 2 cm apart.
fn rails() -> [NurbsCurve3D; 2] {
    [0.0, 2.0].map(|x| curve(&[[x, -3.0, 0.0], [x, 3.0, 0.0]]))
}

/// An arch in the XZ plane with a chord of 1 cm.
fn arch() -> NurbsCurve3D {
    curve(&[
        [0.5, 1.0, 1.0],
        [0.7, 1.0, 2.0],
        [1.3, 1.0, 2.0],
        [1.5, 1.0, 1.0],
    ])
}

fn moved(source: &NurbsCurve3D, transform: RailTransform) -> Result<NurbsCurve3D, String> {
    let [first, second] = rails();
    transform_to_rails(source, [&first, &second], [None; 2], transform)
}

/// Scenario transform-curve-20.
#[test]
fn rotate_scale_puts_both_ends_on_the_rails_with_two_times_the_size() {
    let made = moved(&arch(), RailTransform::RotateScale).expect("transform");
    assert_at(ends(&made)[0], [0.0, 1.0, 0.0]);
    assert_at(ends(&made)[1], [2.0, 1.0, 0.0]);
    let ratio = made.arc_length(64) / arch().arc_length(64);
    assert!((ratio - 2.0).abs() < 1e-9, "{ratio}");
}

#[test]
fn translate_moves_the_start_and_rotate_also_turns_the_end() {
    let tilted = curve(&[[0.5, 1.0, 1.0], [0.5, 1.0, 2.0]]);
    let shifted = moved(&tilted, RailTransform::Translate).expect("translate");
    assert_at(ends(&shifted)[0], [0.0, 1.0, 0.0]);
    assert_at(ends(&shifted)[1], [0.0, 1.0, 1.0]);
    let turned = moved(&tilted, RailTransform::Rotate).expect("rotate");
    assert_at(ends(&turned)[1], [1.0, 1.0, 0.0]);
}

#[test]
fn the_plane_of_the_profile_contains_the_direction_of_the_rails() {
    let made = moved(&arch(), RailTransform::Translate).expect("transform");
    for point in &made.control_points {
        assert!(point[2].abs() < 1e-9, "{point:?}");
    }
}

#[test]
fn given_parameters_replace_the_nearest_places() {
    let [first, second] = rails();
    let places = [Some(0.5), Some(1.0)];
    let scale = RailTransform::RotateScale;
    let made = transform_to_rails(&arch(), [&first, &second], places, scale).expect("transform");
    assert_at(ends(&made)[0], [0.0, 0.0, 0.0]);
    assert_at(ends(&made)[1], [2.0, 3.0, 0.0]);
}

#[test]
fn opposite_rails_one_place_and_a_wrong_parameter_are_refused() {
    let [first, second] = rails();
    let back = crate::surfacing::curve_tools::reverse_curve(&second);
    let try_with = |other: &NurbsCurve3D, at| {
        transform_to_rails(
            &arch(),
            [&first, other],
            [None, at],
            RailTransform::Translate,
        )
    };
    let twist = try_with(&back, None).expect_err("opposite rails");
    assert!(
        twist.starts_with("Twist is undefined for these rails"),
        "{twist}"
    );
    let same = first.clone();
    assert!(try_with(&same, Some(2.0 / 3.0)).is_err());
    assert!(
        try_with(&second, Some(1.5))
            .expect_err("range")
            .contains("1.5")
    );
    assert!(vec3::dist(ends(&arch())[0], ends(&arch())[1]) > 0.9);
}
