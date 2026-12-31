// SPDX-License-Identifier: GPL-2.0-only
//! The edges of faces with one triangle and with more triangles.
use super::*;

const SQUARE: [[f32; 3]; 4] = [[0., 0., 0.], [1., 0., 0.], [1., 1., 0.], [0., 1., 0.]];

fn triangle(face: usize, corners: [usize; 3]) -> ViewportTriangle {
    ViewportTriangle {
        positions: corners.map(|at| SQUARE[at]),
        normals: None,
        color: [1.; 4],
        face_index: Some(face),
    }
}

#[test]
fn the_diagonal_inside_a_face_is_not_an_edge() {
    let square = [triangle(0, [0, 1, 2]), triangle(0, [0, 2, 3])];
    let edges = face_edges(&square);
    assert_eq!(edges.len(), 4);
    let is_diagonal = |edge: &[[f32; 3]; 2]| edge.contains(&SQUARE[0]) && edge.contains(&SQUARE[2]);
    assert!(!edges.iter().any(is_diagonal), "{edges:?}");
}

/// A mesh feature has one face for each triangle.
#[test]
fn faces_with_one_triangle_give_a_common_edge_one_time() {
    let mesh = [triangle(0, [0, 1, 2]), triangle(1, [0, 2, 3])];
    let edges = face_edges(&mesh);
    assert_eq!(edges.len(), 5);
    assert_eq!(edges, face_edges(&mesh), "the order is always the same");
}

/// Two equal sides are inside the face, and the side without a length stays.
#[test]
fn a_triangle_without_an_area_has_no_double_edge() {
    let edges = face_edges(&[triangle(0, [0, 1, 1])]);
    assert_eq!(edges, [[SQUARE[1]; 2]]);
}
