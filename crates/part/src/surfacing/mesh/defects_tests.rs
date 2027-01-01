// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn a_clean_pair_of_triangles_has_no_problem_and_a_turned_one_has() {
    let mut mesh = TriangleMesh {
        vertices: vec![[0.0; 3], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
        triangles: vec![[0, 1, 2], [0, 2, 3]],
    };
    assert_eq!(MeshDefects::of(&mesh, false), MeshDefects::default());
    assert_eq!(MeshDefects::of(&mesh, true).crossing_triangles, Some(0));
    mesh.triangles[1].swap(1, 2);
    assert_eq!(MeshDefects::of(&mesh, false).turned_edges, 1);
}

#[test]
fn a_vertex_with_two_fans_is_one_problem() {
    let mesh = TriangleMesh {
        vertices: vec![
            [0.0; 3],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [-1.0, 0.0, 0.0],
            [-1.0, -1.0, 0.0],
        ],
        triangles: vec![[0, 1, 2], [0, 3, 4]],
    };
    let found = MeshDefects::of(&mesh, false);
    assert_eq!(
        (found.non_manifold_vertices, found.non_manifold_edges),
        (1, 0)
    );
}

/// The third triangle lies over the first one, and the common side has three triangles (#4405).
#[test]
fn a_fold_at_a_side_with_three_triangles_is_a_fold() {
    let mesh = TriangleMesh {
        vertices: vec![
            [0.0; 3],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.8, 0.4, 0.001],
        ],
        triangles: vec![[0, 1, 2], [0, 2, 3], [0, 2, 4]],
    };
    let found = MeshDefects::of(&mesh, false);
    assert_eq!((found.folded_edges, found.non_manifold_edges), (1, 1));
}

#[test]
fn each_problem_has_its_place() {
    let fin = TriangleMesh {
        vertices: vec![
            [0.0; 3],
            [1.0, 0.0, 0.0],
            [2.0, 2.0, 0.0],
            [0.0, 1.0, 0.0],
            [1.0, 1.0, 1.0],
        ],
        triangles: vec![[0, 1, 2], [0, 2, 3], [0, 2, 4]],
    };
    let found = defect_places(&fin, false);
    assert_eq!(found, [(MeshDefect::NonManifoldEdge, [1.0, 1.0, 0.0])]);
}
