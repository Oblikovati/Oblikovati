// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn estimate_tolerances_from_spacing_scales_half_and_four_x() {
    let est = estimate_cloud_tolerances_from_spacing(0.5).expect("valid spacing");
    assert!((est.vertex_tolerance - 0.25).abs() < 1e-12);
    assert!((est.grouping_tolerance - 2.0).abs() < 1e-12);
}

#[test]
fn estimate_tolerances_from_grid_cloud_recovers_spacing() {
    let mut pts = Vec::new();
    for ix in 0..4 {
        for iy in 0..4 {
            pts.push([ix as f64 * 0.5, iy as f64 * 0.5, 0.0]);
        }
    }
    let cloud = PointCloud3D::new(pts).expect("cloud");
    let est = estimate_cloud_tolerances(&cloud).expect("estimated");
    assert!((est.median_spacing - 0.5).abs() < 1e-12);
    assert!((est.vertex_tolerance - 0.25).abs() < 1e-12);
    assert!((est.grouping_tolerance - 2.0).abs() < 1e-12);
}

#[test]
fn triangulate_point_cloud_meshes_curved_panel_with_unified_normals() {
    let mut pts = Vec::new();
    for ix in 0..4 {
        for iy in 0..4 {
            let x = ix as f64 * 2.0;
            let y = iy as f64 * 2.0;
            let z = 0.2 * (x * 0.2).sin();
            pts.push([x, y, z]);
        }
    }
    let cloud = PointCloud3D::new(pts).expect("cloud");
    let est = estimate_cloud_tolerances(&cloud).expect("est");
    let opts = CloudToMeshOptions {
        vertex_tolerance: 0.0,
        grouping_tolerance: est.grouping_tolerance,
        unify_normals: true,
        max_hole_edges: 50,
    };
    let mesh = triangulate_point_cloud(&cloud, &opts).expect("triangulated mesh");
    assert_eq!(mesh.vertices.len(), cloud.points.len());
    assert_eq!(mesh.triangles.len(), 18);
    assert!(mesh.face_normals().iter().all(|n| n[2] > 0.0));
}
