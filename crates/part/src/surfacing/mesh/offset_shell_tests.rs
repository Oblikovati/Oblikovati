// SPDX-License-Identifier: GPL-2.0-only
//! The closed mesh of a sheet, of a closed mesh, and the refused inputs (#4405).
use super::*;

/// A flat sheet with a side of 3 cm.
fn sheet() -> TriangleMesh {
    let at = |x: usize, y: usize| 4 * y + x;
    let vertices = (0..16).map(|i| [(i % 4) as f64, (i / 4) as f64, 0.0]);
    let cells = (0..9).map(|i| (i % 3, i / 3));
    let triangles = cells.flat_map(|(x, y)| {
        let [a, b, c, d] = [at(x, y), at(x + 1, y), at(x + 1, y + 1), at(x, y + 1)];
        [[a, b, c], [a, c, d]]
    });
    TriangleMesh::new(vertices.collect(), triangles.collect()).unwrap()
}

fn octahedron() -> TriangleMesh {
    let vertices = vec![
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [-1.0, 0.0, 0.0],
        [0.0, -1.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, -1.0],
    ];
    let sides = (0..4).flat_map(|i| [[i, (i + 1) % 4, 4], [(i + 1) % 4, i, 5]]);
    TriangleMesh::new(vertices, sides.collect()).unwrap()
}

/// The volume is positive only when the normals of a closed mesh point out.
fn volume(mesh: &TriangleMesh) -> f64 {
    let corners = mesh.triangles.iter().map(|it| it.map(|i| mesh.vertices[i]));
    let parts = corners.map(|[a, b, c]| {
        let cross = [
            b[1] * c[2] - b[2] * c[1],
            b[2] * c[0] - b[0] * c[2],
            b[0] * c[1] - b[1] * c[0],
        ];
        vec_dot(a, cross) / 6.0
    });
    parts.sum()
}

#[test]
fn the_shell_of_a_sheet_is_closed_and_points_out() {
    for distance in [0.2, -0.2] {
        let shell = mesh_offset_shell(&sheet(), distance).unwrap();
        assert!(open_borders(&shell.triangles).unwrap().is_empty());
        assert!((volume(&shell) - 1.8).abs() < 1e-12, "{}", volume(&shell));
        assert_eq!(shell.triangles.len(), 2 * 18 + 2 * 12);
    }
}

#[test]
fn the_shell_of_a_closed_mesh_is_hollow() {
    let solid = octahedron();
    for distance in [0.1, -0.1] {
        let shell = mesh_offset_shell(&solid, distance).unwrap();
        assert_eq!(shell.triangles.len(), 16);
        let skin = volume(&mesh_offset(&solid, distance).unwrap());
        let expected = (skin - volume(&solid)).abs();
        assert!((volume(&shell) - expected).abs() < 1e-12);
    }
}

#[test]
fn a_shell_that_crosses_itself_and_a_bad_mesh_are_refused() {
    let zero = mesh_offset_shell(&sheet(), 0.0).unwrap_err();
    assert!(zero.to_string().contains("not zero"), "{zero}");
    let deep = mesh_offset_shell(&octahedron(), -3.0).unwrap_err();
    assert!(deep.to_string().contains("turn over"), "{deep}");
    let mut folded = sheet();
    folded.triangles.push(folded.triangles[0]);
    let folded = mesh_offset_shell(&folded, 0.2).unwrap_err();
    assert!(folded.to_string().contains("same orientation"), "{folded}");
}
