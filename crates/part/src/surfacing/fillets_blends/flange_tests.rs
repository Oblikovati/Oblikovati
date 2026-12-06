// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::surfacing::primary_surfaces::primitive_plane;
use std::f64::consts::PI;

#[test]
fn automotive_flange_matches_exact_length_and_draft_angle() {
    let base = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 5.0)
        .expect("base plane");
    let spec = FlangeSpec {
        base_surface: base,
        edge: SurfaceEdgeSide::VMax,
        direction: FlangeDirection::PullDirection([0.0, 0.0, 1.0]),
        draft_angle_deg: 12.5,
        length: 3.2,
        crown: 0.0,
        flip: false,
    };
    let flange = spec.build().expect("flange");
    let metrics = verify_flange_metrics(&flange, &spec, 12).expect("metrics");
    assert!(metrics.max_edge_gap_mm < 1e-6, "{metrics:?}");
    assert!(metrics.max_length_error_cm < 1e-6, "{metrics:?}");
    assert!(metrics.max_draft_angle_error_deg < 1e-6, "{metrics:?}");
}

#[test]
fn surface_normal_flange_with_crown_and_flip_builds_cleanly() {
    let base = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 8.0, 4.0)
        .expect("base plane");
    let spec = FlangeSpec {
        base_surface: base,
        edge: SurfaceEdgeSide::UMax,
        direction: FlangeDirection::SurfaceNormal,
        draft_angle_deg: 7.0,
        length: 2.5,
        crown: 0.25,
        flip: true,
    };
    let flange = spec.build().expect("crowned flange");
    assert_eq!(flange.v_degree, 2);
    let metrics = verify_flange_metrics(&flange, &spec, 8).expect("metrics");
    assert!(metrics.max_edge_gap_mm < 1e-6, "{metrics:?}");
    assert!(metrics.max_length_error_cm < 1e-6, "{metrics:?}");
    assert!(metrics.max_draft_angle_error_deg < 1e-6, "{metrics:?}");
}

#[test]
fn tube_flange_maintains_constant_radius_along_curved_spine() {
    let spine = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [3.0, 1.5, 0.5],
            [6.0, 1.5, 1.0],
            [9.0, 0.0, 1.5],
        ],
        None,
    )
    .expect("spine");
    let spec = TubeFlangeSpec {
        spine: spine.clone(),
        radius: 0.8,
        start_angle_rad: 0.0,
        sweep_angle_rad: PI,
        samples: 11,
    };
    let tube = spec.build().expect("tube flange");
    // Verify exact radius at mid-station along the spine.
    let center = spine.eval(0.5);
    for i in 0..=8 {
        let u = i as f64 / 8.0;
        let p = tube.eval(u, 0.5);
        let r = vec3::dist(p, center);
        assert!((r - 0.8).abs() < 1e-3, "tube radius {r} != 0.8 at u={u}");
    }
}
