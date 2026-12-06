// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use martensite_tkmath::gp::{Axis2, Circle3, Direction3, Point3};
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeEdge;

#[test]
fn truncated_circle_samples_stay_in_range() {
    let axes = Axis2::new(
        Point3::new(0., 0., 0.),
        Direction3::new(0., 0., 1.).unwrap(),
    )
    .unwrap();
    let edge: Shape = BRepBuilderAPIMakeEdge::from_circ(Circle3::new(axes, 2.).unwrap())
        .unwrap()
        .edge()
        .unwrap()
        .into();
    let range = [std::f64::consts::FRAC_PI_2, std::f64::consts::PI.next_up()];
    let parameters = curve_parameters(&edge, range, 0.1).unwrap();
    assert_eq!(parameters.first(), Some(&range[0]));
    assert_eq!(parameters.last(), Some(&range[1]));
    assert!(
        parameters
            .iter()
            .all(|&parameter| (range[0]..=range[1]).contains(&parameter)),
        "{parameters:?}"
    );
}

#[test]
fn endpoint_normalization_refuses_invalid_sampling() {
    assert!(canonicalize_sample_endpoints(&mut [0., 2., 1.], [0., 1.]).is_err());
    assert!(canonicalize_sample_endpoints(&mut [0., -0.1, 1.], [0., 1.]).is_err());
    assert!(canonicalize_sample_endpoints(&mut [0., 0.5, 1.1], [0., 1.]).is_err());
    assert!(canonicalize_sample_endpoints(&mut [0., f64::NAN, 1.], [0., 1.]).is_err());
    assert!(canonicalize_sample_endpoints(&mut [0., f64::INFINITY, 1.], [0., 1.]).is_err());
    assert!(canonicalize_sample_endpoints(&mut [0., 1.], [1., 0.]).is_err());
}

#[test]
fn endpoint_normalization_preserves_exact_negative_bounds() {
    let range = [-3.0_f64, -1.0_f64];
    let mut parameters = [range[0].next_down(), -2., range[1].next_up()];
    canonicalize_sample_endpoints(&mut parameters, range).unwrap();
    assert_eq!(parameters, [-3., -2., -1.]);
}

#[test]
fn circle_sampling_tracks_requested_deflection() {
    let axes = Axis2::new(
        Point3::new(0., 0., 0.),
        Direction3::new(0., 0., 1.).unwrap(),
    )
    .unwrap();
    let edge: Shape = BRepBuilderAPIMakeEdge::from_circ(Circle3::new(axes, 2.).unwrap())
        .unwrap()
        .edge()
        .unwrap()
        .into();
    let coarse = curve_parameters(&edge, [0., std::f64::consts::TAU], 0.1).unwrap();
    let fine = curve_parameters(&edge, [0., std::f64::consts::TAU], 0.01).unwrap();
    assert!(fine.len() > coarse.len());
    for pair in fine.windows(2) {
        let sag = 2. * (1. - ((pair[1] - pair[0]) / 2.).cos());
        assert!(sag <= 0.01, "circle sag {sag}");
    }
    for invalid in [0., -1., f64::NAN, f64::INFINITY, 1e-100] {
        assert!(curve_parameters(&edge, [0., std::f64::consts::TAU], invalid).is_err());
    }
    for range in [[f64::NAN, 1.], [0., f64::INFINITY], [1., 0.]] {
        assert!(curve_parameters(&edge, range, 0.1).is_err());
    }
}
