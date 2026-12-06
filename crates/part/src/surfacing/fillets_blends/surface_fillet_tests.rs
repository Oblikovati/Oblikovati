// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for Class-A surface fillets, variable-radius laws, support trimming,
//! multi-face shell edge fillets, and styled corner blends (Milestone M49, #4252, #4261).

use super::super::{
    primary_surfaces::{NurbsSurfacePatch, primitive_plane},
    tool_contract::{ClassAContinuityTolerances, ContinuityOrder},
};
use super::{
    CornerBlendStyle, CornerBoundary, CornerFadeOut, CornerOptionBoundary, CornerOptionSpec,
    FilletRadiusLaw, FilletTrimType, ShellEdgeFilletSpec, SurfaceEdgeSide, SurfaceFilletMode,
    SurfaceFilletSpec, build_corner_blend_styled, build_shell_edge_fillet, find_shell_shared_edges,
    verify_corner_blend_styled, verify_fillet_contact,
};
use crate::vec3;

const GEOM_EPS: f64 = 1e-12;

fn orthogonal_planes() -> (NurbsSurfacePatch, NurbsSurfacePatch) {
    let plane_a =
        primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 6.0).expect("plane_a");
    let plane_b =
        primitive_plane([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], 6.0, 10.0).expect("plane_b");
    (plane_a, plane_b)
}

fn base_fillet_spec(
    plane_a: NurbsSurfacePatch,
    plane_b: NurbsSurfacePatch,
    mode: SurfaceFilletMode,
    radius: f64,
) -> SurfaceFilletSpec {
    SurfaceFilletSpec {
        surface_a: plane_a,
        surface_b: plane_b,
        mode,
        radius,
        radius_law: None,
        form_factor: 1.0,
        continuity: if mode == SurfaceFilletMode::G2Curvature {
            ContinuityOrder::G2Curvature
        } else {
            ContinuityOrder::G1Tangent
        },
        trim_type: FilletTrimType::None,
        flip_normal_a: false,
        flip_normal_b: false,
        u_samples: 5,
    }
}

#[test]
fn circular_fillet_has_exact_radius_and_g1_contact() {
    let (plane_a, plane_b) = orthogonal_planes();
    let fillet = base_fillet_spec(
        plane_a.clone(),
        plane_b.clone(),
        SurfaceFilletMode::Circular,
        1.5,
    )
    .build()
    .expect("circular fillet");
    assert_eq!(fillet.v_degree, 2);
    assert!(fillet.weights.is_some());

    for i in 0..=8 {
        let u = i as f64 / 8.0;
        for j in 0..=8 {
            let v = j as f64 / 8.0;
            let p = fillet.eval(u, v);
            let dist = ((p[1] - 1.5).powi(2) + (p[2] - 1.5).powi(2)).sqrt();
            assert!((dist - 1.5).abs() < 1e-6, "radius mismatch: {dist}");
        }
    }
    let report = verify_fillet_contact(&fillet, &plane_a, &plane_b, 10).expect("contact");
    assert!(
        report.satisfies_g1(ClassAContinuityTolerances::default()),
        "{report:?}"
    );
}

#[test]
fn g1_tangent_chordal_and_g2_fillets_satisfy_contact_tangency() {
    let (plane_a, plane_b) = orthogonal_planes();
    let tol = ClassAContinuityTolerances::default();

    let g1 = base_fillet_spec(
        plane_a.clone(),
        plane_b.clone(),
        SurfaceFilletMode::G1Tangent,
        1.5,
    )
    .build()
    .expect("g1 tangent");
    assert_eq!(g1.v_degree, 3);
    assert!(g1.weights.is_none());
    let rep_g1 = verify_fillet_contact(&g1, &plane_a, &plane_b, 10).expect("g1 contact");
    assert!(rep_g1.satisfies_g1(tol), "{rep_g1:?}");

    let chordal = base_fillet_spec(
        plane_a.clone(),
        plane_b.clone(),
        SurfaceFilletMode::Chordal,
        2.0,
    )
    .build()
    .expect("chordal");
    let chord = vec3::dist(chordal.eval(0.5, 0.0), chordal.eval(0.5, 1.0));
    assert!((chord - 2.0).abs() < 1e-5, "chord width {chord} != 2.0");

    let g2 = base_fillet_spec(
        plane_a.clone(),
        plane_b.clone(),
        SurfaceFilletMode::G2Curvature,
        1.5,
    )
    .build()
    .expect("g2");
    assert_eq!(g2.v_degree, 5);
    let rep_g2 = verify_fillet_contact(&g2, &plane_a, &plane_b, 10).expect("g2 contact");
    assert!(rep_g2.satisfies_g1(tol), "{rep_g2:?}");
}

#[test]
fn variable_radius_linear_and_multi_station_fillets_track_radius_law() {
    let (plane_a, plane_b) = orthogonal_planes();
    let tol = ClassAContinuityTolerances::default();

    let mut linear_spec = base_fillet_spec(
        plane_a.clone(),
        plane_b.clone(),
        SurfaceFilletMode::Circular,
        1.0,
    );
    linear_spec.radius_law = Some(FilletRadiusLaw::Linear {
        start: 0.5,
        end: 1.5,
    });
    linear_spec.u_samples = 9;
    let linear_fillet = linear_spec.build().expect("linear variable fillet");
    assert!((linear_fillet.eval(0.0, 0.0)[1] - 0.5).abs() < 1e-5);
    assert!((linear_fillet.eval(0.5, 0.0)[1] - 1.0).abs() < 1e-5);
    assert!((linear_fillet.eval(1.0, 0.0)[1] - 1.5).abs() < 1e-5);
    assert!(
        verify_fillet_contact(&linear_fillet, &plane_a, &plane_b, 10)
            .expect("linear contact")
            .satisfies_g1(tol)
    );

    let multi_law = FilletRadiusLaw::MultiStation(vec![(0.0, 0.6), (0.5, 1.4), (1.0, 0.8)]);
    multi_law.validate().expect("multi law valid");
    assert!((multi_law.eval(0.0) - 0.6).abs() < 1e-12);
    assert!((multi_law.eval(0.5) - 1.4).abs() < 1e-12);
    assert!((multi_law.eval(1.0) - 0.8).abs() < 1e-12);
    assert!(multi_law.eval(0.25) > 0.6 && multi_law.eval(0.25) < 1.4);

    let mut multi_spec = base_fillet_spec(
        plane_a.clone(),
        plane_b.clone(),
        SurfaceFilletMode::G1Tangent,
        1.0,
    );
    multi_spec.radius_law = Some(multi_law);
    multi_spec.u_samples = 9;
    let multi_fillet = multi_spec.build().expect("multi-station fillet");
    assert!(
        verify_fillet_contact(&multi_fillet, &plane_a, &plane_b, 10)
            .expect("multi contact")
            .satisfies_g1(tol)
    );
}

#[test]
fn fillet_trim_types_automatic_manual_and_none_work_as_specified() {
    let (plane_a, plane_b) = orthogonal_planes();

    let mut auto_spec = base_fillet_spec(
        plane_a.clone(),
        plane_b.clone(),
        SurfaceFilletMode::Circular,
        1.5,
    );
    auto_spec.trim_type = FilletTrimType::Automatic;
    let auto_res = auto_spec.build_with_trim().expect("auto trim");
    assert!(auto_res.trimmed_surface_a.is_some());
    assert!(auto_res.trimmed_surface_b.is_some());
    let cos_a = auto_res.contact_cos_a.as_ref().expect("cos_a");
    let cos_b = auto_res.contact_cos_b.as_ref().expect("cos_b");
    assert!(cos_a.max_3d_residual < 1e-5);
    assert!(cos_b.max_3d_residual < 1e-5);
    assert_eq!(auto_res.stitched_shell.faces.len(), 3);
    assert_eq!(
        auto_res.stitched_shell.lumps[0].shells[0].faces,
        vec![0, 1, 2]
    );

    let mut manual_spec = auto_spec.clone();
    manual_spec.trim_type = FilletTrimType::Manual;
    let manual_res = manual_spec.build_with_trim().expect("manual trim");
    assert!(manual_res.trimmed_surface_a.is_none());
    assert!(manual_res.trimmed_surface_b.is_none());
    assert!(manual_res.contact_cos_a.is_some());
    assert!(manual_res.contact_cos_b.is_some());

    let mut none_spec = auto_spec;
    none_spec.trim_type = FilletTrimType::None;
    let none_res = none_spec.build_with_trim().expect("none trim");
    assert!(none_res.trimmed_surface_a.is_none());
    assert!(none_res.contact_cos_a.is_none());
    assert_eq!(none_res.stitched_shell.faces.len(), 1);
}

#[test]
fn shell_edge_fillet_locates_shared_edge_and_updates_multi_face_shell() {
    // 3-face U-channel shell: bottom (Z=0), left wall (Y=0), right wall (Y=6).
    let bottom =
        primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 6.0).expect("bottom");
    let left_wall =
        primitive_plane([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], 6.0, 10.0).expect("left");
    let right_wall = primitive_plane([0.0, 6.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], 6.0, 10.0)
        .expect("right");
    let patches = vec![bottom, left_wall, right_wall];

    let shared = find_shell_shared_edges(&patches, 1e-3);
    assert_eq!(shared.len(), 2, "U-channel should have 2 shared edges");

    let spec = ShellEdgeFilletSpec {
        mode: SurfaceFilletMode::Circular,
        radius: 1.0,
        radius_law: None,
        form_factor: 1.0,
        continuity: ContinuityOrder::G1Tangent,
        trim_type: FilletTrimType::Automatic,
        flip_normal_a: false,
        flip_normal_b: false,
        u_samples: 5,
    };
    let res = build_shell_edge_fillet(&patches, 0, &spec).expect("shell edge fillet");
    assert_eq!(res.shared_edge.face_a, 0);
    assert_eq!(res.shared_edge.face_b, 1);
    assert_eq!(res.updated_shell.faces.len(), 4);
    assert_eq!(res.updated_shell.lumps[0].shells[0].faces, vec![0, 1, 2, 3]);
}

#[test]
fn corner_blend_options_all_styles_and_fade_outs_close_and_align() {
    let tol = ClassAContinuityTolerances::default();
    let ea =
        primitive_plane([0.0, -2.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 2.0).expect("ea");
    let dir_b = vec3::normalize([-2.0, 3.5, 0.0], GEOM_EPS).expect("dir_b");
    let len_b = vec3::norm([-2.0, 3.5, 0.0]);
    let eb = primitive_plane(
        [4.0, 0.0, 0.0],
        [dir_b[1], -dir_b[0], 0.0],
        dir_b,
        2.0,
        len_b,
    )
    .expect("eb");
    let dir_c = vec3::normalize([2.0, 3.5, 0.0], GEOM_EPS).expect("dir_c");
    let len_c = vec3::norm([2.0, 3.5, 0.0]);
    let ec = primitive_plane(
        [0.0, 0.0, 0.0],
        [-dir_c[1], dir_c[0], 0.0],
        dir_c,
        2.0,
        len_c,
    )
    .expect("ec");

    let tri_bounds = vec![
        CornerOptionBoundary {
            boundary: CornerBoundary {
                surface: ea,
                side: SurfaceEdgeSide::VMax,
                flip: false,
                tangent_scale: 1.0,
            },
            set_back: 0.4,
        },
        CornerOptionBoundary {
            boundary: CornerBoundary {
                surface: eb,
                side: SurfaceEdgeSide::UMin,
                flip: false,
                tangent_scale: 1.0,
            },
            set_back: 0.9,
        },
        CornerOptionBoundary {
            boundary: CornerBoundary {
                surface: ec,
                side: SurfaceEdgeSide::UMin,
                flip: false,
                tangent_scale: 1.0,
            },
            set_back: 0.6,
        },
    ];

    for (style, fade) in [
        (CornerBlendStyle::EqualThree, CornerFadeOut::Tangent),
        (CornerBlendStyle::Unequal, CornerFadeOut::Tangent),
        (CornerBlendStyle::Unequal, CornerFadeOut::Average),
        (CornerBlendStyle::MitredSharp, CornerFadeOut::Tangent),
        (CornerBlendStyle::MitredBlended, CornerFadeOut::Average),
    ] {
        let spec = CornerOptionSpec {
            style,
            fade_out: fade,
            boundaries: tri_bounds.clone(),
            corner_tolerance: 1e-3,
        };
        let patch = build_corner_blend_styled(&spec).expect("styled 3-sided corner");
        let rep = verify_corner_blend_styled(&patch, &spec, 8).expect("verify");
        assert!(tol.passes_g0(rep.max_boundary_gap_mm), "{style:?}: {rep:?}");
        if style != CornerBlendStyle::MitredSharp {
            assert!(rep.satisfies_g1(tol), "{style:?} {fade:?}: {rep:?}");
        }
    }
}
