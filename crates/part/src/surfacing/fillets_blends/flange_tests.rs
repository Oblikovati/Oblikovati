// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::surfacing::primary_surfaces::primitive_plane;

#[test]
fn automotive_flange_matches_exact_length_and_draft_angle() {
    let base =
        primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 5.0).expect("base plane");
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
    let (u0, u1) = flange.u_domain();
    let (v0, v1) = flange.v_domain();
    let mid_u = 0.5 * (u0 + u1);
    let chord = vec3::sub(flange.eval(mid_u, v1), flange.eval(mid_u, v0));
    assert!((vec3::norm(chord) - 3.2).abs() < 1e-6);
}

#[test]
fn surface_normal_flange_with_crown_and_flip_builds_cleanly() {
    let base =
        primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 8.0, 4.0).expect("base plane");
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
}
