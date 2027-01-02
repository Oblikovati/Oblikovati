// SPDX-License-Identifier: GPL-2.0-only
use super::{
    super::{MeshDefects, decimate_large::decimate_mesh_spatial_clustering, test_sheets::sheet},
    *,
};

fn flat_count(mesh: &TriangleMesh) -> usize {
    let all = 0..mesh.triangles.len();
    all.filter(|at| flat_corners(mesh, *at).is_some()).count()
}

/// The corner (1, 0, 0) is on the side of the upper triangle.
#[test]
fn a_flat_triangle_gives_its_corner_to_its_neighbour() {
    let mut mesh = TriangleMesh {
        vertices: vec![[0.0; 3], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0], [1.0, 1.0, 0.0]],
        triangles: vec![[0, 1, 2], [0, 2, 3]],
    };
    without_flat_triangles(&mut mesh);
    assert_eq!(mesh.triangles, [[0, 1, 3], [1, 2, 3]]);
}

#[test]
fn a_flat_triangle_at_the_border_goes_away() {
    let mut mesh = TriangleMesh {
        vertices: vec![[0.0; 3], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.5, 1.0, 0.0]],
        triangles: vec![[0, 2, 1], [0, 1, 3]],
    };
    without_flat_triangles(&mut mesh);
    assert_eq!(mesh.triangles, [[0, 1, 3]]);
}

/// The kernel builds such a mesh without the slow sewing.
#[test]
fn a_coarse_mesh_has_only_triangles_with_a_plane() {
    let waves = sheet(120, |x, y| 0.3 * (x * 0.6).sin() * (y * 0.6).cos());
    let coarse = decimate_mesh_spatial_clustering(&waves, 2_880);
    assert_eq!(flat_count(&coarse), 0);
    assert_eq!(MeshDefects::of(&coarse, false), MeshDefects::default());
}
