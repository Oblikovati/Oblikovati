// SPDX-License-Identifier: GPL-2.0-only
//! Holes of a cage that new faces close (#4405).
use super::{super::cage_checks_tests::*, *};

fn open_box() -> SubdCage {
    let solid = SubdCage::box_cage(2.0, 2.0, 2.0).unwrap();
    let faces = solid.faces[..5].to_vec();
    solid.with_faces(faces).unwrap()
}

/// A sheet of 4 x 3 faces. Two faces in its middle, which have a common edge, are not there.
fn sheet_with_six_sides() -> SubdCage {
    let sheet = SubdCage::plane_grid(4, 3, 4.0, 3.0).unwrap();
    sheet.without_faces(&[4, 7]).unwrap()
}

#[test]
fn a_hole_with_four_sides_gets_one_face() {
    for fill in [HoleFill::Several, HoleFill::Single] {
        let open = open_box();
        let edge = *open.border().first().unwrap();
        let made = open.with_filled_holes(&[edge], fill).unwrap();
        assert_closed(&made);
        assert!((volume(&made) - 8.0).abs() < 1e-12);
    }
}

#[test]
fn a_hole_with_six_sides_gets_three_faces_or_one() {
    let open = sheet_with_six_sides();
    let hole = open.border().into_iter().find(|[a, _]| *a == 5).unwrap();
    let sizes = |fill| {
        let made = open.with_filled_holes(&[hole], fill).unwrap();
        made.faces[10..].iter().map(Vec::len).collect::<Vec<_>>()
    };
    assert_eq!(sizes(HoleFill::Single), [6]);
    assert_eq!(sizes(HoleFill::Several), [4, 4, 4]);
}

#[test]
fn an_edge_between_faces_has_no_hole() {
    let solid = SubdCage::box_cage(1.0, 1.0, 1.0).unwrap();
    let reason = solid.with_filled_holes(&[[0, 1]], HoleFill::Single);
    let reason = reason.unwrap_err().to_string();
    assert!(
        reason.contains("expected an edge of the border"),
        "{reason}"
    );
}
