// SPDX-License-Identifier: GPL-2.0-only
use super::*;

/// A line along X and then along Y, whose second curve is stored from its end.
fn corner() -> Vec<NurbsCurve3D> {
    let line = |start, end| NurbsCurve3D::from_cvs(1, vec![start, end], None).unwrap();
    vec![
        line([0.0; 3], [3.0, 0.0, 0.0]),
        line([3.0, 1.0, 0.0], [3.0, 0.0, 0.0]),
    ]
}

#[test]
fn a_line_of_two_curves_knows_its_joint_and_its_directions() {
    let curves = corner();
    let line = ContactLine::new(&curves).unwrap();
    assert_eq!(line.direction(0.5), Some([1.0, 0.0, 0.0]));
    assert_eq!(line.direction(1.5), Some([0.0, 1.0, 0.0]));
    assert!(
        (line.joints()[0] - 0.75).abs() < 1e-12,
        "{:?}",
        line.joints()
    );
    let (index, turn) = line.sharpest_joint().unwrap();
    assert!(index == 1 && (turn - 90.0).abs() < 1e-9, "{turn}");
    assert!(
        ContactLine::new(&curves[..1])
            .unwrap()
            .sharpest_joint()
            .is_none()
    );
}

#[test]
fn the_nearest_place_is_a_fraction_of_the_length() {
    let curves = corner();
    let line = ContactLine::new(&curves).unwrap();
    for (point, wanted) in [
        ([1.1, 0.0, 2.0], 0.275),
        ([5.0, 0.37, 0.0], 0.8425),
        ([-1.0, 0.0, 0.0], 0.0),
    ] {
        let found = line.nearest_length(point);
        assert!((found - wanted).abs() < 1e-7, "{found} {wanted}");
    }
}
