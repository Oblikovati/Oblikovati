// SPDX-License-Identifier: GPL-2.0-only
//! Martensite B-Rep certification tests for M49 P1 Class-A Fillets, Freeform Blends,
//! Corner Blends, and Automotive/Tube Flanges (#4252).

use crate::tests::harness::oblikovati_martensite::TransientBrepRegistry;
use crate::tests::harness::oblikovati_model::feature::non_parametric_base::BrepBodyModel;
use crate::tests::harness::oblikovati_model::surfacing::{
    ClassAContinuityTolerances, ContinuityOrder,
    align_rebuild::measure_surface_edge_continuity,
    fillets_blends::{
        FilletTrimType, FlangeDirection, FlangeSpec, FreeformBlendSpec, SurfaceEdgeSide,
        SurfaceFilletMode, SurfaceFilletSpec, surface_fillet::FilletRadiusLaw,
    },
    primary_surfaces::{NurbsSurfacePatch, primitive_plane},
    symmetry::SurfaceBoundaryEdge,
};
use martensite_tkbrep::{
    brep::BRepTool,
    topexp::Explorer,
    topods::{self, Face, Shape},
};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkgeombase::gprop::GProps;
use martensite_tktopalgo::{brep_check::BRepCheckAnalyzer, brep_gprop::BRepGProp};
use std::f64::consts::FRAC_PI_2;

fn certify_body_brep(
    reg: &mut TransientBrepRegistry,
    body: &BrepBodyModel,
    expected_faces: i64,
    expected_shells: i64,
    label: &str,
) -> (Shape, f64) {
    let res = reg
        .create_from_model_definition(body)
        .unwrap_or_else(|e| panic!("{label}: create_from_model_definition failed: {e}"));
    assert!(res.issues.is_none(), "{label}: issues: {:?}", res.issues);
    assert!(res.handle > 0, "{label}: expected positive handle");
    assert_eq!(res.stats.faces, expected_faces, "{label}: face count");
    assert_eq!(res.stats.shells, expected_shells, "{label}: shell count");
    reg.certify_handle(res.handle)
        .unwrap_or_else(|e| panic!("{label}: certify_handle failed: {e}"));
    let shape = reg.shape_for_handle(res.handle).expect("shape").clone();
    let valid = BRepCheckAnalyzer::new(&shape, true, false, false)
        .expect("BRepCheckAnalyzer")
        .is_valid()
        .expect("is_valid");
    assert!(valid, "{label}: BRepCheckAnalyzer reported invalid shape");
    let mut props = GProps::new();
    BRepGProp::surface_properties(&shape, &mut props, false, false).expect("surface_properties");
    let area = props.mass().abs();
    assert!(area > 1e-3, "{label}: expected positive area, got {area}");
    (shape, area)
}

fn certify_patch_brep(
    reg: &mut TransientBrepRegistry,
    patch: &NurbsSurfacePatch,
    label: &str,
) -> (Shape, Face, f64) {
    let (shape, area) = certify_body_brep(reg, &patch.to_brep_body_model(), 1, 1, label);
    let mut exp = Explorer::new(&shape, ShapeEnum::Face, ShapeEnum::Shape).expect("Explorer");
    let first = Iterator::next(&mut exp).expect("expected at least 1 face");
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
        let ja = measure_surface_edge_continuity(
            &surf_a,
            SurfaceBoundaryEdge::UMax,
            &blend,
            SurfaceBoundaryEdge::VMin,
            10,
        )
        .expect("ja");
        let jb = measure_surface_edge_continuity(
            &blend,
            SurfaceBoundaryEdge::VMax,
            &surf_b,
            SurfaceBoundaryEdge::UMin,
            10,
        )
        .expect("jb");
        assert!(ja.meets(order, tol), "{label} edge_a: {ja:?}");
        assert!(jb.meets(order, tol), "{label} edge_b: {jb:?}");

        let (_, _, area) = certify_patch_brep(&mut reg, &blend, label);
        assert!(area > 40.0, "{label}: unexpected area {area}");
    }
}

#[test]
fn m49_surface_fillets_circular_chordal_and_g2_certify_in_martensite() {
    let mut reg = TransientBrepRegistry::new();
    let (plane_a, plane_b) = l_planes();

    // 1. Exact rational circular fillet (quarter cylinder of radius 1.5, length 10 -> area = (pi/2)*1.5*10).
    let circ = mk_fillet_spec(
        &plane_a,
        &plane_b,
        SurfaceFilletMode::Circular,
        1.5,
        None,
        FilletTrimType::None,
    )
    .build()
    .expect("circular fillet");
    let (_, _, circ_area) = certify_patch_brep(&mut reg, &circ, "surface_fillet_circular");
    let expected_circ_area = FRAC_PI_2 * 1.5 * 10.0;
    assert!(
        (circ_area - expected_circ_area).abs() / expected_circ_area < 1e-3,
        "circular fillet area {circ_area} != {expected_circ_area}"
    );

    // 2. G2 degree-5 curvature-continuous fillet.
    let g2 = mk_fillet_spec(
        &plane_a,
        &plane_b,
        SurfaceFilletMode::G2Curvature,
        1.5,
        None,
        FilletTrimType::None,
    )
    .build()
    .expect("g2 fillet");
    let (_, _, g2_area) = certify_patch_brep(&mut reg, &g2, "surface_fillet_g2");
    assert!(g2_area > 15.0, "g2 fillet area too small: {g2_area}");
}

#[test]
fn m49_automotive_flange_certifies_in_martensite() {
    let mut reg = TransientBrepRegistry::new();

    // Automotive draft flange (10 cm edge x 3.0 cm length -> area = 30.0 cm^2).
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
        iso_at: None,
    };
    let flange = flange_spec.build().expect("automotive flange");
    let (_, _, flange_area) = certify_patch_brep(&mut reg, &flange, "automotive_flange");
    assert!(
        (flange_area - 30.0).abs() < 1e-3,
        "flange area {flange_area} != 30.0"
    );
}

fn l_planes() -> (NurbsSurfacePatch, NurbsSurfacePatch) {
    (
        primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 6.0).expect("a"),
        primitive_plane([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], 6.0, 10.0).expect("b"),
    )
}

fn mk_fillet_spec(
    plane_a: &NurbsSurfacePatch,
    plane_b: &NurbsSurfacePatch,
    mode: SurfaceFilletMode,
    radius: f64,
    radius_law: Option<FilletRadiusLaw>,
    trim_type: FilletTrimType,
) -> SurfaceFilletSpec {
    SurfaceFilletSpec {
        contact: None,
        surface_a: plane_a.clone(),
        surface_b: plane_b.clone(),
        mode,
        radius,
        radius_law,
        size: Default::default(),
        curvature_side: Default::default(),
        crown: Default::default(),
        spans: Default::default(),
        form_factor: 1.0,
        continuity: if mode == SurfaceFilletMode::G2Curvature {
            ContinuityOrder::G2Curvature
        } else {
            ContinuityOrder::G1Tangent
        },
        trim_type,
        flip_normal_a: false,
        flip_normal_b: false,
        u_samples: 9,
    }
}

#[test]
fn m49_step5a_auto_trimmed_l_shell_certifies() {
    let mut reg = TransientBrepRegistry::new();
    let (plane_a, plane_b) = l_planes();
    let res = mk_fillet_spec(
        &plane_a,
        &plane_b,
        SurfaceFilletMode::Circular,
        1.5,
        None,
        FilletTrimType::Automatic,
    )
    .build_with_trim()
    .expect("auto-trimmed L-shell fillet");
    let (_, area_a) = certify_body_brep(
        &mut reg,
        res.trimmed_surface_a.as_ref().unwrap(),
        1,
        1,
        "ta",
    );
    let (_, area_b) = certify_body_brep(
        &mut reg,
        res.trimmed_surface_b.as_ref().unwrap(),
        1,
        1,
        "tb",
    );
    assert!((area_a - 45.0).abs() < 1e-2 && (area_b - 45.0).abs() < 1e-2);
    let (_, shell_area) =
        certify_body_brep(&mut reg, &res.stitched_shell, 3, 1, "l_shell_stitched");
    assert!(shell_area < 120.0 && (shell_area - (90.0 + FRAC_PI_2 * 1.5 * 10.0)).abs() < 5e-2);
}

#[test]
fn m49_step5a_variable_radius_g1_tangent_certifies() {
    let mut reg = TransientBrepRegistry::new();
    let (plane_a, plane_b) = l_planes();
    let law = FilletRadiusLaw::Linear {
        start: 0.5,
        end: 1.5,
    };
    let var_res = mk_fillet_spec(
        &plane_a,
        &plane_b,
        SurfaceFilletMode::G1Tangent,
        1.0,
        Some(law),
        FilletTrimType::Automatic,
    )
    .build_with_trim()
    .expect("variable G1Tangent fillet");
    assert_eq!(var_res.fillet_patch.v_degree, 3);
    let (_, var_area) =
        certify_body_brep(&mut reg, &var_res.stitched_shell, 3, 1, "var_g1_stitched");
    assert!(
        var_area < 120.0 && var_area > 100.0,
        "unexpected area {var_area}"
    );
}
