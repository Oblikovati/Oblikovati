// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::vec3;

/// A flat ring: a square with a side of 9 cm, and a hole with a side of 3 cm.
fn ring() -> TriangleMesh {
    let vertices = (0..16).map(|at| [3.0 * f64::from(at / 4), 3.0 * f64::from(at % 4), 0.0]);
    let cells = (0..9_usize).filter(|cell| *cell != 4);
    let corners = cells.map(|cell| 4 * (cell / 3) + cell % 3);
    let triangles = corners.flat_map(|a| [[a, a + 4, a + 5], [a, a + 5, a + 1]]);
    TriangleMesh {
        vertices: vertices.collect(),
        triangles: triangles.collect(),
    }
}

fn longest_in_hole(mesh: &TriangleMesh) -> f64 {
    let new = &mesh.triangles[16..];
    let sides = new.iter().flat_map(|[a, b, c]| [[a, b], [b, c], [c, a]]);
    // The border of the hole keeps its long edges, thus the triangles beside it are long too.
    let inner = sides.filter(|side| side.iter().all(|at| **at >= 16));
    let length = |[a, b]: [&usize; 2]| vec3::dist(mesh.vertices[*a], mesh.vertices[*b]);
    inner.map(length).fold(0.0, f64::max)
}

#[test]
fn a_patch_has_no_edge_that_is_much_longer_than_the_limit() {
    let wide = patched_holes(&ring(), (10.0, 0.05), &[]).unwrap();
    assert_eq!(border_loops(&wide).unwrap().len(), 1);
    assert_eq!(
        wide.triangles.len(),
        18,
        "the edges at the hole are shorter"
    );
    let fine = patched_holes(&ring(), (0.5, 0.05), &[]).unwrap();
    assert!(longest_in_hole(&fine) < 1.0, "{}", longest_in_hole(&fine));
    assert!(fine.triangles.len() > 40, "{}", fine.triangles.len());
}

#[test]
fn a_mesh_without_a_hole_and_a_size_of_zero_are_refused() {
    let cause = |mesh: &TriangleMesh, longest| {
        patched_holes(mesh, (longest, 0.05), &[])
            .unwrap_err()
            .to_string()
    };
    let closed = patched_holes(&ring(), (10.0, 0.05), &[]).unwrap();
    assert!(cause(&closed, 10.0).contains("no holes"));
    assert!(cause(&ring(), 0.0).contains("max edge length 0"));
}

/// Two rings beside each other, thus two holes and two outer borders.
#[test]
fn only_the_selected_hole_closes() {
    let mut second = ring();
    second.vertices.iter_mut().for_each(|at| at[0] += 20.0);
    let both = crate::surfacing::mesh::joined_meshes(&[ring(), second]);
    let loops = border_loops(&both).unwrap();
    let holes: Vec<usize> = (0..4).filter(|at| loops[*at].len() == 4).collect();
    let closed = patched_holes(&both, (10.0, 0.05), &holes[1..]).unwrap();
    assert_eq!(closed.triangles.len(), 34);
    let middle = |x: f64| {
        closed.triangles[32..]
            .iter()
            .flatten()
            .all(|at| closed.vertices[*at][0] > x)
    };
    assert!(middle(20.0), "the hole of the second ring");
    let cause = |at: usize| {
        patched_holes(&both, (10.0, 0.05), &[at])
            .unwrap_err()
            .to_string()
    };
    assert!(
        cause(4).contains("borders 4, expected a number less than 4"),
        "{}",
        cause(4)
    );
    let outer = (0..4).find(|at| loops[*at].len() == 12).unwrap();
    assert!(cause(outer).contains("outer border"), "{}", cause(outer));
}
