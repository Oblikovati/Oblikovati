// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for mesh vertex-normal offset (`ops_ext.rs`, #4258).

use super::{TriangleMesh, mesh_offset};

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
fn mesh_offset_shifts_vertices_along_normals() {
    let square = unit_square_mesh();
    let offset = mesh_offset(&square, 0.75).unwrap();
    for v in &offset.vertices {
        assert!((v[2] - 0.75).abs() < 1e-9);
    }
    assert!(mesh_offset(&square, f64::NAN).is_err());
}
