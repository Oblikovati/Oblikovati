// SPDX-License-Identifier: GPL-2.0-only
use super::*;
#[test]
fn native_fit_tangent_follows_a_straight_line_and_refuses_invalid_inputs() {
    let points = [[0., 0.], [1., 0.], [2., 0.], [3., 0.]];
    let kind = SketchSplineKind::Fit {
        method: SPLINE_FIT_SMOOTH,
    };
    let tangent = natural_fit_tangent(&points, false, 1, kind).unwrap();
    assert!(tangent[0] > 0.);
    assert!(tangent[1].abs() < 1e-12);
    assert!(natural_fit_tangent(&points, false, 4, kind).is_err());
    assert!(natural_fit_tangent(&points, false, 1, SketchSplineKind::Control).is_err());
}
