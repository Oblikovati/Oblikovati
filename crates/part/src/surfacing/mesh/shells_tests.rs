// SPDX-License-Identifier: GPL-2.0-only
use super::*;

/// Two tetrahedra with outward normals, 5 cm from each other.
pub(in crate::surfacing::mesh) fn two_shells() -> TriangleMesh {
    let corners = |x: f64| {
        [
            [x, 0.0, 0.0],
            [x + 1.0, 0.0, 0.0],
            [x, 1.0, 0.0],
            [x, 0.0, 1.0],
        ]
    };
    let faces = [[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]];
    let second = faces.map(|face| face.map(|at| at + 4));
    TriangleMesh {
        vertices: [corners(0.0), corners(5.0)].concat(),
        triangles: [faces, second].concat(),
    }
}

#[test]
fn a_reverse_turns_only_the_shell_at_the_click() {
    let mesh = two_shells();
    assert_eq!(shell_numbers(&mesh), [0, 0, 0, 0, 1, 1, 1, 1]);
    let clicked = nearest_shell(&mesh, [5.2, 0.2, 0.0]);
    assert_eq!(clicked, Some(1));
    let turned = reversed_shells(&mesh, clicked).unwrap();
    assert_eq!(turned.triangles[..4], mesh.triangles[..4]);
    assert_eq!(turned.triangles[4], [4, 5, 6]);
    assert_eq!(reversed_shells(&turned, clicked).unwrap(), mesh);
}

#[test]
fn a_reverse_without_a_shell_turns_all_and_an_unknown_shell_is_refused() {
    let mesh = two_shells();
    let turned = reversed_shells(&mesh, None).unwrap();
    assert!(
        turned
            .triangles
            .iter()
            .zip(&mesh.triangles)
            .all(|(a, b)| a != b)
    );
    let cause = reversed_shells(&mesh, Some(2)).unwrap_err().to_string();
    assert!(cause.contains("shell 2"), "{cause}");
    let empty = TriangleMesh::default();
    assert!(reversed_shells(&empty, None).is_err());
}
