// SPDX-License-Identifier: GPL-2.0-only
//! Vertices of a cage that become one vertex (#4405).
use super::{super::cage_checks_tests::*, *};

fn solid() -> SubdCage {
    SubdCage::box_cage(2.0, 2.0, 2.0).unwrap()
}

#[test]
fn an_edge_becomes_the_point_in_its_middle() {
    let mut source = solid();
    source.edge_creases.insert((1, 2), 0.4);
    let made = source.welded_at(&[0, 1], VertexWeld::ToMiddle).unwrap();
    assert_closed(&made);
    assert_eq!((made.vertices.len(), made.faces.len()), (7, 6));
    assert_eq!(made.vertices[0], [0.0, -1.0, -1.0]);
    assert_eq!(made.faces.iter().filter(|face| face.len() == 3).count(), 2);
    assert_eq!(made.edge_creases.keys().next(), Some(&(0, 1)));
}

#[test]
fn the_vertices_go_to_the_last_one() {
    let made = solid().welded_at(&[0, 1], VertexWeld::ToLast).unwrap();
    assert_eq!(made.vertices[0], [1.0, -1.0, -1.0]);
}

#[test]
fn a_face_folds_along_its_diagonal() {
    let made = solid().welded_at(&[4, 6], VertexWeld::ToMiddle).unwrap();
    assert_closed(&made);
    // The top face is two folds without a corner, and they go away.
    assert_eq!((made.vertices.len(), made.faces.len()), (7, 5));
}

#[test]
fn only_near_vertices_weld_within_a_tolerance() {
    let sheets = SubdCage::new(
        vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
            [1.02, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [2.0, 1.0, 0.0],
            [1.02, 1.0, 0.0],
        ],
        vec![vec![0, 1, 2, 3], vec![4, 5, 6, 7]],
    );
    let sheets = sheets.unwrap();
    let within =
        |tolerance_cm| sheets.welded_at(&[0, 1, 2, 3, 4, 7], VertexWeld::Within { tolerance_cm });
    let made = within(0.03).unwrap();
    assert_eq!((made.vertices.len(), made.faces.len()), (6, 2));
    assert!((made.vertices[1][0] - 1.01).abs() < 1e-12);
    assert!(
        within(0.01)
            .unwrap_err()
            .to_string()
            .contains("tolerance 0.01")
    );
}

#[test]
fn a_weld_that_leaves_no_surface_at_a_point_is_refused() {
    // Opposite corners of the box: the parts of the body have only this point in common.
    let reason = solid()
        .welded_at(&[0, 6], VertexWeld::ToMiddle)
        .unwrap_err()
        .to_string();
    assert!(reason.contains("only vertex 0 in common"), "{reason}");
}

#[test]
fn wrong_vertices_are_refused() {
    let refused = |ids: &[usize]| {
        solid()
            .welded_at(ids, VertexWeld::ToLast)
            .unwrap_err()
            .to_string()
    };
    assert!(refused(&[1]).contains("two or more"));
    assert!(refused(&[1, 1]).contains("two or more"));
    assert!(refused(&[1, 8]).contains("vertex 8"));
}
