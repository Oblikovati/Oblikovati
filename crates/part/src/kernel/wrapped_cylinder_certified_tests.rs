// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for certified wrapped-cylinder request normalization.

use super::*;
use martensite_tkbo::profile_extrusion::{
    PlanarProofWorkLimit, ProfileCurveId, ProfilePlane, ProfileVertex, ProfileVertexId,
};
use martensite_tksketch::surface_sketch::{NormalSense, WrappedNormalOptions};

fn sample_request(chart_origin: f64) -> WrappedNormalRequest {
    WrappedNormalRequest {
        profile: SketchProfile {
            plane: ProfilePlane::world_xy(),
            vertices: vec![ProfileVertex {
                id: ProfileVertexId(1),
                point: [1.5, 5.0],
            }],
            curves: vec![ProfileCurve::Circle {
                id: ProfileCurveId(1),
                center: [2.0, 6.0],
                radius: 0.5,
            }],
        },
        selections: Vec::new(),
        support: CylinderSupport {
            origin: [0.0, 0.0, 0.0],
            axis: [0.0, 0.0, 1.0],
            radial: [1.0, 0.0, 0.0],
            radius: 10.0,
            chart_origin,
            normal: NormalSense::Outward,
        },
        depths: [0.0, 2.0],
        options: WrappedNormalOptions {
            spatial_error: crate::tolerances::PLANARITY_SEW_TOL,
            planar_work: PlanarProofWorkLimit::CurrentDefault,
            maximum_fit_level: 8,
            volume: WrappedVolumePolicy::Refuse(crate::tolerances::SWEEP_ANGULAR_TOL),
        },
    }
}

#[test]
fn normalize_preserves_zero_seam_bit_for_bit_and_shifts_nonzero_seam() {
    let zero = sample_request(0.0);
    let norm_zero = normalize_certified_request(&zero);
    assert_eq!(
        norm_zero.profile.vertices[0].point[0].to_bits(),
        1.5_f64.to_bits()
    );
    assert_eq!(norm_zero.support.chart_origin, 0.0);

    let shifted = normalize_certified_request(&sample_request(0.25));
    assert_eq!(shifted.support.chart_origin, 0.0);
    assert!(
        (shifted.profile.vertices[0].point[0] - 4.0).abs()
            < crate::tolerances::STRICT_GEOMETRIC_TOL
    );
}
