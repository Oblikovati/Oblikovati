// SPDX-License-Identifier: GPL-2.0-only

use super::*;

/// A flat square of 4 x 4 cells of 1 cm, without the cells of `open`.
fn sheet(open: &[(usize, usize)]) -> TriangleMesh {
    let vertices = (0..25).map(|i| [(i / 5) as f64, (i % 5) as f64, 0.0]);
    let cells = (0..4).flat_map(|i| (0..4).map(move |j| (i, j)));
    let kept = cells.filter(|cell| !open.contains(cell));
    let triangles = kept.flat_map(|(i, j)| {
        let a = i * 5 + j;
        [[a, a + 5, a + 6], [a, a + 6, a + 1]]
    });
    TriangleMesh {
        vertices: vertices.collect(),
        triangles: triangles.collect(),
    }
}

fn fill(mesh: &TriangleMesh, max_edges: u32) -> Result<usize, String> {
    let filled = edited_mesh(SurfacingMeshKind::MeshHoleFill, mesh, max_edges, 0.0);
    let count = filled.map(|mesh| mesh.triangles.len());
    count.map_err(|cause| cause.to_string())
}

#[test]
fn a_hole_in_the_sheet_is_filled() {
    assert_eq!(fill(&sheet(&[(1, 1)]), 0), Ok(32));
}

#[test]
fn a_sheet_without_a_hole_gives_the_reason() {
    let cause = fill(&sheet(&[]), 0).expect_err("no hole");
    assert!(cause.contains("outer border"), "{cause}");
}

#[test]
fn a_file_of_an_older_version_keeps_a_fill_that_fills_nothing() {
    let old = edited_mesh_of_old_file(SurfacingMeshKind::MeshHoleFill, &sheet(&[]), 0, 0.0);
    assert_eq!(old.expect("the same mesh").triangles.len(), 32);
}

#[test]
fn a_hole_above_the_limit_gives_the_limit() {
    let cause = fill(&sheet(&[(1, 1)]), 3).expect_err("a hole with 4 edges");
    assert!(cause.contains("at most 3 edges"), "{cause}");
}
