// SPDX-License-Identifier: GPL-2.0-only
//! Martensite B-Rep certification tests for M49 P1 Class-A Fillets, Freeform Blends,
//! Corner Blends, and Automotive/Tube Flanges (#4252).

use martensite_tkbrep::{
    brep::BRepTool,
    topexp::Explorer,
    topods::{self, Face, Shape},
};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkgeombase::gprop::GProps;
use martensite_tktopalgo::{brep_check::BRepCheckAnalyzer, brep_gprop::BRepGProp};
use oblikovati_martensite::TransientBrepRegistry;
use oblikovati_model::surfacing::{
    ClassAContinuityTolerances, ContinuityOrder, NurbsCurve3D,
    fillets_blends::{
        CornerBlend3Spec, CornerBlend4Spec, CornerBoundary, FlangeDirection, FlangeSpec,
        FreeformBlendSpec, SurfaceEdgeSide, SurfaceFilletMode, SurfaceFilletSpec, TubeFlangeSpec,
        measure_surface_junction_continuity, verify_corner_blend_3, verify_corner_blend_4,
        verify_fillet_contact, verify_flange_metrics,
    },
    primary_surfaces::{NurbsSurfacePatch, primitive_plane},
};
use std::f64::consts::{FRAC_PI_2, PI};

fn certify_patch_brep(
    reg: &mut TransientBrepRegistry,
    patch: &NurbsSurfacePatch,
    label: &str,
) -> (Shape, Face, f64) {
    let body = patch.to_brep_body_model();
    let res = reg
        .create_from_model_definition(&body)
        .unwrap_or_else(|e| panic!("{label}: create_from_model_definition failed: {e}"));
    assert!(
        res.issues.is_none(),
        "{label}: unexpected validation issues: {:?}",
        res.issues
    );
    assert!(res.handle > 0, "{label}: expected positive handle");
    assert_eq!(res.stats.faces, 1, "{label}: expected 1 face");

    reg.certify_handle(res.handle)
        .unwrap_or_else(|e| panic!("{label}: certify_handle failed: {e}"));

    let shape = reg
        .shape_for_handle(res.handle)
        .unwrap_or_else(|e| panic!("{label}: shape_for_handle failed: {e}"))
        .clone();
    let valid = BRepCheckAnalyzer::new(&shape, true, false, false)
        .unwrap_or_else(|e| panic!("{label}: BRepCheckAnalyzer init failed: {e}"))
        .is_valid()
        .unwrap_or_else(|e| panic!("{label}: BRepCheckAnalyzer is_valid failed: {e}"));
    assert!(valid, "{label}: BRepCheckAnalyzer reported invalid shape");

    let mut props = GProps::new();
    BRepGProp::surface_properties(&shape, &mut props, false, false)
        .unwrap_or_else(|e| panic!("{label}: surface_properties failed: {e}"));
    let area = props.mass().abs();
    assert!(area > 1e-3, "{label}: expected positive area, got {area}");

    let mut exp = Explorer::new(&shape, ShapeEnum::Face, ShapeEnum::Shape)
        .unwrap_or_else(|e| panic!("{label}: Explorer::new failed: {e}"));
    let first = Iterator::next(&mut exp)
        .unwrap_or_else(|| panic!("{label}: expected at least 1 face in shape"));
    let face = topods::face(&first).expect("cast face").to_face();

    assert_boundary_agreement(&face, patch, label);
    (shape, face, area)
}

fn assert_boundary_agreement(face: &Face, patch: &NurbsSurfacePatch, label: &str) {
    let surf = BRepTool::surface(face)
        .unwrap_or_else(|e| panic!("{label}: BRepTool::surface failed: {e}"));
    let geom = surf.get().expect("GeomSurface handle");
    let (u0, u1) = patch.u_domain();
    let (v0, v1) = patch.v_domain();
    for &t in &[0.0, 0.25, 0.5, 0.75, 1.0] {
        let u = u0 + (u1 - u0) * t;
        let v = v0 + (v1 - v0) * t;
        for &(su, sv) in &[(u, v0), (u, v1), (u0, v), (u1, v)] {
            let expected = patch.eval(su, sv);
            let actual = geom
                .d0(su, sv)
                .unwrap_or_else(|e| panic!("{label}: d0({su}, {sv}) failed: {e}"));
            let dx = actual.x() - expected[0];
            let dy = actual.y() - expected[1];
            let dz = actual.z() - expected[2];
            let dist = (dx * dx + dy * dy + dz * dz).sqrt();
            assert!(
                dist < 1e-6,
                "{label}: B-Rep boundary mismatch at ({su},{sv}): dist={dist:.3e}"
            );
        }
    }
}

fn curved_panel(x_offset: f64, z_sign: f64) -> NurbsSurfacePatch {
    let mut grid = vec![vec![[0.0; 3]; 4]; 4];
    for (iu, row) in grid.iter_mut().enumerate() {
        let s = iu as f64 / 3.0;
        let x = x_offset + 4.0 * s;
        let camber_x = z_sign * 0.5 * (s - 0.5) * (s - 0.5);
        for (iv, pt) in row.iter_mut().enumerate() {
            let t = iv as f64 / 3.0;
            let y = 8.0 * t;
            let camber_y = 0.35 * (t - 0.5) * (t - 0.5);
            *pt = [x, y, camber_x + camber_y];
        }
    }
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    NurbsSurfacePatch::new(3, 3, knots.clone(), knots, grid, None).expect("curved panel")
}

#[test]
fn m49_freeform_blend_g1_and_g2_certify_in_martensite() {
    let mut reg = TransientBrepRegistry::new();
    let surf_a = curved_panel(-7.0, 1.0);
    let surf_b = curved_panel(3.0, -1.0);
    let tol = ClassAContinuityTolerances::default();

    for (order, label) in [
        (ContinuityOrder::G1Tangent, "freeform_blend_g1"),
        (ContinuityOrder::G2Curvature, "freeform_blend_g2"),
    ] {
        let spec = FreeformBlendSpec {
            surface_a: surf_a.clone(),
            edge_a: SurfaceEdgeSide::UMax,
            surface_b: surf_b.clone(),
            edge_b: SurfaceEdgeSide::UMin,
            continuity_a: order,
            continuity_b: order,
            scale_a: 1.0,
            scale_b: 1.0,
            crown: 0.0,
            flip_edge_b: false,
        };
        let blend = spec.build().expect(label);
        let ja = measure_surface_junction_continuity(
            &surf_a,
            SurfaceEdgeSide::UMax,
            &blend,
            SurfaceEdgeSide::VMin,
            false,
            10,
        )
        .expect("ja");
        let jb = measure_surface_junction_continuity(
            &blend,
            SurfaceEdgeSide::VMax,
            &surf_b,
            SurfaceEdgeSide::UMin,
            false,
            10,
        )
        .expect("jb");
        assert!(ja.satisfies(order, tol), "{label} edge_a: {ja:?}");
        assert!(jb.satisfies(order, tol), "{label} edge_b: {jb:?}");

        let (_, _, area) = certify_patch_brep(&mut reg, &blend, label);
        assert!(area > 40.0, "{label}: unexpected area {area}");
    }
}

#[test]
fn m49_surface_fillets_circular_chordal_and_g2_certify_in_martensite() {
    let mut reg = TransientBrepRegistry::new();
    let plane_a =
        primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 6.0).expect("plane_a");
    let plane_b =
        primitive_plane([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], 6.0, 10.0).expect("plane_b");
    let tol = ClassAContinuityTolerances::default();

    // 1. Exact rational circular fillet (quarter cylinder of radius 1.5, length 10 -> area = (pi/2)*1.5*10).
    let circ = SurfaceFilletSpec {
        surface_a: plane_a.clone(),
        surface_b: plane_b.clone(),
        mode: SurfaceFilletMode::Circular,
        radius: 1.5,
        form_factor: 1.0,
        continuity: ContinuityOrder::G1Tangent,
        flip_normal_a: false,
        flip_normal_b: false,
        u_samples: 5,
    }
    .build()
    .expect("circular fillet");
    let rep_c = verify_fillet_contact(&circ, &plane_a, &plane_b, 10).expect("circ contact");
    assert!(rep_c.satisfies_g1(tol), "circ contact: {rep_c:?}");
    let (_, _, circ_area) = certify_patch_brep(&mut reg, &circ, "surface_fillet_circular");
    let expected_circ_area = FRAC_PI_2 * 1.5 * 10.0;
    assert!(
        (circ_area - expected_circ_area).abs() / expected_circ_area < 1e-3,
        "circular fillet area {circ_area} != {expected_circ_area}"
    );

    // 2. G2 degree-5 curvature-continuous fillet.
    let g2 = SurfaceFilletSpec {
        surface_a: plane_a.clone(),
        surface_b: plane_b.clone(),
        mode: SurfaceFilletMode::G2Curvature,
        radius: 1.5,
        form_factor: 1.0,
        continuity: ContinuityOrder::G2Curvature,
        flip_normal_a: false,
        flip_normal_b: false,
        u_samples: 5,
    }
    .build()
    .expect("g2 fillet");
    let rep_g2 = verify_fillet_contact(&g2, &plane_a, &plane_b, 10).expect("g2 contact");
    assert!(rep_g2.satisfies_g1(tol), "g2 contact: {rep_g2:?}");
    let (_, _, g2_area) = certify_patch_brep(&mut reg, &g2, "surface_fillet_g2");
    assert!(g2_area > 15.0, "g2 fillet area too small: {g2_area}");
}

#[test]
fn m49_automotive_flange_tube_flange_and_corner_blends_certify_in_martensite() {
    let mut reg = TransientBrepRegistry::new();
    let tol = ClassAContinuityTolerances::default();

    // 1. Automotive draft flange (10 cm edge x 3.0 cm length -> area = 30.0 cm^2).
    let base =
        primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 5.0).expect("base");
    let flange_spec = FlangeSpec {
        base_surface: base,
        edge: SurfaceEdgeSide::VMax,
        direction: FlangeDirection::PullDirection([0.0, 0.0, 1.0]),
        draft_angle_deg: 10.0,
        length: 3.0,
        crown: 0.0,
        flip: false,
    };
    let flange = flange_spec.build().expect("automotive flange");
    let fm = verify_flange_metrics(&flange, &flange_spec, 10).expect("flange metrics");
    assert!(fm.max_edge_gap_mm < 1e-5 && fm.max_length_error_cm < 1e-5);
    assert!(fm.max_draft_angle_error_deg < 1e-5);
    let (_, _, flange_area) = certify_patch_brep(&mut reg, &flange, "automotive_flange");
    assert!(
        (flange_area - 30.0).abs() < 1e-3,
        "flange area {flange_area} != 30.0"
    );

    // 2. Tube flange along a curved 3D spine.
    let spine = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [3.0, 1.2, 0.4],
            [6.0, 1.2, 0.8],
            [9.0, 0.0, 1.2],
        ],
        None,
    )
    .expect("tube spine");
    let tube = TubeFlangeSpec {
        spine,
        radius: 0.75,
        start_angle_rad: 0.0,
        sweep_angle_rad: PI,
        samples: 9,
    }
    .build()
    .expect("tube flange");
    let (_, _, tube_area) = certify_patch_brep(&mut reg, &tube, "tube_flange");
    assert!(tube_area > 15.0, "tube flange area too small: {tube_area}");

    // 3. 4-sided Corner Blend (4x4 cm square gap -> area = 16.0 cm^2).
    let bottom =
        primitive_plane([0.0, -3.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 3.0).expect("b");
    let top =
        primitive_plane([0.0, 4.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 3.0).expect("t");
    let left =
        primitive_plane([-3.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 3.0, 4.0).expect("l");
    let right =
        primitive_plane([4.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 3.0, 4.0).expect("r");
    let c4_spec = CornerBlend4Spec {
        v_min_edge: CornerBoundary {
            surface: bottom,
            side: SurfaceEdgeSide::VMax,
            flip: false,
            tangent_scale: 1.0,
        },
        v_max_edge: CornerBoundary {
            surface: top,
            side: SurfaceEdgeSide::VMin,
            flip: false,
            tangent_scale: 1.0,
        },
        u_min_edge: CornerBoundary {
            surface: left,
            side: SurfaceEdgeSide::UMax,
            flip: false,
            tangent_scale: 1.0,
        },
        u_max_edge: CornerBoundary {
            surface: right,
            side: SurfaceEdgeSide::UMin,
            flip: false,
            tangent_scale: 1.0,
        },
        corner_tolerance: 1e-3,
    };
    let c4 = c4_spec.build().expect("4-sided corner");
    assert!(
        verify_corner_blend_4(&c4, &c4_spec, 8)
            .expect("c4 rep")
            .satisfies_g1(tol)
    );
    let (_, _, c4_area) = certify_patch_brep(&mut reg, &c4, "corner_blend_4");
    assert!((c4_area - 16.0).abs() < 1e-2, "c4 area {c4_area} != 16.0");

    // 4. 3-sided Corner Blend (triangle base=4, height=3.5 -> area = 7.0 cm^2).
    let ea =
        primitive_plane([0.0, -2.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 2.0).expect("ea");
    let len_side = (2.0_f64.powi(2) + 3.5_f64.powi(2)).sqrt();
    let dir_b = [-2.0 / len_side, 3.5 / len_side, 0.0];
    let out_b = [dir_b[1], -dir_b[0], 0.0];
    let eb = primitive_plane([4.0, 0.0, 0.0], out_b, dir_b, 2.0, len_side).expect("eb");
    let dir_c = [2.0 / len_side, 3.5 / len_side, 0.0];
    let out_c = [-dir_c[1], dir_c[0], 0.0];
    let ec = primitive_plane([0.0, 0.0, 0.0], out_c, dir_c, 2.0, len_side).expect("ec");
    let c3_spec = CornerBlend3Spec {
        edge_a: CornerBoundary {
            surface: ea,
            side: SurfaceEdgeSide::VMax,
            flip: false,
            tangent_scale: 1.0,
        },
        edge_b: CornerBoundary {
            surface: eb,
            side: SurfaceEdgeSide::UMin,
            flip: false,
            tangent_scale: 1.0,
        },
        edge_c: CornerBoundary {
            surface: ec,
            side: SurfaceEdgeSide::UMin,
            flip: false,
            tangent_scale: 1.0,
        },
        corner_tolerance: 1e-3,
    };
    let c3 = c3_spec.build().expect("3-sided corner");
    assert!(
        verify_corner_blend_3(&c3, &c3_spec, 8)
            .expect("c3 rep")
            .satisfies_g1(tol)
    );
    let (_, _, c3_area) = certify_patch_brep(&mut reg, &c3, "corner_blend_3");
    assert!((c3_area - 7.0).abs() < 1e-2, "c3 area {c3_area} != 7.0");
}
