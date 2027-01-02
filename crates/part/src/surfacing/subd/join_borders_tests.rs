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

const fn plain(rows: usize) -> BorderStrip<'static> {
    BorderStrip {
        rows,
        rotation_deg: 0.0,
        flips: [false; 2],
        shape: BridgeShape::Straight,
    }
}

/// Two boxes of 1 cm, one 2 cm above the other, without the faces between them.
fn open_boxes() -> (SubdCage, Vec<Edge>, Vec<Edge>) {
    let open = |up: f64, face: usize| {
        let mut solid = SubdCage::box_cage(1.0, 1.0, 1.0).unwrap();
        solid.vertices.iter_mut().for_each(|at| at[2] += up);
        solid.without_faces(&[face]).unwrap()
    };
    let both = SubdCage::joined(&[open(0.0, 1), open(2.0, 0)]);
    let (left, right) = both.border().into_iter().partition(|[a, _]| *a < 8);
    (both, left, right)
}

#[test]
fn a_bridge_connects_two_sheets() {
    let made = two_sheets(1.0)
        .bridged_borders([&LEFT, &RIGHT], plain(3))
        .unwrap();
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
    let (both, left, right) = open_boxes();
    let made = both.bridged_borders([&left, &right], plain(1)).unwrap();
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
    let reason = sheets
        .bridged_borders([&LEFT, &RIGHT[..1]], plain(1))
        .unwrap_err();
    assert!(reason.to_string().contains("expected the same number"));
    let mut turned = sheets.clone();
    turned.faces[4..].iter_mut().for_each(|face| face.reverse());
    let reason = turned.welded_borders([&LEFT, &RIGHT], VertexWeld::ToLast);
    let reason = reason.unwrap_err().to_string();
    assert!(reason.contains("opposite directions"), "{reason}");
    assert!(sheets.bridged_borders([&LEFT, &RIGHT], plain(0)).is_err());
}

/// The part of the second body turns over, thus the strip has the same place.
#[test]
fn a_bridge_turns_a_body_that_looks_in_the_other_direction() {
    let sheets = two_sheets(1.0);
    let mut turned = sheets.clone();
    turned.faces[4..].iter_mut().for_each(|face| face.reverse());
    let made = turned.bridged_borders([&LEFT, &RIGHT], plain(2)).unwrap();
    let expected = sheets.bridged_borders([&LEFT, &RIGHT], plain(2)).unwrap();
    assert_eq!(made.vertices, expected.vertices);
    assert_eq!(made.border().len(), expected.border().len());
}

/// The rails of a flipped bridge cross each other: their middles are on one line.
#[test]
fn a_flip_connects_the_opposite_ends_and_two_flips_cancel() {
    let bridge = |flips| {
        let strip = BorderStrip { flips, ..plain(2) };
        two_sheets(1.0)
            .bridged_borders([&LEFT, &RIGHT], strip)
            .unwrap()
    };
    for flips in [[true, false], [false, true]] {
        let made = bridge(flips);
        let middles = made.vertices.iter().filter(|at| (at[0] - 1.5).abs() < 1e-9);
        assert!(middles.clone().count() == 3 && middles.clone().all(|at| at[1] == 0.0));
    }
    assert_eq!(bridge([true; 2]), bridge([false; 2]));
}

#[test]
fn a_flip_between_two_sides_of_one_body_is_refused() {
    let sheet = SubdCage::plane_grid(4, 1, 4.0, 1.0).unwrap();
    let strip = BorderStrip {
        flips: [true, false],
        ..plain(1)
    };
    let border: Vec<Edge> = sheet.border().into_iter().collect();
    let sides = [&border[..1], &border[border.len() - 1..]];
    let reason = sheet.bridged_borders(sides, strip).unwrap_err().to_string();
    assert!(reason.contains("two separate bodies"), "{reason}");
}

#[test]
fn a_rotation_goes_on_by_complete_edges() {
    let (both, left, right) = open_boxes();
    let bridge = |rotation_deg| {
        let strip = BorderStrip {
            rotation_deg,
            ..plain(2)
        };
        both.bridged_borders([&left, &right], strip)
    };
    let straight = bridge(0.0).unwrap();
    assert_eq!(
        bridge(40.0).unwrap(),
        straight,
        "nearer to 0 than to 90 deg"
    );
    let quarter = bridge(90.0).unwrap();
    assert_closed(&quarter);
    assert!(volume(&quarter) < volume(&straight) - 0.1);
    assert!(volume(&bridge(180.0).unwrap()) < volume(&quarter));
    assert!(bridge(181.0).is_err());
    let open = BorderStrip {
        rotation_deg: 90.0,
        ..plain(1)
    };
    let reason = two_sheets(1.0).bridged_borders([&LEFT, &RIGHT], open);
    assert!(reason.unwrap_err().to_string().contains("rotation 90 deg"));
}

/// The sheets are level, thus a blend stays level. A raised second sheet gives an S.
#[test]
fn a_blend_goes_on_in_the_direction_of_the_faces() {
    let strip = BorderStrip {
        shape: BridgeShape::Blend,
        ..plain(4)
    };
    let mut sheets = two_sheets(2.0);
    sheets.vertices[9..].iter_mut().for_each(|at| at[2] += 1.0);
    let height = |shape| {
        let made = sheets.bridged_borders([&LEFT, &RIGHT], BorderStrip { shape, ..strip });
        let made = made.unwrap();
        // The first new vertex is a quarter of the way after the first side.
        made.vertices[18][2]
    };
    assert!((height(BridgeShape::Straight) - 0.25).abs() < 1e-12);
    assert!((height(BridgeShape::Blend) - 0.15625).abs() < 1e-12);
}

#[test]
fn a_bridge_follows_a_path() {
    let points = vec![[1.0, 0.0, 0.0], [1.5, 0.0, 2.0], [2.0, 0.0, 0.0]];
    let path = crate::surfacing::NurbsCurve3D::from_cvs(2, points, None).unwrap();
    let strip = BorderStrip {
        shape: BridgeShape::Along(&path),
        ..plain(2)
    };
    let made = two_sheets(1.0)
        .bridged_borders([&LEFT, &RIGHT], strip)
        .unwrap();
    let top = made.vertices.iter().filter(|at| (at[2] - 1.0).abs() < 1e-6);
    assert_eq!(top.count(), 3, "{:?}", made.vertices);
}
