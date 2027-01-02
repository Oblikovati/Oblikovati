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
        clockwise: false,
        start_angle_radians: 0.0,
        construction: false,
        endpoints: None,
        variation: Default::default(),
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
    let mut bad = sample_helix();
    bad.start_angle_radians = f64::NAN;
    assert!(bad.validate().is_err());
}

#[test]
fn clockwise_reverses_winding_and_start_angle_rotates_azimuth() {
    let ccw = sample_helix();
    let mut cw = ccw.clone();
    cw.clockwise = true;
    let p_ccw = ccw.point_at(0.25).unwrap();
    let p_cw = cw.point_at(0.25).unwrap();
    assert!((p_ccw[1] - 1.0).abs() < 1e-12, "CCW +X -> +Y: {p_ccw:?}");
    assert!((p_cw[1] + 1.0).abs() < 1e-12, "CW +X -> -Y: {p_cw:?}");
    let t_ccw = ccw.tangent_at(0.0).unwrap();
    let t_cw = cw.tangent_at(0.0).unwrap();
    assert!(t_ccw[1] > 0.0 && t_cw[1] < 0.0);
    assert!((t_ccw[2] - t_cw[2]).abs() < 1e-12);

    let mut shifted = ccw.clone();
    shifted.start_angle_radians = FRAC_PI_2;
    let p0 = shifted.point_at(0.0).unwrap();
    assert!(p0[0].abs() < 1e-12 && (p0[1] - 1.0).abs() < 1e-12 && p0[2].abs() < 1e-12);
    assert!(!ccw.same_recipe(&cw));
    assert!(!ccw.same_recipe(&shifted));
}

#[test]
fn deserializes_legacy_helix_without_clockwise_or_start_angle() {
    let raw = r#"{
        "id": 10,
        "axis_start": [0.0, 0.0, 0.0],
        "axis_end": [0.0, 0.0, 3.0],
        "start_point": [1.0, 0.0, 0.0],
        "diameter": 2.0,
        "pitch": 0.6,
        "revolutions": 5.0
    }"#;
    let parsed: SpatialSketchHelix = serde_json::from_str(raw).unwrap();
    assert!(!parsed.clockwise);
    assert_eq!(parsed.start_angle_radians, 0.0);
    parsed.validate().unwrap();
}
