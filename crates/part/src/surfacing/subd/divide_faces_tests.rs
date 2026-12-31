// SPDX-License-Identifier: GPL-2.0-only
//! Grids of new faces in the faces of a cage (#4405).
use super::{super::cage_checks_tests::*, *};
use crate::surfacing::subd::catmull_clark_subdivide;

fn division(parts: [usize; 2]) -> FaceDivision {
    FaceDivision {
        parts,
        keeps_surface: false,
    }
}

fn solid() -> SubdCage {
    SubdCage::box_cage(2.0, 2.0, 2.0).unwrap()
}

#[test]
fn a_face_becomes_a_grid_and_the_body_stays_closed() {
    let made = solid().with_divided_faces(&[1], division([3, 2])).unwrap();
    assert_closed(&made);
    assert_eq!(made.faces.len(), 5 + 6);
    // Two on each of the first sides, one on each of the others, and two inside.
    assert_eq!(made.vertices.len(), 8 + 4 + 2 + 2);
    assert!((volume(&made) - 8.0).abs() < 1e-12);
}

#[test]
fn faces_side_by_side_use_the_same_vertices() {
    let made = solid()
        .with_divided_faces(&[1, 2], division([2, 2]))
        .unwrap();
    assert_closed(&made);
    assert_eq!(made.faces.len(), 4 + 8);
    assert_eq!(made.vertices.len(), 8 + 7 + 2);
}

#[test]
fn a_face_beside_a_divided_face_divides_too() {
    let first = solid().with_divided_faces(&[1], division([2, 2])).unwrap();
    assert_eq!(first.faces[2].len(), 5);
    let made = first.with_divided_faces(&[2], division([3, 2])).unwrap();
    assert_closed(&made);
    assert_eq!(made.faces.len(), first.faces.len() + 5);
    assert!((volume(&made) - 8.0).abs() < 1e-12);
}

#[test]
fn the_surface_stays_in_exact_mode() {
    let source = solid();
    let volume_of = |cage: &SubdCage| volume(&catmull_clark_subdivide(cage, 4).unwrap());
    let exact = FaceDivision {
        keeps_surface: true,
        ..division([3, 2])
    };
    let exact = source.with_divided_faces(&[1], exact).unwrap();
    let simple = source.with_divided_faces(&[1], division([3, 2])).unwrap();
    let before = volume_of(&source);
    let [exact, simple] = [exact, simple].map(|cage| (volume_of(&cage) - before).abs());
    assert!(exact < 0.2 * simple, "{exact} {simple}");
}

#[test]
fn wrong_faces_and_counts_are_refused() {
    let refused = |faces: &[usize], parts: [usize; 2]| {
        solid()
            .with_divided_faces(faces, division(parts))
            .unwrap_err()
            .to_string()
    };
    for parts in [[1, 1], [0, 2], [2, 65]] {
        assert!(refused(&[1], parts).contains("faces, expected 2 or more"));
    }
    assert!(refused(&[], [2, 2]).contains("0 faces"));
    assert!(refused(&[1, 1], [2, 2]).contains("two times"));
    assert!(refused(&[9], [2, 2]).contains("face 9 has 0 corners"));
}
