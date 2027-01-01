// SPDX-License-Identifier: GPL-2.0-only

use super::*;

/// A flat square of 4 x 4 cells of 1 cm that starts at `x`.
fn sheet(x: f64) -> TriangleMesh {
    let vertices = (0..25).map(|i| [x + (i / 5) as f64, (i % 5) as f64, 0.0]);
    let triangles = (0..16).flat_map(|cell| {
        let a = cell / 4 * 5 + cell % 4;
        [[a, a + 5, a + 6], [a, a + 6, a + 1]]
    });
    TriangleMesh {
        vertices: vertices.collect(),
        triangles: triangles.collect(),
    }
}

fn pair(gap: f64) -> TriangleMesh {
    joined_meshes(&[sheet(0.0), sheet(4.0 + gap)])
}

#[test]
fn joined_meshes_keep_their_triangles_and_borders() {
    let joined = joined_meshes(&[sheet(0.0), sheet(5.0), sheet(10.0)]);
    assert_eq!(joined.triangles.len(), 3 * 32);
    let edges = border_loops(&joined).unwrap();
    assert_eq!(edges.iter().map(Vec::len).collect::<Vec<_>>(), [16; 3]);
}

#[test]
fn a_hole_has_its_own_border() {
    let mut mesh = sheet(0.0);
    mesh.triangles.drain(10..12);
    let mut edges: Vec<usize> = border_loops(&mesh).unwrap().iter().map(Vec::len).collect();
    edges.sort_unstable();
    assert_eq!(edges, [4, 16]);
}

#[test]
fn borders_that_touch_are_refused() {
    let mut mesh = sheet(0.0);
    // Two triangles with one common vertex.
    mesh.triangles = vec![[2, 8, 9], [0, 5, 2]];
    let cause = border_loops(&mesh).map(|_| ()).unwrap_err().to_string();
    assert!(cause.contains("do not touch"), "{cause}");
}

#[test]
fn a_gap_in_the_tolerance_closes_in_its_middle() {
    let closed = stitch_borders(&pair(0.02), 0.05).unwrap();
    assert_eq!(closed.triangles.len(), 64);
    let borders = border_loops(&closed).unwrap();
    assert_eq!(borders.iter().map(Vec::len).collect::<Vec<_>>(), [24]);
    let used: BTreeSet<usize> = closed.triangles.iter().flatten().copied().collect();
    let in_gap = used.iter().map(|at| closed.vertices[*at][0]);
    let in_gap = in_gap.filter(|x| (3.9..4.1).contains(x));
    assert!(in_gap.clone().count() == 5 && in_gap.into_iter().all(|x| (x - 4.01).abs() < 1e-12));
}

#[test]
fn a_wide_gap_stays_open_with_the_reason() {
    let cause = stitch_borders(&pair(0.1), 0.05).unwrap_err().to_string();
    assert!(cause.contains("open") && cause.contains("0.05"), "{cause}");
}

/// A tolerance of more than one cell must not pull the vertices of one side together.
#[test]
fn a_large_tolerance_does_not_collapse_a_border() {
    let cause = stitch_borders(&sheet(0.0), 1.2).unwrap_err().to_string();
    assert!(cause.contains("open"), "{cause}");
}
