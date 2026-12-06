// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::surfacing::primary_surfaces::primitive_sphere;

#[test]
fn sphere_curvature_is_constant_and_horizon_exists() {
    let sphere = primitive_sphere([0.0; 3], 10.0).unwrap();
    let markers = evaluate_min_max_curvature(&sphere, 15, 15);
    assert_eq!(markers.len(), 1);
    assert_eq!(markers[0].label, "constant");
    let horizon = extract_horizon_cos(&sphere, [0.0, 0.0, 1.0]);
    assert_eq!(horizon.len(), 1);
}

#[test]
fn plane_deviation_detects_signed_crossing() {
    let dev = evaluate_points_to_plane(
        &[[0.0, 0.0, -5.0], [0.0, 0.0, 5.0]],
        [0.0; 3],
        [0.0, 0.0, 1.0],
    );
    assert!(dev.min_signed < 0.0 && dev.max_signed > 0.0);
    assert!((dev.max_abs - 5.0).abs() < 1e-9);
}
