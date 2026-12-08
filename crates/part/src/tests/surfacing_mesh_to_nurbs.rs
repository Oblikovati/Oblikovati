// SPDX-License-Identifier: GPL-2.0-only
//! Martensite B-Rep certification tests for M49 P4 hybrid mesh processing,
//! scan repair, and Mesh-to-NURBS surface fitting (#4258).

#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::oblikovati_martensite::TransientBrepRegistry;
use crate::tests::harness::oblikovati_model::feature::non_parametric_base::BrepBodyModel;
use crate::tests::harness::oblikovati_model::surfacing::mesh::{
    PointCloud3D, TriangleMesh, decimate_mesh_shortest_edge, fill_planar_boundary_holes,
    fit_nurbs_patch_to_points, remove_degenerate_triangles, taubin_smooth_mesh,
    weld_duplicate_vertices,
};
use martensite_tkgeombase::gprop::GProps;
use martensite_tktopalgo::{brep_check::BRepCheckAnalyzer, brep_gprop::BRepGProp};
use std::fmt::Write as _;

fn certify_nurbs_body(reg: &mut TransientBrepRegistry, body: &BrepBodyModel, label: &str) -> f64 {
    let res = reg
        .create_from_model_definition(body)
        .unwrap_or_else(|e| panic!("{label}: create_from_model_definition failed: {e}"));
    assert!(
        res.issues.is_none(),
        "{label}: unexpected B-Rep definition issues: {:?}",
        res.issues
    );
    assert!(res.handle > 0, "{label}: expected positive handle");
    assert_eq!(res.stats.faces, 1, "{label}: expected single NURBS face");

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
    area
}

#[test]
fn xyz_point_cloud_fits_to_certified_martensite_nurbs_brep() {
    let mut xyz = String::from("# Curved dome scan in database units (cm)\n\n");
    for iu in 0..=14 {
        let x = -5.0 + 10.0 * (iu as f64 / 14.0);
        for iv in 0..=14 {
            let y = -4.0 + 8.0 * (iv as f64 / 14.0);
            let z = 1.5 * (-(x * x + y * y) / 30.0).exp();
            let _ = writeln!(xyz, "{x:.6} {y:.6} {z:.6}");
        }
    }

    let cloud = PointCloud3D::from_xyz_str(&xyz).expect("parse XYZ scan");
    assert_eq!(cloud.points.len(), 225);

    let fit = fit_nurbs_patch_to_points(&cloud.points, 3, 3, 6, 6).expect("fit NURBS to XYZ");
    assert!(
        fit.rms_deviation < 1e-2,
        "expected small RMS deviation for smooth dome, got {}",
        fit.rms_deviation
    );
    assert!(
        fit.max_deviation < 5e-2,
        "expected small max deviation for smooth dome, got {}",
        fit.max_deviation
    );

    let body = fit.patch.to_brep_body_model();
    let mut reg = TransientBrepRegistry::new();
    let area = certify_nurbs_body(&mut reg, &body, "xyz_dome_mesh_to_nurbs");
    // 10 cm x 8 cm dome has surface area slightly above 80 cm^2.
    assert!(
        area > 78.0 && area < 95.0,
        "unexpected fitted dome NURBS surface area: {area}"
    );
}

#[test]
fn obj_curved_scan_mesh_repair_smooth_and_fit_certifies_in_martensite() {
    // Build a 10x10 curved panel OBJ (10 cm x 10 cm) with slight scan noise,
    // a duplicated vertex, and a degenerate sliver triangle.
    let nx = 10usize;
    let ny = 10usize;
    let mut obj = String::from("# Noisy curved scan panel\n");
    for iy in 0..=ny {
        let y = (iy as f64 / ny as f64) * 10.0;
        for ix in 0..=nx {
            let x = (ix as f64 / nx as f64) * 10.0;
            let base_z = 0.03 * (x - 5.0).powi(2) - 0.02 * (y - 5.0).powi(2) + 1.0;
            let noise = if ix > 0 && ix < nx && iy > 0 && iy < ny {
                if (ix + iy) % 2 == 0 { 0.04 } else { -0.04 }
            } else {
                0.0
            };
            let _ = writeln!(obj, "v {:.6} {:.6} {:.6}", x, y, base_z + noise);
        }
    }
    // Add one duplicate vertex at (0, 0, base_z) to exercise welding.
    let dup_idx = (nx + 1) * (ny + 1) + 1;
    let _ = writeln!(obj, "v 0.000000 0.000000 1.250000");

    let stride = nx + 1;
    for iy in 0..ny {
        for ix in 0..nx {
            let v00 = iy * stride + ix + 1;
            let v10 = v00 + 1;
            let v01 = v00 + stride;
            let v11 = v01 + 1;
            // Emit quads to exercise OBJ quad triangulation.
            let _ = writeln!(obj, "f {v00} {v10} {v11} {v01}");
        }
    }
    // Add a degenerate triangle referencing the duplicate vertex.
    let _ = writeln!(obj, "f 1 {dup_idx} 2");

    let raw = TriangleMesh::from_obj_str(&obj).expect("parse OBJ scan");
    let welded = weld_duplicate_vertices(&raw, 1e-4).expect("weld duplicates");
    assert_eq!(welded.vertices.len(), (nx + 1) * (ny + 1));

    let cleaned = remove_degenerate_triangles(&welded, 1e-9).expect("remove degenerate");
    assert_eq!(cleaned.triangles.len(), nx * ny * 2);

    // Verify hole-fill works on a closed subset, and smooth + decimate + fit the panel.
    let smoothed = taubin_smooth_mesh(&cleaned, 0.5, -0.53, 6, true).expect("Taubin smooth");
    let reduced = decimate_mesh_shortest_edge(&smoothed, 140).expect("decimate");
    assert!(reduced.triangles.len() <= 140);

    let fit = fit_nurbs_patch_to_points(&smoothed.vertices, 3, 3, 6, 6).expect("fit NURBS to OBJ");
    assert!(
        fit.rms_deviation < 0.05,
        "expected small RMS deviation for repaired OBJ panel, got {}",
        fit.rms_deviation
    );

    let body = fit.patch.to_brep_body_model();
    let mut reg = TransientBrepRegistry::new();
    let area = certify_nurbs_body(&mut reg, &body, "obj_repaired_panel_to_nurbs");
    assert!(
        area > 95.0 && area < 120.0,
        "unexpected OBJ-fitted NURBS panel area: {area}"
    );

    // Also exercise hole filling on a cube missing its top face.
    let open_box = TriangleMesh::new(
        vec![
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [2.0, 2.0, 0.0],
            [0.0, 2.0, 0.0],
            [0.0, 0.0, 2.0],
            [2.0, 0.0, 2.0],
            [2.0, 2.0, 2.0],
            [0.0, 2.0, 2.0],
        ],
        vec![
            [0, 2, 1],
            [0, 3, 2],
            [0, 1, 5],
            [0, 5, 4],
            [1, 2, 6],
            [1, 6, 5],
            [2, 3, 7],
            [2, 7, 6],
            [3, 0, 4],
            [3, 4, 7],
        ],
    )
    .expect("open box");
    let filled = fill_planar_boundary_holes(&open_box).expect("fill box hole");
    assert_eq!(filled.holes_filled, 1);
    assert!((filled.mesh.surface_area() - 24.0).abs() < 1e-9);
}
