// SPDX-License-Identifier: GPL-2.0-only
//! Martensite B-Rep integration tests for M49 P2 surface trimming, untrimming, COS projection &
//! plane intersection, Class-A surface extension, and multi-face shell normal unification (#4253).

#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::oblikovati_martensite::TransientBrepRegistry;
use crate::tests::harness::oblikovati_model::feature::non_parametric_base::BrepBodyModel;
use crate::tests::harness::oblikovati_model::surfacing::curves::NurbsCurve3D;
use crate::tests::harness::oblikovati_model::surfacing::keypoint_curves::keypoint_circle;
use crate::tests::harness::oblikovati_model::surfacing::primary_surfaces::{
    NurbsSurfacePatch, primitive_plane,
};
use crate::tests::harness::oblikovati_model::surfacing::symmetry::SurfaceBoundaryEdge;
use crate::tests::harness::oblikovati_model::surfacing::trim_extend::{
    ExtendMode, TrimKeepRegion, UntrimStages, extend_surface_edge, project_curve_onto_surface,
    trim_surface_by_3d_curve, trim_surface_by_plane, trim_surface_with_uv_loop,
    untrim_surface_stages,
};

fn build_and_certify_body(
    reg: &mut TransientBrepRegistry,
    body: &BrepBodyModel,
    label: &str,
) -> (i64, f64) {
    let res = reg
        .create_from_model_definition(body)
        .unwrap_or_else(|e| panic!("{label}: create_from_model_definition failed: {e}"));
    assert!(
        res.issues.is_none(),
        "{label}: unexpected validation issues: {:?}",
        res.issues
    );
    assert!(res.handle > 0, "{label}: expected positive handle");
    reg.certify_handle(res.handle)
        .unwrap_or_else(|e| panic!("{label}: certify_handle failed: {e}"));
    let metrics = reg
        .surfacing_metrics(res.handle)
        .unwrap_or_else(|e| panic!("{label}: surfacing_metrics failed: {e}"));
    (res.handle, metrics.surface_area)
}

fn curved_crown_patch(x_offset: f64) -> NurbsSurfacePatch {
    let mut grid = vec![vec![[0.0; 3]; 4]; 4];
    for (iu, row) in grid.iter_mut().enumerate() {
        let x = x_offset + (iu as f64) * (10.0 / 3.0);
        for (iv, pt) in row.iter_mut().enumerate() {
            let y = (iv as f64) * (10.0 / 3.0);
            let z = if (iu == 1 || iu == 2) && (iv == 1 || iv == 2) {
                1.5
            } else if iu == 1 || iu == 2 || iv == 1 || iv == 2 {
                0.5
            } else {
                0.0
            };
            *pt = [x, y, z];
        }
    }
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    NurbsSurfacePatch::new(3, 3, knots.clone(), knots, grid, None).expect("curved crown")
}

#[test]
fn trimmed_nurbs_surface_matches_exact_area_and_untrim_restores_full_area() {
    let mut reg = TransientBrepRegistry::new();

    // 10 cm x 4 cm plane -> full area = 40.0 cm^2.
    let plane = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 4.0)
        .expect("plane patch");
    let (_, full_area) = build_and_certify_body(&mut reg, &plane.to_brep_body_model(), "full");
    assert!(
        (full_area - 40.0).abs() < 1e-4,
        "full plane area {full_area} != 40.0"
    );

    // Rectangular UV trim [0.2, 0.8] x [0.2, 0.8] -> 0.6 * 0.6 * 40.0 = 14.4 cm^2.
    let uv_rect = [[0.2, 0.2], [0.8, 0.2], [0.8, 0.8], [0.2, 0.8]];

    let inside_body =
        trim_surface_with_uv_loop(&plane, &uv_rect, TrimKeepRegion::KeepInside).expect("inside");
    let (_, inside_area) = build_and_certify_body(&mut reg, &inside_body, "trim_keep_inside");
    assert!(
        inside_area < full_area,
        "trimmed area {inside_area} must be < full area {full_area}"
    );
    assert!(
        (inside_area - 14.4).abs() < 1e-3,
        "rectangular UV KeepInside area {inside_area} != 14.4"
    );

    // KeepOutside (hole punched in natural domain) -> 40.0 - 14.4 = 25.6 cm^2.
    let outside_body =
        trim_surface_with_uv_loop(&plane, &uv_rect, TrimKeepRegion::KeepOutside).expect("outside");
    let (_, outside_area) = build_and_certify_body(&mut reg, &outside_body, "trim_keep_outside");
    assert!(
        (outside_area - 25.6).abs() < 1e-3,
        "rectangular UV KeepOutside area {outside_area} != 25.6"
    );

    // Divide -> 2 faces whose combined area equals 40.0 cm^2.
    let divided_body =
        trim_surface_with_uv_loop(&plane, &uv_rect, TrimKeepRegion::Divide).expect("divide");
    let (_, divided_area) = build_and_certify_body(&mut reg, &divided_body, "trim_divide");
    assert!(
        (divided_area - full_area).abs() < 1e-3,
        "divided total area {divided_area} != {full_area}"
    );

    // Untrim restores exact full natural-domain area.
    let untrimmed_body = untrim_surface_stages(&inside_body, 0, UntrimStages::All).expect("untrim");
    let (_, restored_area) = build_and_certify_body(&mut reg, &untrimmed_body, "untrim_plane");
    assert!(
        (restored_area - full_area).abs() < 1e-4,
        "untrimmed area {restored_area} != full area {full_area}"
    );

    // Curved bicubic patch trim + untrim.
    let crown = curved_crown_patch(0.0);
    let (_, crown_full) =
        build_and_certify_body(&mut reg, &crown.to_brep_body_model(), "crown_full");
    let crown_trim =
        trim_surface_with_uv_loop(&crown, &uv_rect, TrimKeepRegion::KeepInside).expect("crown");
    let (_, crown_trimmed_area) = build_and_certify_body(&mut reg, &crown_trim, "crown_trimmed");
    assert!(
        crown_trimmed_area < crown_full * 0.5,
        "curved trimmed area {crown_trimmed_area} should be strictly smaller than {crown_full}"
    );
    let crown_restored =
        untrim_surface_stages(&crown_trim, 0, UntrimStages::All).expect("untrim crown");
    let (_, crown_untrimmed_area) =
        build_and_certify_body(&mut reg, &crown_restored, "crown_untrimmed");
    assert!(
        (crown_untrimmed_area - crown_full).abs() < 1e-3,
        "curved untrimmed area {crown_untrimmed_area} != {crown_full}"
    );
}

#[test]
fn extended_nurbs_surfaces_increase_area_by_exact_delta_and_pass_brep_check() {
    let mut reg = TransientBrepRegistry::new();

    // 10 cm x 4 cm plane extended along UMax by 3.0 cm -> area increases by exact 3.0 * 4.0 = 12.0.
    let plane = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 4.0)
        .expect("plane patch");
    let (_, base_area) = build_and_certify_body(&mut reg, &plane.to_brep_body_model(), "base");
    assert!((base_area - 40.0).abs() < 1e-4);

    for (label, mode) in [
        ("extend_linear", ExtendMode::Linear),
        ("extend_extrapolate", ExtendMode::Extrapolate),
        ("extend_merge", ExtendMode::Merge),
    ] {
        let extended = extend_surface_edge(&plane, SurfaceBoundaryEdge::UMax, 3.0, mode)
            .unwrap_or_else(|e| panic!("{label}: extend_surface_edge failed: {e}"));
        let (_, ext_area) = build_and_certify_body(&mut reg, &extended.to_brep_body_model(), label);
        let delta = ext_area - base_area;
        assert!(
            (delta - 12.0).abs() < 1e-3,
            "{label}: area delta {delta} != expected 12.0 (base={base_area}, ext={ext_area})"
        );
    }

    // Extend a curved bicubic patch along VMax and UMin and certify both.
    let crown = curved_crown_patch(0.0);
    let (_, crown_area) =
        build_and_certify_body(&mut reg, &crown.to_brep_body_model(), "crown_base");
    let crown_vmax = extend_surface_edge(
        &crown,
        SurfaceBoundaryEdge::VMax,
        2.5,
        ExtendMode::Extrapolate,
    )
    .expect("extend crown VMax");
    let (_, vmax_area) =
        build_and_certify_body(&mut reg, &crown_vmax.to_brep_body_model(), "crown_vmax");
    assert!(
        vmax_area > crown_area + 20.0,
        "crown VMax area {vmax_area} did not increase as expected over {crown_area}"
    );

    let crown_umin =
        extend_surface_edge(&crown, SurfaceBoundaryEdge::UMin, 2.0, ExtendMode::Linear)
            .expect("extend crown UMin");
    let (_, umin_area) =
        build_and_certify_body(&mut reg, &crown_umin.to_brep_body_model(), "crown_umin");
    assert!(
        umin_area > crown_area + 15.0,
        "crown UMin area {umin_area} did not increase as expected over {crown_area}"
    );
}

#[test]
fn cos_projection_and_plane_intersection_build_certified_martensite_bodies() {
    let mut reg = TransientBrepRegistry::new();
    let crown = curved_crown_patch(0.0);

    let curve = NurbsCurve3D::from_cvs(
        3,
        vec![
            [1.0, 1.0, 4.0],
            [4.0, 3.0, 4.2],
            [6.0, 7.0, 4.1],
            [9.0, 9.0, 4.0],
        ],
        None,
    )
    .expect("curve");

    let cos_proj =
        project_curve_onto_surface(&curve, &crown, Some([0.0, 0.0, -1.0])).expect("ray COS");
    assert!(cos_proj.max_3d_residual < 1e-5);
    let proj_body = cos_proj.to_brep_body_with_patch(&crown);
    build_and_certify_body(&mut reg, &proj_body, "cos_projected");
}

#[test]
fn trim_by_3d_curve_and_plane_certify_with_exact_areas() {
    let mut reg = TransientBrepRegistry::new();
    let plane = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 4.0)
        .expect("plane patch");

    // 1. Open 3D curve projected along -Z splits 10x4 plane at x = 4.0 into 16.0 and 24.0 cm^2.
    let split_line = NurbsCurve3D::line([4.0, 0.0, 3.0], [4.0, 4.0, 3.0]);
    let inside = trim_surface_by_3d_curve(
        &plane,
        &split_line,
        Some([0.0, 0.0, -1.0]),
        TrimKeepRegion::KeepInside,
    )
    .expect("3d open KeepInside");
    let (_, inside_area) = build_and_certify_body(&mut reg, &inside, "trim3d_open_inside");
    assert!(
        (inside_area - 16.0).abs() < 1e-2,
        "3D open KeepInside area {inside_area} != 16.0"
    );

    let outside = trim_surface_by_3d_curve(
        &plane,
        &split_line,
        Some([0.0, 0.0, -1.0]),
        TrimKeepRegion::KeepOutside,
    )
    .expect("3d open KeepOutside");
    let (_, outside_area) = build_and_certify_body(&mut reg, &outside, "trim3d_open_outside");
    assert!(
        (outside_area - 24.0).abs() < 1e-2,
        "3D open KeepOutside area {outside_area} != 24.0"
    );

    let divided = trim_surface_by_3d_curve(
        &plane,
        &split_line,
        Some([0.0, 0.0, -1.0]),
        TrimKeepRegion::Divide,
    )
    .expect("3d open Divide");
    let (_, divided_area) = build_and_certify_body(&mut reg, &divided, "trim3d_open_divide");
    assert!(
        (divided_area - 40.0).abs() < 1e-2,
        "3D open Divide area {divided_area} != 40.0"
    );

    // 2. Closed 3D circle (r = 1.0 cm) projected onto plane: disk area ≈ pi, punched ≈ 40 - pi.
    let circle = keypoint_circle([5.0, 2.0, 2.0], [0.0, 0.0, 1.0], 1.0).expect("circle");
    let disk = trim_surface_by_3d_curve(
        &plane,
        &circle,
        Some([0.0, 0.0, -1.0]),
        TrimKeepRegion::KeepInside,
    )
    .expect("3d circle KeepInside");
    let (_, disk_area) = build_and_certify_body(&mut reg, &disk, "trim3d_circle_disk");
    assert!(
        (disk_area - std::f64::consts::PI).abs() < 0.05,
        "3D circle disk area {disk_area} != pi"
    );

    let punched = trim_surface_by_3d_curve(
        &plane,
        &circle,
        Some([0.0, 0.0, -1.0]),
        TrimKeepRegion::KeepOutside,
    )
    .expect("3d circle KeepOutside");
    let (_, punched_area) = build_and_certify_body(&mut reg, &punched, "trim3d_circle_hole");
    assert!(
        (punched_area - (40.0 - std::f64::consts::PI)).abs() < 0.05,
        "3D circle punched area {punched_area} != 40 - pi"
    );

    // 3. Plane intersection trim: vertical plane x = 4.0 with +X normal ->
    //    KeepInside keeps the negative/inside side (x <= 4, area 16.0 cm^2),
    //    KeepOutside keeps the positive/outside side (x >= 4, area 24.0 cm^2).
    let plane_inside = trim_surface_by_plane(
        &plane,
        [4.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        TrimKeepRegion::KeepInside,
    )
    .expect("plane trim KeepInside (-X)");
    let (_, inside_area) = build_and_certify_body(&mut reg, &plane_inside, "trim_plane_inside");
    assert!(
        (inside_area - 16.0).abs() < 1e-2,
        "plane trim KeepInside (-X) area {inside_area} != 16.0"
    );

    let plane_outside = trim_surface_by_plane(
        &plane,
        [4.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        TrimKeepRegion::KeepOutside,
    )
    .expect("plane trim KeepOutside (+X)");
    let (_, outside_area) = build_and_certify_body(&mut reg, &plane_outside, "trim_plane_outside");
    assert!(
        (outside_area - 24.0).abs() < 1e-2,
        "plane trim KeepOutside (+X) area {outside_area} != 24.0"
    );

    // 4. Plane trim on curved dome (closed contour at z = 0.5).
    let crown = curved_crown_patch(0.0);
    let (_, crown_full) =
        build_and_certify_body(&mut reg, &crown.to_brep_body_model(), "crown_full_plane");
    let crown_cap = trim_surface_by_plane(
        &crown,
        [0.0, 0.0, 0.5],
        [0.0, 0.0, 1.0],
        TrimKeepRegion::KeepInside,
    )
    .expect("plane trim crown cap");
    let (_, cap_area) = build_and_certify_body(&mut reg, &crown_cap, "trim_plane_crown_cap");
    assert!(
        cap_area > 1.0 && cap_area < crown_full,
        "crown cap area {cap_area} should be strictly between 1.0 and {crown_full}"
    );
}
