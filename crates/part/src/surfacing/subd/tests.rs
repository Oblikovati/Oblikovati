// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for SubD control cages, Catmull-Clark subdivision,
//! and exact SubD-to-NURBS conversion (Milestone M49 P4, #4257).

use super::{SubdCage, SubdError, canonical_edge, catmull_clark_subdivide, subd_to_nurbs_patches};
use crate::surfacing::primary_surfaces::{vec_dist, vec_dot, vec_norm};

#[test]
fn validation_rejects_bad_coords_indices_and_creases() {
    let mut bad = SubdCage::box_cage(2.0, 2.0, 2.0).expect("box");
    bad.vertices[0][0] = f64::NAN;
    assert!(matches!(bad.validate(), Err(SubdError::InvalidCage(_))));

    let mut bad_idx = SubdCage::box_cage(2.0, 2.0, 2.0).expect("box");
    bad_idx.faces[0][2] = 99;
    assert!(matches!(bad_idx.validate(), Err(SubdError::InvalidCage(_))));

    let mut bad_crease = SubdCage::box_cage(2.0, 2.0, 2.0).expect("box");
    bad_crease.edge_creases.insert((0, 1), 1.5);
    assert!(matches!(
        bad_crease.validate(),
        Err(SubdError::InvalidSharpness { .. })
    ));
}

#[test]
fn catmull_clark_subdivision_counts_boundary_and_crease_decay() {
    let bx = SubdCage::box_cage(4.0, 4.0, 4.0).expect("box");
    let l1 = catmull_clark_subdivide(&bx, 1).expect("subdiv 1");
    assert_eq!(l1.faces.len(), 24);
    assert_eq!(l1.vertices.len(), 26);

    let l2 = catmull_clark_subdivide(&bx, 2).expect("subdiv 2");
    assert_eq!(l2.faces.len(), 96);
    assert!(l2.faces.iter().all(|f| f.len() == 4));

    let grid = SubdCage::plane_grid(2, 2, 4.0, 4.0).expect("grid");
    let g1 = catmull_clark_subdivide(&grid, 1).expect("grid subdiv 1");
    assert_eq!(g1.faces.len(), 16);
    assert!(vec_dist(g1.vertices[0], [-2.0, -2.0, 0.0]) < 1e-12);
    assert!(g1.vertices.iter().all(|p| p[2].abs() < 1e-12));

    let mut creased = bx.clone();
    for (u, v) in [(4, 5), (5, 6), (6, 7), (7, 4)] {
        creased.edge_creases.insert(canonical_edge(u, v), 1.0);
    }
    let smooth_l1 = catmull_clark_subdivide(&bx, 1).expect("smooth l1");
    let sharp_l1 = catmull_clark_subdivide(&creased, 1).expect("sharp l1");
    assert_eq!(sharp_l1.edge_creases.len(), 8, "a full crease stays");
    assert!((sharp_l1.vertices[4][2] - 2.0).abs() < 1e-12);
    assert!(sharp_l1.vertices[4][2] > smooth_l1.vertices[4][2] + 0.5);
    let sharp_l2 = catmull_clark_subdivide(&sharp_l1, 1).expect("sharp l2");
    assert!((sharp_l2.vertices[4][2] - 2.0).abs() < 1e-12);
    creased.edge_creases.values_mut().for_each(|s| *s = 0.5);
    let soft = catmull_clark_subdivide(&creased, 1).expect("soft l1");
    assert!(soft.edge_creases.is_empty(), "a part of a crease ends");
}

#[test]
fn subd_to_nurbs_plane_grid_and_box_have_c2_adjacent_patches() {
    let mut grid = SubdCage::plane_grid(4, 4, 8.0, 8.0).expect("4x4 plane");
    for p in &mut grid.vertices {
        let r2 = p[0] * p[0] + p[1] * p[1];
        p[2] = 1.5 * (-r2 / 12.0).exp();
    }

    let conv0 = subd_to_nurbs_patches(&grid, 0).expect("level 0 patches");
    assert_eq!(conv0.patches.len(), 16);
    assert_eq!(conv0.brep_body.faces.len(), 16);
    let first = conv0.patches[0].eval(0.0, 0.0);
    assert!(vec_dist(first, grid.vertices[grid.faces[0][0]]) < 1e-12);

    let p0 = &conv0.patches[0];
    let p1 = &conv0.patches[1];
    for &u in &[0.0, 0.25, 0.5, 0.75, 1.0] {
        assert!(vec_dist(p0.eval(u, 1.0), p1.eval(u, 0.0)) < 1e-12);
        let n0 = p0.normal(u, 1.0).expect("n0");
        let n1 = p1.normal(u, 0.0).expect("n1");
        assert!(vec_dot(n0, n1) > 1.0 - 1e-12);
        assert!(vec_dist(p0.dv(u, 1.0), p1.dv(u, 0.0)) < 1e-11);
    }

    let flat = SubdCage::plane_grid(4, 4, 8.0, 8.0).expect("flat");
    let flat_conv = subd_to_nurbs_patches(&flat, 1).expect("flat level 1");
    assert_eq!(flat_conv.patches.len(), 64);
    for patch in &flat_conv.patches {
        let mid = patch.eval(0.5, 0.5);
        assert!(mid[2].abs() < 1e-12);
        assert!(vec_norm(patch.du(0.5, 0.5)) > 0.1);
    }

    let bx = SubdCage::box_cage(4.0, 4.0, 4.0).expect("box");
    let bx_conv = subd_to_nurbs_patches(&bx, 2).expect("box to NURBS");
    let faces = catmull_clark_subdivide(&bx, 2).unwrap().faces.len();
    assert_eq!(bx_conv.patches.len(), faces);
    assert_eq!(bx_conv.brep_body.faces.len(), faces);
}

#[test]
fn border_patches_are_the_same_surface_at_each_level() {
    let mut grid = SubdCage::plane_grid(3, 2, 6.0, 4.0).expect("3 x 2 grid");
    for p in &mut grid.vertices {
        p[2] = 0.3 * p[0] * p[0] - 0.2 * p[0] * p[1] * p[1];
    }
    let coarse = subd_to_nurbs_patches(&grid, 0).expect("level 0");
    let fine = subd_to_nurbs_patches(&grid, 1).expect("level 1");
    let ends = [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)];
    for patch in &coarse.patches {
        for (u, v) in [(0.5, 0.5), (0.0, 0.5), (0.5, 0.0), (1.0, 0.5), (0.5, 1.0)] {
            let point = patch.eval(u, v);
            let corners = fine
                .patches
                .iter()
                .flat_map(|p| ends.map(|(u, v)| p.eval(u, v)));
            let gap = corners.map(|c| vec_dist(c, point)).fold(f64::MAX, f64::min);
            assert!(gap < 1e-12, "{point:?} at ({u}, {v}): gap {gap}");
        }
    }
}
