// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn color_admission_requires_opaque_neighbors_with_identical_bits() {
    let triangle = |color| ViewportTriangle {
        positions: [[0.; 3]; 3],
        normals: None,
        color,
        face_index: None,
    };
    let red = triangle([0., 0.5, 1., 1.]);
    let signed_zero = triangle([-0., 0.5, 1., 1.]);
    let translucent = triangle([0., 0.5, 1., 0.5]);
    let order = [red, red, signed_zero, red, red, translucent, translucent];
    let resolved = resolve_triangles(&order, MeshDebug::default());
    let sizes = resolved
        .chunk_by(same_opaque_batch)
        .map(<[_]>::len)
        .collect::<Vec<_>>();
    assert_eq!(sizes, [2, 1, 2, 1, 1]);
}

#[test]
fn one_array_preserves_each_triangles_winding_and_flat_normal() {
    let forward = ViewportTriangle {
        positions: [[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]],
        normals: None,
        color: [1.; 4],
        face_index: None,
    };
    let backward = ViewportTriangle {
        positions: [[0., 0., 1.], [0., 1., 1.], [1., 0., 1.]],
        ..forward
    };
    let batch = [forward, backward];
    let resolved = resolve_triangles(&batch, MeshDebug::default());
    let array = batch_vertices(&resolved).unwrap();
    assert_eq!(array.vertex_number(), 6);
    for (offset, triangle) in batch.into_iter().enumerate() {
        let start = (offset * 3 + 1) as i32;
        let normal = crate::render_normal::triangle_normal(triangle.positions).map(f64::from);
        for rank in start..start + 3 {
            assert_eq!(array.edge(rank).unwrap(), rank);
            assert_eq!(array.vertex_normal_xyz(rank).unwrap(), normal);
        }
    }
}
