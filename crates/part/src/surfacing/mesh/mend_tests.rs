// SPDX-License-Identifier: GPL-2.0-only
use super::{super::border_loops, *};

/// A flat sheet of 4 x 4 cells of 1 cm.
fn sheet() -> TriangleMesh {
    let vertices = (0..25).map(|at| [f64::from(at / 5), f64::from(at % 5), 0.0]);
    let cells = (0..4_usize).flat_map(|i| (0..4_usize).map(move |j| 5 * i + j));
    let triangles = cells.flat_map(|a| [[a, a + 5, a + 6], [a, a + 6, a + 1]]);
    TriangleMesh {
        vertices: vertices.collect(),
        triangles: triangles.collect(),
    }
}

fn add_triangle(mesh: &mut TriangleMesh, corners: [usize; 2], apex: [f64; 3]) {
    mesh.triangles
        .push([corners[0], corners[1], mesh.vertices.len()]);
    mesh.vertices.push(apex);
}

#[test]
fn a_repair_removes_the_triangles_that_hang_at_an_inner_side() {
    let mut mesh = sheet();
    add_triangle(&mut mesh, [6, 11], [1.2, 1.1, 0.01]);
    add_triangle(&mut mesh, [12, 13], [2.0, 2.4, 3.0]);
    assert_eq!(MeshDefects::of(&mesh, false).non_manifold_edges, 2);
    let mended = mended_mesh(&mesh, false);
    assert_eq!(MeshDefects::of(&mended, true).non_manifold_edges, 0);
    assert_eq!(mended.triangles.len(), 32);
    assert_eq!(border_loops(&mended).unwrap().len(), 1);
}

#[test]
fn a_vertex_of_three_single_triangles_stays_and_one_of_two_sheets_divides() {
    let corner = [5.0, 5.0, 0.0];
    let mut mesh = TriangleMesh {
        vertices: vec![corner],
        triangles: Vec::new(),
    };
    for [a, b] in [
        [[0.0, 0.0, 0.0], [4.0, 0.0, 0.0]],
        [[10.0, 4.0, 0.0], [10.0, 8.0, 0.0]],
    ] {
        let next = mesh.vertices.len();
        mesh.vertices.extend([a, b]);
        mesh.triangles.push([0, next, next + 1]);
    }
    assert_eq!(
        MeshDefects::of(&mended_mesh(&mesh, false), false).non_manifold_vertices,
        1
    );

    let (one, mut other) = (sheet(), sheet());
    other
        .vertices
        .iter_mut()
        .for_each(|at| at[2] = at[0] + at[1] - 4.0);
    let middle = other
        .vertices
        .iter()
        .position(|at| *at == [2.0, 2.0, 0.0])
        .unwrap();
    let count = one.vertices.len();
    let moved = |at: usize| if at == middle { middle } else { at + count };
    let second = other.triangles.iter().map(|it| it.map(moved));
    let both = TriangleMesh {
        vertices: [one.vertices.clone(), other.vertices.clone()].concat(),
        triangles: one.triangles.iter().copied().chain(second).collect(),
    };
    assert_eq!(MeshDefects::of(&both, false).non_manifold_vertices, 1);
    let mended = mended_mesh(&both, false);
    assert_eq!(MeshDefects::of(&mended, false).non_manifold_vertices, 0);
    assert_eq!(mended.triangles.len(), 64);
}

#[test]
fn a_repair_gives_one_orientation_and_a_closed_shell_points_out() {
    let mut open = sheet();
    open.triangles[3].swap(1, 2);
    assert!(MeshDefects::of(&open, false).turned_edges > 0);
    // The repair can give the vertices other numbers.
    let places = |mesh: &TriangleMesh| -> Vec<[[f64; 3]; 3]> {
        let triangles = mesh.triangles.iter();
        triangles.map(|it| it.map(|at| mesh.vertices[at])).collect()
    };
    assert_eq!(places(&mended_mesh(&open, false)), places(&sheet()));

    let out = vec![[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]];
    let vertices = vec![[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let mut closed = TriangleMesh {
        vertices,
        triangles: out,
    };
    let expected = volume(&closed, &[0, 1, 2, 3]);
    closed.triangles.iter_mut().for_each(|it| it.swap(1, 2));
    closed.triangles[2].swap(1, 2);
    let mended = mended_mesh(&closed, false);
    assert_eq!(volume(&mended, &[0, 1, 2, 3]), expected);
}

#[test]
fn a_thin_triangle_goes_into_its_neighbour() {
    let mesh = TriangleMesh {
        vertices: vec![
            [0.0; 3],
            [2.0, 0.0, 0.0],
            [1.0, 1.0e-11, 0.0],
            [1.0, -1.0, 0.0],
        ],
        triangles: vec![[0, 1, 2], [1, 0, 3]],
    };
    assert_eq!(MeshDefects::of(&mesh, false).degenerate_triangles, 1);
    let mended = mended_mesh(&mesh, false);
    assert_eq!(MeshDefects::of(&mended, false), MeshDefects::default());
    assert_eq!(mended.triangles.len(), 2);
}

#[test]
fn a_fold_changes_only_when_the_user_asks() {
    let mesh = TriangleMesh {
        vertices: vec![[0.0; 3], [4.0, 0.0, 0.0], [1.0, 2.0, 0.0], [3.0, 2.0, 0.05]],
        triangles: vec![[0, 1, 2], [1, 0, 3]],
    };
    assert_eq!(MeshDefects::of(&mesh, false).folded_edges, 1);
    assert_eq!(mended_mesh(&mesh, false).triangles, mesh.triangles);
    let unfolded = mended_mesh(&mesh, true);
    assert_ne!(unfolded.triangles, mesh.triangles);
}
