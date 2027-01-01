// SPDX-License-Identifier: GPL-2.0-only
//! Chains of edges and groups of faces (#4405).
use super::*;

#[test]
fn edges_become_open_and_closed_chains() {
    let chains = chains_of(&[[2, 1], [0, 1], [5, 6], [6, 7], [7, 5]]).unwrap();
    assert_eq!(chains[0].vertices, [0, 1, 2]);
    assert!(!chains[0].is_closed);
    assert_eq!(chains[1].vertices, [5, 6, 7]);
    assert!(chains[1].is_closed);
}

#[test]
fn a_branch_is_refused() {
    let reason = chains_of(&[[0, 1], [0, 2], [0, 3]])
        .unwrap_err()
        .to_string();
    assert!(reason.contains("vertex 0, expected at most 2"), "{reason}");
}

#[test]
fn a_border_chain_goes_in_the_direction_of_its_faces() {
    let sheet = SubdCage::plane_grid(2, 1, 2.0, 1.0).unwrap();
    // The face 0 goes from vertex 0 to vertex 2, and the face 1 from there to vertex 4.
    let chain = sheet.border_chain(&[[4, 2], [2, 0]]).unwrap();
    assert_eq!(chain.vertices, [0, 2, 4]);
    let inside = sheet.border_chain(&[[2, 3]]).unwrap_err().to_string();
    assert!(
        inside.contains("expected an edge of the border"),
        "{inside}"
    );
}

#[test]
fn faces_with_a_common_edge_are_one_group() {
    let sheet = SubdCage::plane_grid(2, 2, 2.0, 2.0).unwrap();
    let groups = |faces: &[usize]| sheet.face_groups(&sheet.checked_faces(faces).unwrap());
    assert_eq!(groups(&[0, 1, 3]), [vec![0, 1, 3]]);
    assert_eq!(groups(&[0, 3]), [vec![0], vec![3]]);
    assert!(sheet.checked_faces(&[4]).is_err());
    assert!(sheet.checked_faces(&[]).is_err());
}

#[test]
fn a_loop_goes_on_to_the_border_or_to_its_start() {
    let sheet = SubdCage::plane_grid(4, 4, 4.0, 4.0).unwrap();
    assert_eq!(
        sheet.with_edge_loops(&[[11, 12]]),
        [[10, 11], [11, 12], [12, 13], [13, 14]]
    );
    assert_eq!(sheet.with_edge_loops(&[[0, 1]]).len(), 16);
    // Each vertex of a box is irregular.
    let solid = SubdCage::box_cage(1.0, 1.0, 1.0).unwrap();
    assert_eq!(solid.with_edge_loops(&[[0, 1]]), [[0, 1]]);
}
