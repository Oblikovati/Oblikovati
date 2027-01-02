// SPDX-License-Identifier: GPL-2.0-only
//! The borders of cages and the cages that keep only some faces (#4405).
use super::*;
use crate::{
    surfacing::subd::{subd_to_nurbs_patches, subd_torus_cage},
    vec3,
};

#[test]
fn a_sheet_has_a_border_and_a_box_has_none() {
    let sheet = SubdCage::plane_grid(2, 2, 4.0, 4.0).unwrap();
    assert_eq!(border_edges(sheet.faces.iter()).len(), 8);
    let solid = SubdCage::box_cage(1.0, 1.0, 1.0).unwrap();
    assert!(border_edges(solid.faces.iter()).is_empty());
}

#[test]
fn unused_vertices_and_their_creases_go_away() {
    let mut sheet = SubdCage::plane_grid(1, 2, 1.0, 2.0).unwrap();
    sheet.edge_creases.insert((1, 2), 0.5);
    sheet.edge_creases.insert((0, 1), 0.7);
    sheet.vertex_creases.insert(5, 1.0);
    let faces = vec![sheet.faces[1].clone()];
    let last = sheet.with_faces(faces).unwrap();
    assert_eq!(last.vertices.len(), 4);
    assert_eq!(last.edge_creases, [((0, 1), 0.5)].into());
    assert_eq!(last.vertex_creases, [(3, 1.0)].into());
}

#[test]
fn two_faces_with_the_same_direction_are_refused() {
    let solid = SubdCage::box_cage(1.0, 1.0, 1.0).unwrap();
    let mut faces = solid.faces.clone();
    faces.push(faces[0].clone());
    assert!(solid.with_faces(faces).is_err());
}

#[test]
fn an_edge_has_the_number_of_its_first_use() {
    let solid = SubdCage::box_cage(2.0, 2.0, 2.0).unwrap();
    let edges = solid.edges_numbered(&[0, 3, 4, 11]).unwrap();
    // Faces 0 and 1 have four edges each, and the other four edges are between them.
    assert_eq!(edges[..3], [[0, 3], [1, 0], [4, 5]]);
    let ends = [edges[3][0].min(edges[3][1]), edges[3][0].max(edges[3][1])];
    assert_eq!(ends[1] - ends[0], 4);
    let reason = solid.edges_numbered(&[12]).unwrap_err().to_string();
    assert!(
        reason.contains("edge 12, expected less than 12"),
        "{reason}"
    );
}

/// The four parts of a patch have their middles at the quarters of the patch.
#[test]
fn a_division_of_a_cage_with_exact_patches_gives_the_same_surface() {
    let torus = subd_torus_cage(3.0, 1.0, 8, 4).unwrap();
    let mut sheet = SubdCage::plane_grid(3, 2, 4.0, 2.0).unwrap();
    sheet.vertices[5][2] = 0.7;
    for cage in [torus, sheet] {
        assert!(cage.has_exact_patches());
        let patches = |levels| subd_to_nurbs_patches(&cage, levels).unwrap().patches;
        let parts = patches(1);
        for (patch, parts) in patches(0).iter().zip(parts.chunks(4)) {
            let quarters = [[0.25, 0.25], [0.75, 0.25], [0.75, 0.75], [0.25, 0.75]];
            let places = quarters.map(|[u, v]| patch.eval(u, v));
            for part in parts {
                let middle = part.eval(0.5, 0.5);
                let gaps = places.map(|at| vec3::dist(at, middle));
                assert!(gaps.iter().any(|gap| *gap < 1e-12), "{gaps:?}");
            }
        }
    }
}

#[test]
fn a_corner_of_three_faces_and_a_sharp_edge_need_a_division() {
    let cube = SubdCage::box_cage(1.0, 1.0, 1.0).unwrap();
    assert!(!cube.has_exact_patches());
    let mut sheet = SubdCage::plane_grid(2, 2, 1.0, 1.0).unwrap();
    sheet.edge_creases.insert((0, 1), 1.0);
    assert!(!sheet.has_exact_patches());
}
