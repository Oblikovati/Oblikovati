// SPDX-License-Identifier: GPL-2.0-only
//! Martensite B-Rep certification tests for M49 P2 curve editing, surface continuity alignment,
//! surface rebuild, isoparm detaching, and hull fairing (#4254).

#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::oblikovati_martensite::TransientBrepRegistry;
use crate::tests::harness::oblikovati_model::feature::non_parametric_base::{
    BrepBodyModel, BrepFaceModel, BrepLumpModel, BrepShellModel, BrepSurfaceModel,
};
use crate::tests::harness::oblikovati_model::surfacing::align_rebuild::{
    align_surface_edge, detach_curve_at, detach_surface, elevate_curve_degree, fair_curve,
    fair_surface, insert_curve_knot, measure_surface_edge_continuity, offset_curve_planar,
    rebuild_curve, rebuild_surface, surface_bending_energy,
};
use crate::tests::harness::oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::tests::harness::oblikovati_model::surfacing::{
    ClassAContinuityTolerances, ContinuityOrder, NurbsCurve3D, SurfaceBoundaryEdge,
};
use martensite_tkbrep::{topexp, toptools::IndexedDataMapOfShapeListOfShape};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tktopalgo::brep_check::BRepCheckAnalyzer;

fn build_curved_patch(x_offset: f64, z_tilt: f64, z_gap: f64) -> NurbsSurfacePatch {
    let u_knots = vec![0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0];
    let v_knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    let mut grid = Vec::with_capacity(5);
    for iu in 0..5 {
        let u = iu as f64 / 4.0;
        let x = x_offset + u * 8.0;
        let mut row = Vec::with_capacity(4);
        for iv in 0..4 {
            let v = iv as f64 / 3.0;
            let y = v * 6.0;
            let z = z_gap
                + 1.0 * (u * std::f64::consts::PI).sin()
                + 0.35 * (v * std::f64::consts::PI).sin()
                + z_tilt * u * u;
            row.push([x, y, z]);
        }
        grid.push(row);
    }
    NurbsSurfacePatch::new(4, 3, u_knots, v_knots, grid, None).expect("curved patch")
}

fn two_patch_body(a: &NurbsSurfacePatch, b: &NurbsSurfacePatch) -> BrepBodyModel {
    BrepBodyModel {
        solid: false,
        vertices: Vec::new(),
        edges: Vec::new(),
        faces: vec![
            BrepFaceModel {
                surface: BrepSurfaceModel {
                    kind: "bspline".to_string(),
                    bspline: Some(a.to_bspline_surface_model()),
                    ..Default::default()
                },
                ..Default::default()
            },
            BrepFaceModel {
                surface: BrepSurfaceModel {
                    kind: "bspline".to_string(),
                    bspline: Some(b.to_bspline_surface_model()),
                    ..Default::default()
                },
                ..Default::default()
            },
        ],
        lumps: vec![BrepLumpModel {
            shells: vec![BrepShellModel { faces: vec![0, 1] }],
            wires: Vec::new(),
        }],
    }
}

fn assert_stitched_pair_certified(
    reg: &mut TransientBrepRegistry,
    a: &NurbsSurfacePatch,
    b: &NurbsSurfacePatch,
    label: &str,
) {
    let body = two_patch_body(a, b);
    let res = reg
        .create_from_model_definition(&body)
        .unwrap_or_else(|e| panic!("{label}: create_from_model_definition failed: {e}"));
    assert!(res.issues.is_none(), "{label}: issues {:?}", res.issues);
    reg.certify_handle(res.handle)
        .unwrap_or_else(|e| panic!("{label}: certify_handle failed: {e}"));

    assert_eq!(res.stats.shells, 1, "{label}: expected 1 sewn shell");
    assert_eq!(res.stats.faces, 2, "{label}: expected 2 faces");

    let shape = reg
        .shape_for_handle(res.handle)
        .unwrap_or_else(|e| panic!("{label}: shape_for_handle failed: {e}"));
    let valid = BRepCheckAnalyzer::new(shape, true, false, false)
        .expect("BRepCheckAnalyzer::new")
        .is_valid()
        .expect("is_valid");
    assert!(valid, "{label}: BRepCheckAnalyzer invalid");

    // Verify exactly 1 shared edge (attached to 2 faces) and 6 free boundary edges (7 unique edges).
    let mut edge_faces = IndexedDataMapOfShapeListOfShape::default();
    topexp::map_shapes_and_ancestors(shape, ShapeEnum::Edge, ShapeEnum::Face, &mut edge_faces)
        .expect("map_shapes_and_ancestors");
    let mut shared_edges = 0usize;
    let mut free_edges = 0usize;
    for i in 1..=edge_faces.extent() {
        let count = edge_faces.find_from_index(i).expect("edge face list").len();
        if count == 2 {
            shared_edges += 1;
        } else if count == 1 {
            free_edges += 1;
        }
    }
    assert_eq!(shared_edges, 1, "{label}: expected 1 shared edge");
    assert_eq!(free_edges, 6, "{label}: expected 6 free edges");
}

#[test]
fn aligned_g0_g1_g2_surface_pairs_certify_and_stitch_into_single_shell() {
    let master = build_curved_patch(0.0, 0.35, 0.0);
    let slave = build_curved_patch(8.0, -0.8, 0.4);
    let tol = ClassAContinuityTolerances::default();
    let mut reg = TransientBrepRegistry::new();

    for (label, order) in [
        ("aligned_g0", ContinuityOrder::G0Position),
        ("aligned_g1", ContinuityOrder::G1Tangent),
        ("aligned_g2", ContinuityOrder::G2Curvature),
    ] {
        let aligned = align_surface_edge(
            &master,
            SurfaceBoundaryEdge::UMax,
            &slave,
            SurfaceBoundaryEdge::UMin,
            order,
        )
        .unwrap_or_else(|e| panic!("{label}: align_surface_edge failed: {e}"));

        let report = measure_surface_edge_continuity(
            &master,
            SurfaceBoundaryEdge::UMax,
            &aligned,
            SurfaceBoundaryEdge::UMin,
            17,
        )
        .expect("measure continuity");
        assert!(report.meets(order, tol), "{label}: {report:?}");

        assert_stitched_pair_certified(&mut reg, &master, &aligned, label);
    }
}

#[test]
fn rebuilt_faired_and_detached_surfaces_certify_in_martensite() {
    let patch = build_curved_patch(0.0, 0.4, 0.0);
    let mut reg = TransientBrepRegistry::new();

    let orig_res = reg
        .create_from_model_definition(&patch.to_brep_body_model())
        .expect("original patch");
    reg.certify_handle(orig_res.handle).expect("certify orig");
    let orig_area = reg
        .surfacing_metrics(orig_res.handle)
        .expect("orig metrics")
        .surface_area;

    // 1. Rebuild surface.
    let rebuilt = rebuild_surface(&patch, 4, 3, 2, 2).expect("rebuild surface");
    assert!(rebuilt.max_deviation < 1e-10);
    let reb_res = reg
        .create_from_model_definition(&rebuilt.patch.to_brep_body_model())
        .expect("rebuilt patch");
    reg.certify_handle(reb_res.handle).expect("certify rebuilt");
    let reb_area = reg
        .surfacing_metrics(reb_res.handle)
        .expect("rebuilt metrics")
        .surface_area;
    assert!(
        (reb_area - orig_area).abs() / orig_area < 1e-4,
        "rebuilt area {reb_area} vs original {orig_area}"
    );

    // 2. Fair noisy surface.
    let mut noisy = patch.clone();
    noisy.cv_grid[2][1][2] += 1.2;
    noisy.cv_grid[2][2][2] -= 1.1;
    let faired = fair_surface(&noisy, 0.5, 10, true).expect("fair surface");
    assert!(surface_bending_energy(&faired) < surface_bending_energy(&noisy));
    let fair_res = reg
        .create_from_model_definition(&faired.to_brep_body_model())
        .expect("faired patch");
    reg.certify_handle(fair_res.handle).expect("certify faired");

    // 3. Detach surface in U and certify both halves individually and stitched together.
    let (left, right) = detach_surface(&patch, true, 0.5).expect("detach U");
    let l_res = reg
        .create_from_model_definition(&left.to_brep_body_model())
        .expect("left half");
    reg.certify_handle(l_res.handle).expect("certify left");
    let r_res = reg
        .create_from_model_definition(&right.to_brep_body_model())
        .expect("right half");
    reg.certify_handle(r_res.handle).expect("certify right");
    let combined_area = reg.surfacing_metrics(l_res.handle).unwrap().surface_area
        + reg.surfacing_metrics(r_res.handle).unwrap().surface_area;
    assert!(
        (combined_area - orig_area).abs() / orig_area < 1e-4,
        "detached combined area {combined_area} vs original {orig_area}"
    );
    assert_stitched_pair_certified(&mut reg, &left, &right, "detached_u_stitched");
}

#[test]
fn edited_nurbs_curves_certify_in_martensite() {
    let base = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [2.0, 2.5, 0.0],
            [5.0, -1.5, 0.0],
            [8.0, 1.8, 0.0],
            [11.0, 0.0, 0.0],
        ],
        None,
    )
    .expect("base curve");

    let knotted = insert_curve_knot(&base, 0.4, 1).expect("knot insert");
    let (left, right) = detach_curve_at(&base, 0.5).expect("detach");
    let elevated = elevate_curve_degree(&base, 5).expect("elevate");
    let rebuilt = rebuild_curve(&base, 3, 5).expect("rebuild").curve;
    let offset = offset_curve_planar(&base, [0.0, 0.0, 1.0], 0.8).expect("offset");
    let faired = fair_curve(&base, 0.5, 8).expect("fair");

    let mut reg = TransientBrepRegistry::new();
    for (label, curve) in [
        ("knotted", &knotted),
        ("detach_left", &left),
        ("detach_right", &right),
        ("elevated", &elevated),
        ("rebuilt", &rebuilt),
        ("offset", &offset),
        ("faired", &faired),
    ] {
        let res = reg
            .create_from_model_definition(&curve.to_brep_body_model())
            .unwrap_or_else(|e| panic!("{label}: create failed: {e}"));
        assert!(res.issues.is_none(), "{label}: issues {:?}", res.issues);
        reg.certify_handle(res.handle)
            .unwrap_or_else(|e| panic!("{label}: certify failed: {e}"));
        assert_eq!(res.stats.edges, 1, "{label}: expected 1 edge");
    }
}
