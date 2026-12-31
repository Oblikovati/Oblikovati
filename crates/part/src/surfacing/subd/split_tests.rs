// SPDX-License-Identifier: GPL-2.0-only
//! New vertices and edges in the faces of a cage (#4405).
use super::{super::cage_checks_tests::*, *};

#[test]
fn a_new_vertex_is_in_both_faces_and_keeps_the_crease() {
    let mut cage = SubdCage::box_cage(2.0, 2.0, 2.0).unwrap();
    cage.edge_creases.insert((0, 1), 0.5);
    let made = cage.split_edge([1, 0], 0.25);
    assert_eq!(cage.vertices[made], [0.5, -1.0, -1.0]);
    assert_eq!(
        cage.faces
            .iter()
            .filter(|face| face.contains(&made))
            .count(),
        2
    );
    assert_closed(&cage);
    let creases: Vec<_> = cage.edge_creases.keys().copied().collect();
    assert_eq!(creases, [(0, made), (1, made)]);
}

#[test]
fn a_face_divides_between_two_of_its_vertices() {
    let mut cage = SubdCage::box_cage(2.0, 2.0, 2.0).unwrap();
    cage.divide_face(0, [0, 2]).unwrap();
    assert_closed(&cage);
    assert_eq!((cage.faces[0].len(), cage.faces[6].len()), (3, 3));
    assert!((volume(&cage) - 8.0).abs() < 1e-12);
    let reason = cage.divide_face(1, [4, 0]).unwrap_err().to_string();
    assert!(reason.contains("face 1"), "{reason}");
}
