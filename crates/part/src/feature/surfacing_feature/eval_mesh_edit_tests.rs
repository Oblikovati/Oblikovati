// SPDX-License-Identifier: GPL-2.0-only

use super::*;

const NONE: MeshToolInputs = MeshToolInputs {
    shell: None,
    tolerance: 0.0,
    only_check: false,
    unfolds: false,
    finds_crossings: false,
    curve: None,
    direction: None,
    piece: 0,
    region: None,
    borders: Vec::new(),
    percent: 0,
    bridge: None,
    position: None,
    smooth: SmoothLimits {
        frees_border: false,
        keeps_features: false,
        most_travel: None,
        region: None,
        feather: 0.0,
    },
};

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
    let filled = edited_mesh(
        SurfacingMeshKind::MeshHoleFill,
        mesh,
        (max_edges, 0.0),
        &NONE,
    );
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

/// Two halves with their own vertices in the line x = 2, 0.0005 cm apart.
fn cut_sheet() -> TriangleMesh {
    let mut right = sheet(&[]);
    right.vertices.iter_mut().for_each(|at| at[0] += 4.0005);
    crate::surfacing::mesh::joined_meshes(&[sheet(&[]), right])
}

#[test]
fn a_weld_closes_the_seam_and_one_that_changes_nothing_is_refused() {
    let weld = |tolerance| {
        edited_mesh(
            SurfacingMeshKind::MeshWeld,
            &cut_sheet(),
            (0, tolerance),
            &NONE,
        )
    };
    assert_eq!(weld(0.001).expect("a seam").vertices.len(), 45);
    let cause = weld(0.0001).expect_err("too far apart").to_string();
    assert!(cause.contains("no vertices"), "{cause}");
}

/// The dome has a height of 1 in its middle, where the hole is.
#[test]
fn a_flat_patch_adds_no_points_and_a_faired_patch_continues_the_dome() {
    let mut dome = sheet(&[(1, 1), (1, 2), (2, 1), (2, 2)]);
    for at in &mut dome.vertices {
        at[2] = 1.0 - 0.1 * ((at[0] - 2.0).powi(2) + (at[1] - 2.0).powi(2));
    }
    let count = |factor| {
        let filled = edited_mesh(SurfacingMeshKind::MeshHoleFill, &dome, (0, factor), &NONE);
        filled.expect("filled").vertices.len()
    };
    assert_eq!(count(FLAT_PATCH), dome.vertices.len());
    assert!(count(0.0) > dome.vertices.len());
}

#[test]
fn a_check_keeps_the_mesh_and_a_repair_changes_it() {
    let mut mesh = sheet(&[]);
    mesh.triangles.push([6, 11, 24]);
    let edit = |kind, factor, inputs: &MeshToolInputs| {
        edited_mesh(kind, &mesh, (0, factor), inputs)
            .unwrap()
            .triangles
            .len()
    };
    let check = MeshToolInputs {
        only_check: true,
        ..NONE
    };
    assert_eq!(edit(SurfacingMeshKind::MeshRepair, 0.0, &check), 33);
    assert_eq!(edit(SurfacingMeshKind::MeshRepair, 0.0, &NONE), 32);
}

#[test]
fn a_cut_has_two_pieces_and_needs_a_curve_of_degree_one() {
    let line = |degree: usize| {
        let places = [0.0, 1.0, 3.0, 4.0].map(|x| [x, 1.5, 0.0]);
        crate::surfacing::NurbsCurve3D::from_cvs(degree, places.to_vec(), None).ok()
    };
    let cut = |curve, piece| {
        let inputs = MeshToolInputs {
            curve,
            piece,
            ..NONE
        };
        let made = edited_mesh(SurfacingMeshKind::MeshCut, &sheet(&[]), (0, 0.0), &inputs);
        made.map(|mesh| mesh.surface_area())
            .map_err(|cause| cause.to_string())
    };
    assert!((cut(line(1), 0).unwrap() - 10.0).abs() < 1e-9);
    assert!((cut(line(1), 1).unwrap() - 6.0).abs() < 1e-9);
    assert!((cut(line(1), BOTH_PIECES).unwrap() - 16.0).abs() < 1e-9);
    for (curve, piece, expected) in [
        (line(1), 3, "piece 0 or 1"),
        (line(3), 0, "degree 1"),
        (None, 0, "a curve"),
    ] {
        let refusal = cut(curve, piece).unwrap_err();
        assert!(refusal.contains(expected), "{refusal}");
    }
}
