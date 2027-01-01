// SPDX-License-Identifier: GPL-2.0-only
//! Strips and welds between two sides of a cage (#4405).
use super::{super::cage_checks_tests::*, *};

/// Two sheets of 2 x 2 faces with a side of 2 cm and a `gap` between them along X.
fn two_sheets(gap: f64) -> SubdCage {
    let sheet = SubdCage::plane_grid(2, 2, 2.0, 2.0).unwrap();
    let mut other = sheet.clone();
    other.vertices.iter_mut().for_each(|at| at[0] += 2.0 + gap);
    SubdCage::joined(&[sheet, other])
}

const LEFT: [Edge; 2] = [[6, 7], [7, 8]];
const RIGHT: [Edge; 2] = [[9, 10], [10, 11]];

#[test]
fn a_bridge_connects_two_sheets() {
    let made = two_sheets(1.0).bridged_borders([&LEFT, &RIGHT], 3).unwrap();
    assert_eq!(made.faces.len(), 8 + 6);
    assert_eq!(made.pieces().len(), 1);
    assert!(
        made.vertices
            .iter()
            .any(|at| (at[0] - 4.0 / 3.0).abs() < 1e-12)
    );
}

#[test]
fn a_bridge_between_two_closed_borders_makes_a_closed_body() {
    let open = |x: f64| {
        let mut solid = SubdCage::box_cage(1.0, 1.0, 1.0).unwrap();
        solid.vertices.iter_mut().for_each(|at| at[2] += x);
        solid
    };
    // The top of the lower box and the bottom of the upper box are open.
    let low = open(0.0).without_faces(&[1]).unwrap();
    let high = open(2.0).without_faces(&[0]).unwrap();
    let both = SubdCage::joined(&[low, high]);
    let (left, right): (Vec<Edge>, Vec<Edge>) =
        both.border().into_iter().partition(|[a, _]| *a < 8);
    let made = both.bridged_borders([&left, &right], 1).unwrap();
    assert_closed(&made);
    assert!((volume(&made) - 3.0).abs() < 1e-12);
}

#[test]
fn a_weld_goes_to_the_second_side_or_to_the_middle() {
    for (weld, x) in [(VertexWeld::ToLast, 1.5), (VertexWeld::ToMiddle, 1.25)] {
        let made = two_sheets(0.5)
            .welded_borders([&LEFT, &RIGHT], weld)
            .unwrap();
        assert_eq!((made.faces.len(), made.vertices.len()), (8, 15));
        assert_eq!(made.vertices.iter().filter(|at| at[0] == x).count(), 3);
    }
}

#[test]
fn only_near_borders_are_welded() {
    let sheets = two_sheets(0.01);
    assert_eq!(
        sheets
            .with_near_borders_welded(0.02)
            .unwrap()
            .pieces()
            .len(),
        1
    );
    assert!(sheets.with_near_borders_welded(0.001).is_err());
}

#[test]
fn sides_of_another_size_or_direction_are_refused() {
    let sheets = two_sheets(1.0);
    let reason = sheets.bridged_borders([&LEFT, &RIGHT[..1]], 1).unwrap_err();
    assert!(reason.to_string().contains("expected the same number"));
    let mut turned = sheets.clone();
    turned.faces[4..].iter_mut().for_each(|face| face.reverse());
    let reason = turned.bridged_borders([&LEFT, &RIGHT], 1).unwrap_err();
    assert!(
        reason.to_string().contains("opposite directions"),
        "{reason}"
    );
    assert!(sheets.bridged_borders([&LEFT, &RIGHT], 0).is_err());
}
