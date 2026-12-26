// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for SubD control cages, OBJ I/O, Catmull-Clark subdivision, direct modeling ops,
//! and exact SubD-to-NURBS conversion (Milestone M49 P4, #4257).

use super::{
    SubdCage, SubdError, canonical_edge, catmull_clark_subdivide, subd_bridge_faces,
    subd_delete_face, subd_extrude_face, subd_set_edge_crease, subd_to_nurbs_patches,
};
use crate::surfacing::primary_surfaces::{vec_dist, vec_dot, vec_norm};

#[test]
fn primitives_validate_and_have_expected_topology() {
    let bx = SubdCage::box_cage(4.0, 6.0, 2.0).expect("box_cage");
    assert_eq!(bx.vertices.len(), 8);
    assert_eq!(bx.faces.len(), 6);
    assert!(bx.validate().is_ok());

    // Top (+Z) face normal should point along +Z, bottom along -Z.
    let n_bot = bx.face_normal(0).expect("bottom normal");
    let n_top = bx.face_normal(1).expect("top normal");
    assert!((n_bot[2] + 1.0).abs() < 1e-12);
    assert!((n_top[2] - 1.0).abs() < 1e-12);

    let grid = SubdCage::plane_grid(4, 3, 8.0, 6.0).expect("plane_grid");
    assert_eq!(grid.vertices.len(), 20);
    assert_eq!(grid.faces.len(), 12);
    for fi in 0..grid.faces.len() {
        let n = grid.face_normal(fi).expect("grid face normal");
        assert!((n[2] - 1.0).abs() < 1e-12);
    }

    let cyl = SubdCage::cylinder_cage(2.0, 6.0, 8, 3).expect("cylinder_cage");
    assert_eq!(cyl.vertices.len(), 32);
    assert_eq!(cyl.faces.len(), 24);
    assert!(cyl.validate().is_ok());
}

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
fn obj_roundtrip_preserves_geometry_and_creases() {
    let mut bx = SubdCage::box_cage(4.0, 4.0, 4.0).expect("box");
    bx = subd_set_edge_crease(&bx, 4, 5, 1.0).expect("crease 1");
    bx = subd_set_edge_crease(&bx, 5, 6, 0.5).expect("crease 2");
    bx.vertex_creases.insert(4, 0.75);

    let obj = bx.to_obj_str();
    assert!(obj.contains("# crease 4 5 1.000000"));
    assert!(obj.contains("# crease 5 6 0.500000"));
    assert!(obj.contains("# vcrease 4 0.750000"));

    let parsed = SubdCage::from_obj_str(&obj).expect("from_obj_str");
    assert_eq!(parsed.vertices.len(), bx.vertices.len());
    assert_eq!(parsed.faces, bx.faces);
    assert_eq!(parsed.edge_creases, bx.edge_creases);
    assert_eq!(parsed.vertex_creases, bx.vertex_creases);
    for (a, b) in parsed.vertices.iter().zip(&bx.vertices) {
        assert!(vec_dist(*a, *b) < 1e-6);
    }
}

#[test]
fn obj_parser_handles_slash_and_negative_indices_and_reports_errors() {
    let valid_obj = "\
# quad with slash and negative indices
v 0 0 0
v 2 0 0
v 2 2 0
v 0 2 0
vt 0 0
vn 0 0 1
f 1/1/1 2/1/1 -2//1 -1/1/1
";
    let cage = SubdCage::from_obj_str(valid_obj).expect("parse slash/negative");
    assert_eq!(cage.faces, vec![vec![0, 1, 2, 3]]);

    let malformed = "v 0 0\nf 1 2 3\n";
    let err = SubdCage::from_obj_str(malformed).expect_err("missing z");
    assert!(matches!(err, SubdError::InvalidObj { line: 1, .. }));

    let bad_crease = "v 0 0 0\nv 1 0 0\nv 1 1 0\nf 1 2 3\n# crease 0 1 2.5\n";
    let err2 = SubdCage::from_obj_str(bad_crease).expect_err("out-of-range crease");
    assert!(matches!(err2, SubdError::InvalidObj { line: 5, .. }));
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

    // Boundary rules on a flat plane grid: corners stay pinned and all vertices remain on z = 0.
    let grid = SubdCage::plane_grid(2, 2, 4.0, 4.0).expect("grid");
    let g1 = catmull_clark_subdivide(&grid, 1).expect("grid subdiv 1");
    assert_eq!(g1.faces.len(), 16);
    assert!(vec_dist(g1.vertices[0], [-2.0, -2.0, 0.0]) < 1e-12);
    assert!(g1.vertices.iter().all(|p| p[2].abs() < 1e-12));

    // Sharp edge crease on top loop of box keeps edge midpoint at z = +2.0 on level 1,
    // then decrements sharpness by 1.0 to 0.0 so level 2 smooths it inward.
    let mut creased = bx.clone();
    for (u, v) in [(4, 5), (5, 6), (6, 7), (7, 4)] {
        creased = subd_set_edge_crease(&creased, u, v, 1.0).expect("set crease");
    }
    let smooth_l1 = catmull_clark_subdivide(&bx, 1).expect("smooth l1");
    let sharp_l1 = catmull_clark_subdivide(&creased, 1).expect("sharp l1");
    assert!(
        sharp_l1.edge_creases.is_empty(),
        "sharpness 1.0 decrements by 1 to 0.0 after one level"
    );
    // Corner vertex 4 had 2 creased edges (4-5 and 7-4) with sharpness 1.0 -> stays on z = 2.0,
    // while in the smooth box it shrinks inward to z = 1.0.
    assert!((sharp_l1.vertices[4][2] - 2.0).abs() < 1e-12);
    assert!(
        sharp_l1.vertices[4][2] > smooth_l1.vertices[4][2] + 0.5,
        "creased corner z ({}) should stay significantly sharper than smooth ({})",
        sharp_l1.vertices[4][2],
        smooth_l1.vertices[4][2]
    );
    // On level 2 sharpness is now 0.0, so the formerly creased corner smooths inward.
    let sharp_l2 = catmull_clark_subdivide(&sharp_l1, 1).expect("sharp l2");
    assert!(
        sharp_l2.vertices[4][2] < 1.95,
        "after crease decays to 0.0, level 2 should smooth corner inward (got {})",
        sharp_l2.vertices[4][2]
    );
}

#[test]
fn direct_modeling_ops_extrude_crease_bridge_and_delete() {
    let bx = SubdCage::box_cage(4.0, 4.0, 4.0).expect("box");
    let ext = subd_extrude_face(&bx, 1, [0.0, 0.0, 3.0]).expect("extrude");
    assert_eq!(ext.vertices.len(), 12);
    assert_eq!(ext.faces.len(), 10);
    let top_z: f64 = ext.faces[1]
        .iter()
        .map(|&v| ext.vertices[v][2])
        .sum::<f64>()
        / 4.0;
    assert!((top_z - 5.0).abs() < 1e-12);

    let creased = subd_set_edge_crease(&ext, 4, 5, 0.8).expect("set crease");
    assert!((creased.edge_sharpness(5, 4) - 0.8).abs() < 1e-12);
    let uncreased = subd_set_edge_crease(&creased, 4, 5, 0.0).expect("clear crease");
    assert!(!uncreased.edge_creases.contains_key(&canonical_edge(4, 5)));

    let open = subd_delete_face(&bx, 1).expect("delete top face");
    assert_eq!(open.faces.len(), 5);
    assert_eq!(open.vertices.len(), 8);

    // Bridge two disjoint boxes along their facing Z faces.
    let mut two_boxes = SubdCage::box_cage(2.0, 2.0, 2.0).expect("box a");
    let box_b = SubdCage::box_cage(2.0, 2.0, 2.0).expect("box b");
    let offset_v = two_boxes.vertices.len();
    for p in &box_b.vertices {
        two_boxes.vertices.push([p[0], p[1], p[2] + 5.0]);
    }
    for face in &box_b.faces {
        two_boxes
            .faces
            .push(face.iter().map(|&v| v + offset_v).collect());
    }
    // Face 1 is +Z top of box A; face 6 (0 + 6) is -Z bottom of box B.
    let bridged = subd_bridge_faces(&two_boxes, 1, 6).expect("bridge");
    assert_eq!(bridged.faces.len(), 12 - 2 + 4);
    assert!(bridged.validate().is_ok());
}

#[test]
fn subd_to_nurbs_plane_grid_and_extruded_box_have_c2_adjacent_patches() {
    let mut grid = SubdCage::plane_grid(4, 4, 8.0, 8.0).expect("4x4 plane");
    for p in &mut grid.vertices {
        let r2 = p[0] * p[0] + p[1] * p[1];
        p[2] = 1.5 * (-r2 / 12.0).exp();
    }

    let conv0 = subd_to_nurbs_patches(&grid, 0).expect("level 0 patches");
    // The faces on the open border are regular too (#4395).
    assert_eq!(conv0.patches.len(), 16);
    assert_eq!(conv0.brep_body.faces.len(), 16);
    let first = conv0.patches[0].eval(0.0, 0.0);
    assert!(vec_dist(first, grid.vertices[grid.faces[0][0]]) < 1e-12);

    // Adjacent interior patches (0 and 1 share v=1 / v=0 boundary) match in position and tangent.
    let p0 = &conv0.patches[0];
    let p1 = &conv0.patches[1];
    for &u in &[0.0, 0.25, 0.5, 0.75, 1.0] {
        let pos_gap = vec_dist(p0.eval(u, 1.0), p1.eval(u, 0.0));
        assert!(pos_gap < 1e-12, "G0 gap {pos_gap} at u={u}");
        let n0 = p0.normal(u, 1.0).expect("n0");
        let n1 = p1.normal(u, 0.0).expect("n1");
        assert!(vec_dot(n0, n1) > 1.0 - 1e-12, "G1 normal mismatch at u={u}");
        let dv0 = p0.dv(u, 1.0);
        let dv1 = p1.dv(u, 0.0);
        assert!(
            vec_dist(dv0, dv1) < 1e-11,
            "C1 derivative mismatch at u={u}: {dv0:?} vs {dv1:?}"
        );
    }

    // Exact bicubic B-spline limit point at center (0.5, 0.5) of a flat 4x4 grid has z == 0.
    let flat = SubdCage::plane_grid(4, 4, 8.0, 8.0).expect("flat");
    let flat_conv = subd_to_nurbs_patches(&flat, 1).expect("flat level 1");
    assert_eq!(flat_conv.patches.len(), 64);
    for patch in &flat_conv.patches {
        let mid = patch.eval(0.5, 0.5);
        assert!(mid[2].abs() < 1e-12);
        assert!(vec_norm(patch.du(0.5, 0.5)) > 0.1);
    }

    // Extruded box cage with 2 levels of pre-subdivision yields regular bicubic patches.
    let bx = SubdCage::box_cage(4.0, 4.0, 4.0).expect("box");
    let ext = subd_extrude_face(&bx, 1, [0.0, 0.0, 3.0]).expect("extrude");
    let ext_conv = subd_to_nurbs_patches(&ext, 2).expect("extruded box to NURBS");
    let faces = catmull_clark_subdivide(&ext, 2).unwrap().faces.len();
    assert_eq!(ext_conv.patches.len(), faces, "no face goes away");
    assert_eq!(ext_conv.brep_body.faces.len(), faces);
}

/// A level of subdivision does not change the smooth surface, thus the faces on the border must
/// give the same points before and after it (#4395).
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
