// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for extended triangle mesh operations (`ops_ext.rs`, #4258).

use super::{
    TriangleMesh, mesh_collar, mesh_cut_with_plane, mesh_extract_boundaries, mesh_offset,
    mesh_reverse_orientation, mesh_stitch,
};

fn unit_square_mesh() -> TriangleMesh {
    TriangleMesh::new(
        vec![
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [2.0, 2.0, 0.0],
            [0.0, 2.0, 0.0],
        ],
        vec![[0, 1, 2], [0, 2, 3]],
    )
    .unwrap()
}

#[test]
fn mesh_cut_with_plane_and_stitch_roundtrip_preserves_area() {
    let square = unit_square_mesh();
    let (pos, neg) = mesh_cut_with_plane(&square, [1.0, 0.0, 0.0], [1.0, 0.0, 0.0]).unwrap();
    assert!(!pos.triangles.is_empty());
    assert!(!neg.triangles.is_empty());
    assert!((pos.surface_area() - 2.0).abs() < 1e-9);
    assert!((neg.surface_area() - 2.0).abs() < 1e-9);
    for v in &pos.vertices {
        assert!(v[0] >= 1.0 - 1e-9);
    }
    for v in &neg.vertices {
        assert!(v[0] <= 1.0 + 1e-9);
    }

    let stitched = mesh_stitch(&pos, &neg, 1e-6).unwrap();
    assert!((stitched.surface_area() - square.surface_area()).abs() < 1e-9);
    let loops = mesh_extract_boundaries(&stitched).unwrap();
    assert_eq!(loops.len(), 1);
}

#[test]
fn mesh_extract_boundaries_and_collar_extend_open_square() {
    let square = unit_square_mesh();
    let loops = mesh_extract_boundaries(&square).unwrap();
    assert_eq!(loops.len(), 1);
    assert_eq!(loops[0].len(), 4);

    let collared = mesh_collar(&square, &loops[0], [0.0, 0.0, 1.0], 1.5).unwrap();
    // 2 base triangles + 4 * 2 collar triangles = 10 triangles.
    assert_eq!(collared.triangles.len(), 10);
    // Area = 4 (base) + 4 * (2 * 1.5) = 16.
    assert!((collared.surface_area() - 16.0).abs() < 1e-9);
    // After collar, only the top rim is open (1 boundary loop of 4 vertices at z=1.5).
    let top_loops = mesh_extract_boundaries(&collared).unwrap();
    assert_eq!(top_loops.len(), 1);
    for &vi in &top_loops[0] {
        assert!((collared.vertices[vi][2] - 1.5).abs() < 1e-9);
    }
}

#[test]
fn mesh_offset_and_reverse_orientation_behave_cleanly() {
    let square = unit_square_mesh();
    let offset = mesh_offset(&square, 0.75).unwrap();
    for v in &offset.vertices {
        assert!((v[2] - 0.75).abs() < 1e-9);
    }

    let flipped = mesh_reverse_orientation(&square).unwrap();
    for n in flipped.face_normals() {
        assert!((n[2] + 1.0).abs() < 1e-9);
    }
}
