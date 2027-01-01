// SPDX-License-Identifier: GPL-2.0-only
//! Extruded faces of a cage (#4405).
use super::{super::cage_checks_tests::*, *};

#[test]
fn a_face_of_a_sheet_gets_four_sides() {
    let sheet = SubdCage::plane_grid(3, 3, 3.0, 3.0).unwrap();
    let made = sheet.extruded_faces(&[4], 1.0).unwrap();
    assert_eq!((made.faces.len(), made.vertices.len()), (13, 20));
    let high = made.vertices.iter().filter(|at| at[2] == 1.0);
    assert_eq!(high.count(), 4);
    assert_eq!(made.border().len(), 12);
}

#[test]
fn faces_with_a_common_edge_move_together() {
    let solid = SubdCage::box_cage(2.0, 2.0, 2.0).unwrap();
    let made = solid.extruded_faces(&[1], 1.0).unwrap();
    assert_closed(&made);
    assert!((volume(&made) - 12.0).abs() < 1e-12);
    let sheet = SubdCage::plane_grid(4, 1, 4.0, 1.0).unwrap();
    let made = sheet.extruded_faces(&[1, 2], 0.5).unwrap();
    assert_eq!(made.faces.len(), 4 + 6);
}

#[test]
fn a_crease_goes_to_the_moved_face_and_stays_at_the_base() {
    let mut solid = SubdCage::box_cage(2.0, 2.0, 2.0).unwrap();
    solid.edge_creases.insert((4, 5), 0.5);
    let made = solid.extruded_faces(&[1], 1.0).unwrap();
    assert_eq!(made.edge_creases.values().collect::<Vec<_>>(), [&0.5, &0.5]);
}

#[test]
fn no_distance_and_a_complete_body_are_refused() {
    let solid = SubdCage::box_cage(2.0, 2.0, 2.0).unwrap();
    assert!(solid.extruded_faces(&[1], 0.0).is_err());
    let all: Vec<usize> = (0..6).collect();
    let reason = solid.extruded_faces(&all, 1.0).unwrap_err().to_string();
    assert!(reason.contains("expected a part of the body"), "{reason}");
}
