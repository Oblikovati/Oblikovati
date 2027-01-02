// SPDX-License-Identifier: GPL-2.0-only
//! Rows of picked vertices (#4405).
use super::*;

/// Vertex `5 * row + column` of 4 x 4 faces.
fn sheet() -> SubdCage {
    SubdCage::plane_grid(4, 4, 4.0, 4.0).unwrap()
}

#[test]
fn a_row_is_in_the_order_of_its_edges() {
    let row = sheet().row_of(&[8, 6, 7], "contiguous").unwrap();
    assert_eq!(
        (row.vertices.clone(), row.is_closed),
        (vec![8, 7, 6], false)
    );
    assert_eq!(row.edges(), [[8, 7], [7, 6]]);
    assert_eq!((row.beside(0), row.beside(1)), (vec![1], vec![0, 2]));
}

#[test]
fn a_closed_row_starts_at_the_first_pick_and_goes_to_the_second() {
    let ring = [7, 6, 11, 16, 17, 18, 13, 8];
    let row = sheet().row_of(&ring, "contiguous").unwrap();
    assert!(row.is_closed);
    assert_eq!(row.vertices, ring);
    assert_eq!(row.beside(0), [7, 1]);
    assert_eq!(row.edges().len(), 8);
}

#[test]
fn picks_that_are_not_one_row_are_refused() {
    for picked in [&[6, 7][..], &[6, 7, 9], &[6, 7, 8, 12], &[], &[1, 99, 2]] {
        let reason = sheet().row_of(picked, "contiguous").unwrap_err();
        let reason = reason.to_string();
        assert!(reason.contains("at least 3 contiguous CVs"), "{reason}");
    }
    let inside = sheet().border_row_of(&[6, 7, 8]).unwrap_err().to_string();
    assert!(inside.contains("at least 3 border CVs"), "{inside}");
    assert!(sheet().border_row_of(&[0, 1, 2, 3, 4, 9]).is_ok());
}

#[test]
fn the_surface_or_the_cage_goes_to_the_targets() {
    let targets = [
        (11, [-1.0, 0.0, 0.3]),
        (12, [0.0, 0.1, 0.5]),
        (13, [1.0, 0.0, 0.3]),
    ];
    let mut cage = sheet();
    cage.put_on(&targets, AlignedPart::ControlCage).unwrap();
    assert_eq!(cage.vertices[12], targets[1].1);
    let mut surface = sheet();
    surface.put_on(&targets, AlignedPart::LimitSurface).unwrap();
    assert!(
        surface.vertices[12][2] > 0.5,
        "the cage goes beyond the surface"
    );
    assert_eq!(surface.vertices[7], sheet().vertices[7], "the others stay");
}

#[test]
fn shares_follow_the_length() {
    let places = [[0.0; 3], [1.0, 0.0, 0.0], [1.0, 3.0, 0.0]];
    assert_eq!(shares_along(&places), [0.0, 0.25, 1.0]);
}
