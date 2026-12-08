// SPDX-License-Identifier: GPL-2.0-only
//! Martensite B-Rep certification tests for M49 P4 SubD modeling, Catmull-Clark subdivision,
//! and exact SubD-to-NURBS bicubic B-spline conversion (#4257).

#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::oblikovati_martensite::TransientBrepRegistry;
use crate::tests::harness::oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::tests::harness::oblikovati_model::surfacing::subd::{
    SubdCage, SubdNurbsConversion, subd_extrude_face, subd_set_edge_crease, subd_to_nurbs_patches,
};
use martensite_tkbrep::topods::Shape;
use martensite_tkgeombase::gprop::GProps;
use martensite_tktopalgo::{brep_check::BRepCheckAnalyzer, brep_gprop::BRepGProp};

fn certify_subd_conversion(
    reg: &mut TransientBrepRegistry,
    conv: &SubdNurbsConversion,
    label: &str,
) -> (Shape, f64) {
    let res = reg
        .create_from_model_definition(&conv.brep_body)
        .unwrap_or_else(|e| panic!("{label}: create_from_model_definition failed: {e}"));
    assert!(
        res.issues.is_none(),
        "{label}: unexpected B-Rep definition issues: {:?}",
        res.issues
    );
    assert!(res.handle > 0, "{label}: expected positive handle");
    assert_eq!(
        res.stats.faces, conv.regular_face_count as i64,
        "{label}: face count mismatch"
    );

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
    assert!(valid, "{label}: BRepCheckAnalyzer reported invalid B-Rep");

    let mut props = GProps::new();
    BRepGProp::surface_properties(&shape, &mut props, false, false)
        .unwrap_or_else(|e| panic!("{label}: surface_properties failed: {e}"));
    let area = props.mass().abs();
    assert!(
        area.is_finite() && area > 1e-3,
        "{label}: expected positive surface area, got {area}"
    );
    (shape, area)
}

/// Estimate mean curvature magnitude via central finite differences of first derivatives
/// and verify every patch has non-degenerate normals and smooth, bounded curvature.
fn assert_smooth_curvature(patches: &[NurbsSurfacePatch], max_abs_mean_curv: f64, label: &str) {
    let eps = 1e-4;
    for (pi, patch) in patches.iter().enumerate() {
        for &(u, v) in &[(0.25, 0.25), (0.5, 0.5), (0.75, 0.75)] {
            let su = patch.du(u, v);
            let sv = patch.dv(u, v);
            let n = patch
                .normal(u, v)
                .unwrap_or_else(|| panic!("{label}: patch {pi} degenerate normal at ({u}, {v})"));
            let suu = diff3(patch.du(u + eps, v), patch.du(u - eps, v), 2.0 * eps);
            let suv = diff3(patch.du(u, v + eps), patch.du(u, v - eps), 2.0 * eps);
            let svv = diff3(patch.dv(u, v + eps), patch.dv(u, v - eps), 2.0 * eps);

            let e = dot3(su, su);
            let f = dot3(su, sv);
            let g = dot3(sv, sv);
            let denom = e * g - f * f;
            assert!(
                denom > 1e-12,
                "{label}: patch {pi} singular first fundamental form at ({u}, {v})"
            );

            let l = dot3(suu, n);
            let m = dot3(suv, n);
            let n2 = dot3(svv, n);
            let mean_curv = (e * n2 - 2.0 * f * m + g * l) / (2.0 * denom);
            let gauss_curv = (l * n2 - m * m) / denom;
            assert!(
                mean_curv.is_finite() && gauss_curv.is_finite(),
                "{label}: patch {pi} non-finite curvature H={mean_curv}, K={gauss_curv}"
            );
            assert!(
                mean_curv.abs() <= max_abs_mean_curv,
                "{label}: patch {pi} excessive curvature |H|={} > {max_abs_mean_curv}",
                mean_curv.abs()
            );
        }
    }
}

fn diff3(a: [f64; 3], b: [f64; 3], scale: f64) -> [f64; 3] {
    [
        (a[0] - b[0]) / scale,
        (a[1] - b[1]) / scale,
        (a[2] - b[2]) / scale,
    ]
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[test]
fn subd_plane_grid_converts_to_certified_nurbs_brep_with_smooth_curvature() {
    let mut grid = SubdCage::plane_grid(4, 4, 8.0, 8.0).expect("plane_grid");
    for p in &mut grid.vertices {
        let r2 = p[0] * p[0] + p[1] * p[1];
        p[2] = 1.2 * (-r2 / 14.0).exp();
    }

    let conv = subd_to_nurbs_patches(&grid, 1).expect("subd_to_nurbs_patches");
    assert_eq!(conv.regular_face_count, 36);

    let mut reg = TransientBrepRegistry::new();
    let (_shape, area) = certify_subd_conversion(&mut reg, &conv, "subd_plane_grid");
    // 6x6 interior quads of an 8x8 cm grid cover ~6x6 cm = 36 cm^2, slightly larger due to dome.
    assert!(
        area > 30.0 && area < 50.0,
        "unexpected plane grid NURBS area: {area}"
    );
    assert_smooth_curvature(&conv.patches, 2.0, "subd_plane_grid");
}

#[test]
fn extruded_subd_box_converts_to_certified_nurbs_brep_with_smooth_curvature() {
    let bx = SubdCage::box_cage(4.0, 4.0, 4.0).expect("box_cage");
    let extruded = subd_extrude_face(&bx, 1, [0.0, 0.0, 3.0]).expect("extrude top face");

    // Pre-subdivide 2 levels so all extraordinary valence-3/5 vertices are isolated.
    let conv = subd_to_nurbs_patches(&extruded, 2).expect("extruded box to NURBS");
    assert!(conv.regular_face_count >= 100);

    let mut reg = TransientBrepRegistry::new();
    let (_shape, area) = certify_subd_conversion(&mut reg, &conv, "extruded_subd_box");
    assert!(
        area > 40.0,
        "expected substantial positive area for extruded SubD box, got {area}"
    );
    assert_smooth_curvature(&conv.patches, 10.0, "extruded_subd_box");
}

#[test]
fn creased_subd_cage_obj_roundtrip_certifies_in_martensite() {
    let mut grid = SubdCage::plane_grid(4, 4, 8.0, 8.0).expect("plane_grid");
    for p in &mut grid.vertices {
        p[2] = 0.6 * (p[0] * 0.4).cos() * (p[1] * 0.4).cos();
    }
    // Crease a central edge with sharpness 1.0 and round-trip through Wavefront OBJ.
    let center_v = 2 * 5 + 2;
    let right_v = 3 * 5 + 2;
    let creased = subd_set_edge_crease(&grid, center_v, right_v, 1.0).expect("set crease");
    let roundtripped = SubdCage::from_obj_str(&creased.to_obj_str()).expect("OBJ roundtrip");
    assert_eq!(roundtripped.edge_creases, creased.edge_creases);

    let conv = subd_to_nurbs_patches(&roundtripped, 1).expect("creased grid to NURBS");
    let mut reg = TransientBrepRegistry::new();
    let (_shape, area) = certify_subd_conversion(&mut reg, &conv, "creased_subd_obj");
    assert!(area > 30.0);
    assert_smooth_curvature(&conv.patches, 5.0, "creased_subd_obj");
}
