// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn sample_helix() -> SpatialSketchHelix {
    SpatialSketchHelix {
        id: SketchEntityId(10),
        axis_start: [0.0, 0.0, 0.0],
        axis_end: [0.0, 0.0, 3.0],
        start_point: [1.0, 0.0, 0.0],
        diameter: 2.0,
        pitch: 0.6,
        revolutions: 5.0,
        taper_radians: 0.0,
        construction: false,
        endpoints: None,
    }
}

#[test]
fn evaluates_endpoints_and_unit_tangent_for_five_turn_helix() {
    let helix = sample_helix();
    helix.validate().unwrap();
    let (p0, t0) = helix.endpoint(false).unwrap();
    assert!((p0[0] - 1.0).abs() < 1e-12);
    assert!(p0[1].abs() < 1e-12 && p0[2].abs() < 1e-12);
    let expected_len = (TAU * 1.0_f64).hypot(0.6);
    assert!(t0[0].abs() < 1e-12);
    assert!((t0[1] - TAU / expected_len).abs() < 1e-12);
    assert!((t0[2] - 0.6 / expected_len).abs() < 1e-12);

    let (p1, _) = helix.endpoint(true).unwrap();
    assert!((p1[0] - 1.0).abs() < 1e-9);
    assert!(p1[1].abs() < 1e-9);
    assert!((p1[2] - 3.0).abs() < 1e-9);
}

#[test]
fn rejects_invalid_axis_radius_or_taper() {
    let mut bad = sample_helix();
    bad.axis_end = bad.axis_start;
    assert!(bad.validate().is_err());
    let mut bad = sample_helix();
    bad.start_point = [0.0, 0.0, 1.0];
    assert!(bad.validate().is_err());
    let mut bad = sample_helix();
    bad.diameter = 0.0;
    assert!(bad.validate().is_err());
    let mut bad = sample_helix();
    bad.taper_radians = FRAC_PI_2;
    assert!(bad.validate().is_err());
}
