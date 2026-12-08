// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn trim_chain_plane_uv_loop_and_3d_curve_accumulation() {
    let body = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 10.0)
        .unwrap()
        .to_brep_body_model();

    assert!(matches!(
        trim_body_by_plane(&body, [5.0, 0.0, 0.0], [0.0; 3], TrimKeepRegion::KeepInside),
        Err(TrimExtendError::InvalidInput(_))
    ));
    let t1 = trim_body_by_plane(
        &body,
        [6.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        TrimKeepRegion::KeepInside,
    )
    .unwrap();
    assert_eq!(t1.faces.len(), 1);
    assert_eq!(
        trim_body_by_plane(
            &t1,
            [0.0, 5.0, 0.0],
            [0.0, 1.0, 0.0],
            TrimKeepRegion::Divide
        )
        .unwrap()
        .faces
        .len(),
        2
    );
    assert_eq!(
        trim_body_by_plane(
            &t1,
            [20.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            TrimKeepRegion::KeepInside
        )
        .unwrap()
        .faces
        .len(),
        1
    );
    assert!(matches!(
        trim_body_by_plane(
            &t1,
            [20.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            TrimKeepRegion::KeepOutside
        ),
        Err(TrimExtendError::NoIntersection(_))
    ));

    let inner = [[0.15, 0.15], [0.35, 0.15], [0.35, 0.35], [0.15, 0.35]];
    assert_eq!(
        trim_body_with_uv_loop(&body, &inner, TrimKeepRegion::KeepOutside)
            .unwrap()
            .faces[0]
            .loops
            .len(),
        2
    );
    assert_eq!(
        trim_body_with_uv_loop(&t1, &inner, TrimKeepRegion::KeepOutside)
            .unwrap()
            .faces[0]
            .loops
            .len(),
        2
    );
    assert_eq!(
        trim_body_with_uv_loop(&t1, &inner, TrimKeepRegion::Divide)
            .unwrap()
            .faces
            .len(),
        2
    );
    assert_eq!(
        trim_body_with_uv_loop(&t1, &inner, TrimKeepRegion::KeepInside)
            .unwrap()
            .faces
            .len(),
        1
    );
    let notch = [[0.5, 0.3], [0.9, 0.3], [0.9, 0.7], [0.5, 0.7]];
    assert!(
        !trim_body_with_uv_loop(&t1, &notch, TrimKeepRegion::KeepOutside)
            .unwrap()
            .faces
            .is_empty()
    );
    let full = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    assert!(trim_body_with_uv_loop(&t1, &full, TrimKeepRegion::KeepOutside).is_err());

    let split_line = line_c([0.0, 4.0, 2.0], [10.0, 4.0, 2.0]);
    assert_eq!(
        trim_body_by_3d_curve(
            &body,
            &split_line,
            Some([0.0, 0.0, -1.0]),
            TrimKeepRegion::Divide
        )
        .unwrap()
        .faces
        .len(),
        2
    );
    assert_eq!(
        trim_body_by_3d_curve(
            &t1,
            &split_line,
            Some([0.0, 0.0, -1.0]),
            TrimKeepRegion::KeepInside
        )
        .unwrap()
        .faces
        .len(),
        1
    );
    let circle = keypoint_circle([3.0, 5.0, 0.0], [0.0, 0.0, 1.0], 0.8).unwrap();
    let trimmed = trim_body_by_3d_curve(
        &t1,
        &circle,
        Some([0.0, 0.0, -1.0]),
        TrimKeepRegion::KeepOutside,
    );
    assert!(trimmed.is_ok() || matches!(trimmed, Err(TrimExtendError::SolverDidNotConverge(_))));

    let dome = crowned_patch().to_brep_body_model();
    let dome_t = trim_body_with_uv_loop(
        &dome,
        &[[0.05, 0.05], [0.95, 0.05], [0.95, 0.95], [0.05, 0.95]],
        TrimKeepRegion::KeepInside,
    )
    .unwrap();
    assert!(
        !trim_body_by_plane(
            &dome_t,
            [0.0, 0.0, 0.15],
            [0.0, 0.0, 1.0],
            TrimKeepRegion::KeepOutside
        )
        .unwrap()
        .faces
        .is_empty()
    );

    let bad = BrepBodyModel {
        solid: false,
        vertices: vec![],
        edges: vec![],
        faces: vec![BrepFaceModel::default()],
        lumps: vec![],
    };
    assert!(
        trim_body_by_plane(&bad, [0.0; 3], [1.0, 0.0, 0.0], TrimKeepRegion::KeepInside).is_err()
    );
}

#[test]
fn surface_extend_all_modes_edges_rational_and_multispan() {
    let single = crowned_patch();
    let multi = primitive_plane_with_options(
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        10.0,
        6.0,
        Some(3),
        Some(3),
    )
    .unwrap();
    let cyl = primitive_cylinder([0.0; 3], [0.0, 0.0, 1.0], 4.0, 8.0).unwrap();

    for bad in [0.0, -1.0, f64::NAN, 10_001.0] {
        assert!(
            extend_surface_edge(&single, SurfaceBoundaryEdge::UMax, bad, ExtendMode::Linear)
                .is_err()
        );
    }
    for side in [
        SurfaceBoundaryEdge::UMin,
        SurfaceBoundaryEdge::UMax,
        SurfaceBoundaryEdge::VMin,
        SurfaceBoundaryEdge::VMax,
    ] {
        for mode in [
            ExtendMode::Linear,
            ExtendMode::Extrapolate,
            ExtendMode::Merge,
            ExtendMode::AlongEdge,
            ExtendMode::Circular,
        ] {
            let ext = extend_surface_edge(&single, side, 2.5, mode).unwrap();
            if mode == ExtendMode::Merge {
                assert_eq!(
                    (ext.poles_u(), ext.poles_v()),
                    (single.poles_u(), single.poles_v())
                );
            } else {
                assert!(ext.poles_u() >= single.poles_u() && ext.poles_v() >= single.poles_v());
            }
            let ((u0, u1), (v0, v1)) = (single.u_domain(), single.v_domain());
            let (su, sv) = match side {
                SurfaceBoundaryEdge::UMax => (u1, 0.5 * (v0 + v1)),
                SurfaceBoundaryEdge::UMin => (u0, 0.5 * (v0 + v1)),
                SurfaceBoundaryEdge::VMax => (0.5 * (u0 + u1), v1),
                SurfaceBoundaryEdge::VMin => (0.5 * (u0 + u1), v0),
            };
            assert!(vec3::dist(single.eval(su, sv), ext.eval(su, sv)) < 1e-4);
        }
    }
    let ms_ext =
        extend_surface_edge(&multi, SurfaceBoundaryEdge::UMax, 3.0, ExtendMode::Merge).unwrap();
    assert_eq!(ms_ext.poles_u(), multi.poles_u());
    assert!((ms_ext.eval(ms_ext.u_domain().1, 0.5)[0] - 13.0).abs() < 1e-3);

    let rat_ext =
        extend_surface_edge(&cyl, SurfaceBoundaryEdge::VMax, 2.0, ExtendMode::Linear).unwrap();
    assert!(rat_ext.weights.is_some());
    assert!((rat_ext.eval(0.5, rat_ext.v_domain().1)[2] - 10.0).abs() < 1e-3);
}

#[test]
fn coons_patches_boundaries_rational_and_tangent_tilt() {
    let c0 = line_c([0.0, 0.0, 0.0], [4.0, 0.0, 0.0]);
    let c1 = line_c([0.0, 4.0, 0.0], [4.0, 4.0, 1.0]);
    let d0 = line_c([0.0, 0.0, 0.0], [0.0, 4.0, 0.0]);
    let d1 = line_c([4.0, 0.0, 0.0], [4.0, 4.0, 1.0]);

    let patch = square_coons_patch(&c0, &c1, &d0, &d1).unwrap();
    for s in [0.0, 0.25, 0.5, 0.75, 1.0] {
        assert!(vec3::dist(patch.eval(s, 0.0), c0.eval(s)) < 1e-9);
        assert!(vec3::dist(patch.eval(s, 1.0), c1.eval(s)) < 1e-9);
        assert!(vec3::dist(patch.eval(0.0, s), d0.eval(s)) < 1e-9);
        assert!(vec3::dist(patch.eval(1.0, s), d1.eval(s)) < 1e-9);
    }

    let rat_c0 = NurbsCurve3D::from_explicit(
        2,
        vec![[0.0, 0.0, 0.0], [2.0, -1.0, 0.0], [4.0, 0.0, 0.0]],
        Some(vec![1.0, FRAC_1_SQRT_2, 1.0]),
        vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
    )
    .unwrap();
    assert!(
        vec3::dist(
            square_coons_patch(&rat_c0, &c1, &d0, &d1)
                .unwrap()
                .eval(0.5, 0.0),
            rat_c0.eval(0.5)
        ) < 1e-3
    );

    let broken = line_c([0.0, 0.0, 0.5], [4.0, 0.0, 0.5]);
    assert!(matches!(
        square_coons_patch(&broken, &c1, &d0, &d1),
        Err(PrimarySurfaceError::CornerMismatch { .. })
    ));

    let g0 = [ContinuityOrder::G0Position; 4];
    assert!(
        square_patch_from_boundaries(&SquareBoundarySpec {
            curves: vec![c0.clone()],
            continuities: g0
        })
        .is_err()
    );
    assert!(
        square_patch_from_boundaries(&SquareBoundarySpec {
            curves: vec![c0.clone(), c1.clone()],
            continuities: g0
        })
        .is_ok()
    );
    let d0_rev = line_c([0.0, 4.0, 0.0], [0.0, 0.0, 0.0]);
    let d1_rev = line_c([4.0, 4.0, 1.0], [4.0, 0.0, 0.0]);
    let c1_rev = line_c([4.0, 4.0, 1.0], [0.0, 4.0, 0.0]);
    for curves in [
        vec![c0.clone(), c1.clone(), d0.clone()],
        vec![c0.clone(), c1.clone(), d0_rev.clone()],
        vec![c0.clone(), c1.clone(), d1.clone()],
        vec![c0.clone(), c1.clone(), d1_rev.clone()],
        vec![c0.clone(), d1.clone(), c1_rev.clone()],
        vec![c0.clone(), d1.clone(), c1_rev, d0_rev],
        vec![c0, d0, c1, d1_rev],
    ] {
        assert!(
            square_patch_from_boundaries(&SquareBoundarySpec {
                curves,
                continuities: g0
            })
            .is_ok()
        );
    }

    let bicubic = primitive_plane_with_options(
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        6.0,
        6.0,
        Some(3),
        Some(1),
    )
    .unwrap();
    assert!(apply_boundary_tangent_angle(&bicubic, SurfaceBoundaryEdge::UMin, f64::NAN).is_err());
    for edge in [
        SurfaceBoundaryEdge::UMin,
        SurfaceBoundaryEdge::UMax,
        SurfaceBoundaryEdge::VMin,
        SurfaceBoundaryEdge::VMax,
    ] {
        assert!(
            vec3::dist(
                apply_boundary_tangent_angle(&bicubic, edge, 20.0)
                    .unwrap()
                    .eval(0.5, 0.5),
                bicubic.eval(0.5, 0.5)
            ) > 1e-3
        );
    }
}
