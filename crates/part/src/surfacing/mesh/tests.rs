// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for M49 P4 hybrid triangle mesh I/O, scan repair, smoothing,
//! decimation, planar slicing, and Mesh-to-NURBS surface fitting (#4258).

use super::*;

fn make_grid_mesh(
    nx: usize,
    ny: usize,
    width: f64,
    height: f64,
    z_fn: impl Fn(f64, f64) -> f64,
) -> TriangleMesh {
    let mut vertices = Vec::with_capacity((nx + 1) * (ny + 1));
    for iy in 0..=ny {
        let y = (iy as f64 / ny as f64) * height;
        for ix in 0..=nx {
            let x = (ix as f64 / nx as f64) * width;
            vertices.push([x, y, z_fn(x, y)]);
        }
    }
    let mut triangles = Vec::with_capacity(nx * ny * 2);
    let stride = nx + 1;
    for iy in 0..ny {
        for ix in 0..nx {
            let v00 = iy * stride + ix;
            let v10 = v00 + 1;
            let v01 = v00 + stride;
            let v11 = v01 + 1;
            triangles.push([v00, v10, v11]);
            triangles.push([v00, v11, v01]);
        }
    }
    TriangleMesh::new(vertices, triangles).expect("valid grid mesh")
}

#[test]
fn obj_parse_triangulates_quads_and_roundtrips() {
    let obj = "\
# unit square quad + triangle
v 0 0 0
v 2 0 0
v 2 2 0
v 0 2 0
f 1/1/1 2/2/1 3/3/1 4/4/1
";
    let mesh = TriangleMesh::from_obj_str(obj).expect("parse quad OBJ");
    assert_eq!(mesh.vertices.len(), 4);
    assert_eq!(mesh.triangles.len(), 2);
    assert!((mesh.surface_area() - 4.0).abs() < 1e-12);

    let (lo, hi) = mesh.bounding_box().expect("bbox");
    assert_eq!(lo, [0.0, 0.0, 0.0]);
    assert_eq!(hi, [2.0, 2.0, 0.0]);

    for n in mesh.face_normals() {
        assert!((n[2] - 1.0).abs() < 1e-12);
    }
    for vn in mesh.vertex_normals() {
        assert!((vn[2] - 1.0).abs() < 1e-12);
    }

    let roundtrip = TriangleMesh::from_obj_str(&mesh.to_obj_str()).expect("roundtrip OBJ");
    assert_eq!(roundtrip.triangles, mesh.triangles);
    assert!((roundtrip.surface_area() - 4.0).abs() < 1e-9);
}

/// The arrow has its inner corner opposite its first corner, and it is in an oblique plane.
#[test]
fn an_obj_polygon_that_is_not_convex_keeps_its_area_and_its_side() {
    let corners = [[0.0, 0.0], [4.0, 1.0], [1.0, 1.0], [1.0, 4.0]];
    for start in 0..4 {
        let vertices = (0..4).map(|at| corners[(start + at) % 4]);
        let lines = vertices.map(|[x, y]| format!("v {x} {y} {}\n", x + 2.0 * y));
        let obj = lines.collect::<String>() + "f 1 2 3 4\n";
        let mesh = TriangleMesh::from_obj_str(&obj).expect("arrow");
        // The plane z = x + 2y makes each area larger by the length of [-1, -2, 1].
        let expected = 3.0 * 6.0_f64.sqrt();
        assert!((mesh.surface_area() - expected).abs() < 1e-12, "{start}");
        assert!(mesh.face_normals().iter().all(|normal| normal[2] > 0.0));
    }
}

#[test]
fn an_obj_polygon_with_sides_that_cross_is_refused_with_its_line() {
    let bow = "v 0 0 0\nv 2 2 0\nv 2 0 0\nv 0 2 0\nf 1 2 3 4\n";
    let refused = TriangleMesh::from_obj_str(bow).expect_err("a bow tie");
    let text = refused.to_string();
    assert!(text.contains("line 5") && text.contains("cross"), "{text}");
}

#[test]
fn obj_parse_rejects_bad_indices_and_non_finite() {
    assert!(TriangleMesh::from_obj_str("v 0 NaN 0\n").is_err());
    assert!(TriangleMesh::from_obj_str("v 0 0 0\nv 1 0 0\nv 0 1 0\nf 0 1 2\n").is_err());
    assert!(TriangleMesh::from_obj_str("v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 9\n").is_err());
}

#[test]
fn xyz_point_cloud_parse_and_roundtrip() {
    let xyz = "\
# sample scan cloud

0.0 0.0 1.5
1.0, 2.0, 3.5
# trailing comment
-1.5 4.25 0.0 0.0 0.0 1.0
";
    let cloud = PointCloud3D::from_xyz_str(xyz).expect("parse XYZ");
    assert_eq!(cloud.points.len(), 3);
    assert_eq!(cloud.points[1], [1.0, 2.0, 3.5]);
    let (lo, hi) = cloud.bounding_box().expect("bbox");
    assert_eq!(lo, [-1.5, 0.0, 0.0]);
    assert_eq!(hi, [1.0, 4.25, 3.5]);

    let rt = PointCloud3D::from_xyz_str(&cloud.to_xyz_str()).expect("roundtrip XYZ");
    assert_eq!(rt.points.len(), 3);
    assert!((rt.points[2][0] - (-1.5)).abs() < 1e-9);

    assert!(PointCloud3D::from_xyz_str("1.0 2.0\n").is_err());
    assert!(PointCloud3D::from_xyz_str("1.0 inf 3.0\n").is_err());
}

#[test]
fn weld_and_remove_degenerate_cleans_scan_mesh() {
    let mesh = TriangleMesh::new(
        vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [1.0 + 1e-7, 0.0, 0.0], // duplicate of 1
            [0.0, 1.0 - 1e-7, 0.0], // duplicate of 2
            [1.0, 1.0, 0.0],
            [0.5, 0.0, 0.0], // collinear with 0 and 1
        ],
        vec![
            [0, 1, 2],
            [3, 5, 4],
            [0, 1, 6], // collinear degenerate
            [1, 3, 2], // collapses on weld
        ],
    )
    .expect("valid raw mesh");

    let welded = weld_duplicate_vertices(&mesh, 1e-5).expect("weld");
    assert_eq!(welded.vertices.len(), 5);
    assert_eq!(welded.triangles.len(), 3);

    let clean = remove_degenerate_triangles(&welded, 1e-9).expect("remove degenerate");
    assert_eq!(clean.triangles.len(), 2);
    assert!((clean.surface_area() - 1.0).abs() < 1e-9);
}

#[test]
fn fill_planar_boundary_holes_closes_interior_quad_hole() {
    // 3x3 planar grid (18 triangles, area 9.0) with center cell (2 triangles) removed.
    let mut grid = make_grid_mesh(3, 3, 3.0, 3.0, |_, _| 0.0);
    // Center cell is (ix=1, iy=1), triangle indices 2*(1*3 + 1) = 8 and 9.
    grid.triangles.remove(9);
    grid.triangles.remove(8);
    assert!((grid.surface_area() - 8.0).abs() < 1e-12);

    // Note: an open grid has an outer boundary loop + an inner hole loop;
    // filling closes both or we can test a closed box with one missing face.
    let box_mesh = TriangleMesh::new(
        vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 1.0],
            [1.0, 1.0, 1.0],
            [0.0, 1.0, 1.0],
        ],
        vec![
            // bottom (z=0)
            [0, 2, 1],
            [0, 3, 2],
            // front (y=0)
            [0, 1, 5],
            [0, 5, 4],
            // right (x=1)
            [1, 2, 6],
            [1, 6, 5],
            // back (y=1)
            [2, 3, 7],
            [2, 7, 6],
            // left (x=0)
            [3, 0, 4],
            [3, 4, 7],
            // top (z=1) intentionally omitted -> 1 quad hole!
        ],
    )
    .expect("open-top box");
    assert!((box_mesh.surface_area() - 5.0).abs() < 1e-12);

    let report = fill_planar_boundary_holes(&box_mesh).expect("fill holes");
    assert_eq!(report.holes_filled, 1);
    assert_eq!(report.triangles_added, 2);
    assert!((report.mesh.surface_area() - 6.0).abs() < 1e-12);
    // Running hole-fill again finds zero remaining holes.
    let second = fill_planar_boundary_holes(&report.mesh).expect("second fill");
    assert_eq!(second.holes_filled, 0);
}

/// A strip of facets whose border crosses itself on its plane has no flat patch (#4400).
#[test]
fn a_hole_that_crosses_itself_stays_open_with_a_reason() {
    let corners = [[0.0, 0.0], [4.0, 3.0], [4.0, 0.0], [0.0, 2.0]];
    let mut vertices: Vec<[f64; 3]> = corners.iter().map(|[x, y]| [*x, *y, 0.0]).collect();
    vertices.extend(corners.iter().map(|[x, y]| [*x, *y, 5.0]));
    let wall = |a: usize| {
        let b = (a + 1) % 4;
        [[a, b, b + 4], [a, b + 4, a + 4]]
    };
    let mesh = TriangleMesh::new(vertices, (0..4).flat_map(wall).collect()).unwrap();
    let report = fill_planar_boundary_holes(&mesh).unwrap();
    assert_eq!((report.holes_filled, report.holes_refused.len()), (0, 2));
    assert!(
        report.holes_refused[0].contains("cross"),
        "{:?}",
        report.holes_refused
    );
}

#[test]
fn taubin_smooth_reduces_noise_and_locks_boundary() {
    let mut mesh = make_grid_mesh(6, 6, 6.0, 6.0, |x, y| {
        0.5 * (x * std::f64::consts::PI / 6.0).sin() * (y * std::f64::consts::PI / 6.0).sin()
    });
    // Add alternating high-frequency noise to interior vertices only.
    for iy in 1..6 {
        for ix in 1..6 {
            let idx = iy * 7 + ix;
            let sign = if (ix + iy) % 2 == 0 { 1.0 } else { -1.0 };
            mesh.vertices[idx][2] += 0.15 * sign;
        }
    }
    let before_boundary = mesh.vertices[0];
    let smooth = taubin_smooth_mesh(&mesh, 0.5, -0.53, 8, true).expect("taubin smooth");
    assert_eq!(smooth.vertices[0], before_boundary);

    // Measure interior roughness (deviation from clean sine surface) before vs after.
    let rms_err = |m: &TriangleMesh| -> f64 {
        let mut sum = 0.0;
        let mut cnt = 0;
        for iy in 1..6 {
            for ix in 1..6 {
                let p = m.vertices[iy * 7 + ix];
                let exact = 0.5
                    * (p[0] * std::f64::consts::PI / 6.0).sin()
                    * (p[1] * std::f64::consts::PI / 6.0).sin();
                sum += (p[2] - exact).powi(2);
                cnt += 1;
            }
        }
        (sum / cnt as f64).sqrt()
    };
    assert!(rms_err(&smooth) < rms_err(&mesh) * 0.35);
}

#[test]
fn decimate_shortest_edge_reduces_triangles_cleanly() {
    let mesh = make_grid_mesh(6, 6, 6.0, 6.0, |x, y| 0.05 * (x - 3.0) * (y - 3.0));
    assert_eq!(mesh.triangles.len(), 72);
    let orig_area = mesh.surface_area();

    let decimated = decimate_mesh_shortest_edge(&mesh, 36).expect("decimate");
    decimated.validate().expect("decimated mesh valid");
    assert!(decimated.triangles.len() <= 36);
    assert!(decimated.triangles.len() >= 16);
    assert!((decimated.surface_area() - orig_area).abs() < 1.0);
}

#[test]
fn slice_mesh_with_plane_extracts_ordered_section_polyline() {
    let mesh = make_grid_mesh(5, 5, 10.0, 10.0, |x, y| 0.02 * x * x + 0.01 * y);
    let contours = slice_mesh_with_plane(&mesh, [0.0, 5.0, 0.0], [0.0, 1.0, 0.0]).expect("slice");
    assert_eq!(contours.len(), 1);
    let poly = &contours[0];
    assert!(poly.len() >= 6);
    for p in poly {
        assert!((p[1] - 5.0).abs() < 1e-6);
    }
    // Verify consecutive ordering along X (monotonically increasing or decreasing).
    let increasing = poly.windows(2).all(|w| w[1][0] >= w[0][0] - 1e-6);
    let decreasing = poly.windows(2).all(|w| w[1][0] <= w[0][0] + 1e-6);
    assert!(
        increasing || decreasing,
        "section polyline should be ordered"
    );
}

#[test]
fn fit_nurbs_patch_reconstructs_curved_point_cloud_accurately() {
    let mut points = Vec::new();
    for iu in 0..=12 {
        let x = -4.0 + 8.0 * (iu as f64 / 12.0);
        for iv in 0..=12 {
            let y = -3.0 + 6.0 * (iv as f64 / 12.0);
            let z = 0.08 * x * x - 0.05 * y * y + 0.02 * x * y + 1.5;
            points.push([x, y, z]);
        }
    }
    let report = fit_nurbs_patch_to_points(&points, 3, 3, 5, 5).expect("fit NURBS");
    assert!(
        report.rms_deviation < 1e-4,
        "quadratic surface fit should have tiny RMS deviation, got {}",
        report.rms_deviation
    );
    assert!(
        report.max_deviation < 1e-3,
        "quadratic surface fit should have tiny max deviation, got {}",
        report.max_deviation
    );
    assert_eq!(report.patch.poles_u(), 5);
    assert_eq!(report.patch.poles_v(), 5);
}

#[test]
fn fit_nurbs_rejects_invalid_inputs_and_collinear_points() {
    let pts = vec![[0.0, 0.0, 0.0]; 20];
    assert!(fit_nurbs_patch_to_points(&pts, 0, 3, 4, 4).is_err());
    assert!(fit_nurbs_patch_to_points(&pts, 3, 3, 3, 4).is_err());
    assert!(fit_nurbs_patch_to_points(&pts[..10], 3, 3, 4, 4).is_err());
    // Degenerate collinear points -> SingularFit.
    let line: Vec<[f64; 3]> = (0..25).map(|i| [i as f64, 0.0, 0.0]).collect();
    assert!(matches!(
        fit_nurbs_patch_to_points(&line, 2, 2, 4, 4),
        Err(MeshError::SingularFit(_))
    ));
}
