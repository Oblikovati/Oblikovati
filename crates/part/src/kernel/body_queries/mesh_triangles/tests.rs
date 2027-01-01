// SPDX-License-Identifier: GPL-2.0-only
use super::*;

/// A square of two triangles on the XY plane.
fn square() -> MeshTriangles {
    let corners = [[0.0; 3], [2.0, 0.0, 0.0], [2.0, 2.0, 0.0], [0.0, 2.0, 0.0]];
    MeshTriangles::of(&[[0, 1, 2], [0, 2, 3]].map(|it| it.map(|index: usize| corners[index])))
}

#[test]
fn the_nearest_place_is_inside_or_on_a_side() {
    let mesh = square();
    let found = mesh.nearest([1.5, 0.5, 3.0]).unwrap();
    assert_eq!((found.distance, found.at), (3.0, [1.5, 0.5, 0.0]));
    assert_eq!(found.normal, [0.0, 0.0, 1.0]);
    let found = mesh.nearest([5.0, 1.0, 4.0]).unwrap();
    assert_eq!((found.distance, found.at), (5.0, [2.0, 1.0, 0.0]));
}

#[test]
fn a_mesh_without_a_triangle_has_no_place() {
    assert_eq!(MeshTriangles::of(&[]).nearest([0.0; 3]), None);
}
