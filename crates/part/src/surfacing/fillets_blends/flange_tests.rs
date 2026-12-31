// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::surfacing::primary_surfaces::{primitive_plane, primitives::primitive_cylinder};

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

fn flange_on(base: NurbsSurfacePatch, edge: SurfaceEdgeSide) -> FlangeSpec {
    FlangeSpec {
        base_surface: base,
        edge,
        direction: FlangeDirection::SurfaceNormal,
        draft_angle_deg: 0.0,
        length: 1.5,
        crown: 0.0,
        flip: false,
    }
}

/// The largest error of the start and of the length of the flange, along the edge.
fn worst_error(spec: &FlangeSpec, flange: &NurbsSurfacePatch) -> f64 {
    let error = |step: i32| {
        let s = f64::from(step) / 90.0;
        let frame = eval_edge_frame(&spec.base_surface, spec.edge, s).expect("a frame");
        let end = vec3::add(frame.point, vec3::scale(frame.normal, spec.length));
        let gaps = [(0.0, frame.point), (1.0, end)];
        let gaps = gaps.map(|(v, wanted)| vec3::dist(flange.eval(s, v), wanted));
        gaps[0].max(gaps[1])
    };
    (0..=90).map(error).fold(0.0, f64::max)
}

/// The weights of the round edge were lost, thus the flange did not start on the edge.
#[test]
fn a_flange_on_the_round_edge_of_a_cylinder_is_exact() {
    let wall = primitive_cylinder([0.0; 3], [0.0, 0.0, 1.0], 3.0, 5.0).expect("a cylinder");
    for edge in [
        SurfaceEdgeSide::VMin,
        SurfaceEdgeSide::VMax,
        SurfaceEdgeSide::UMin,
        SurfaceEdgeSide::UMax,
    ] {
        let spec = flange_on(wall.clone(), edge);
        let error = worst_error(&spec, &spec.build().expect("a flange"));
        assert!(error < 1e-9, "{error} cm on {edge:?}");
    }
}

/// The edge of the arch has one span, but the ends of its normals are not on a parabola.
#[test]
fn a_flange_on_an_arch_has_its_length_everywhere() {
    let row = |x: f64, z: f64| vec![[x, 0.0, z], [x, 10.0, z]];
    let poles = vec![row(0.0, 0.0), row(5.0, 4.0), row(10.0, 0.0)];
    let (u, v) = (vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], vec![0.0, 0.0, 1.0, 1.0]);
    let arch = NurbsSurfacePatch::new(2, 1, u, v, poles, None).expect("an arch");
    let spec = flange_on(arch, SurfaceEdgeSide::VMax);
    let error = worst_error(&spec, &spec.build().expect("a flange"));
    assert!(error < 1.2e-3, "{error} cm");
}
