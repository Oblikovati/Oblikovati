// SPDX-License-Identifier: GPL-2.0-only
//! Parts and cuts of a cage (#4405).
use super::*;

fn sheet() -> SubdCage {
    SubdCage::plane_grid(4, 2, 4.0, 2.0).unwrap()
}

/// The edges of `sheet` on the line y = 0: each column has three vertices.
const LINE: [Edge; 4] = [[1, 4], [4, 7], [7, 10], [10, 13]];

#[test]
fn some_faces_and_the_other_faces_are_the_complete_cage() {
    let mut cage = sheet();
    cage.edge_creases.insert((1, 4), 1.0);
    cage.edge_creases.insert((0, 1), 1.0);
    let part = cage.only_faces(&[0, 2]).unwrap();
    assert_eq!((part.faces.len(), part.vertices.len()), (2, 6));
    // The edge between the faces 0 and 1 is a border now, and only the old border has its crease.
    assert_eq!(part.edge_creases.len(), 1);
    assert_eq!(cage.without_faces(&[0, 2]).unwrap().faces.len(), 6);
    let all: Vec<usize> = (0..8).collect();
    assert!(cage.without_faces(&all).is_err());
}

#[test]
fn a_cut_from_border_to_border_makes_two_pieces() {
    let mut cage = sheet();
    cage.edge_creases.insert((1, 4), 1.0);
    cage.edge_creases.insert((3, 4), 0.5);
    let made = cage.unwelded(&LINE).unwrap();
    assert_eq!(made.pieces().len(), 2);
    assert_eq!(made.border().len(), 12 + 8);
    assert_eq!(made.edge_creases.values().collect::<Vec<_>>(), [&0.5]);
}

#[test]
fn a_cut_that_stops_inside_makes_a_slit() {
    let made = sheet().unwelded(&LINE[..3]).unwrap();
    assert_eq!(made.pieces().len(), 1);
    assert_eq!(made.border().len(), 12 + 6);
}

#[test]
fn one_edge_inside_and_a_border_edge_open_nothing() {
    let cage = sheet();
    assert!(cage.unwelded(&[LINE[1]]).is_err());
    let reason = cage.unwelded(&[[0, 1]]).unwrap_err().to_string();
    assert!(reason.contains("open nothing"), "{reason}");
}
