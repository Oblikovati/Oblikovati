// SPDX-License-Identifier: GPL-2.0-only
//! The number of edges of a trim boundary (#4405).
use super::{TrimKeepRegion, straight_runs::without_straight_points, trim_surface_by_plane};
use crate::surfacing::primary_surfaces::primitive_plane;

fn edges_after(origin: [f64; 3], normal: [f64; 3]) -> usize {
    let (x, y) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let flat = primitive_plane([0.0; 3], x, y, 10.0, 4.0).expect("plane");
    let trimmed = trim_surface_by_plane(&flat, origin, normal, TrimKeepRegion::KeepInside);
    trimmed.expect("trim").faces[0].loops[0].uses.len()
}

#[test]
fn a_plane_cuts_a_flat_surface_along_one_edge() {
    assert_eq!(edges_after([4.0, 0.0, 0.0], [1.0, 0.0, 0.0]), 4);
    // The two sides of 10 cm are cut at 3 cm and at 5 cm.
    assert_eq!(edges_after([4.0, 2.0, 0.0], [1.0, -0.5, 0.0]), 4);
    // The cut goes from one side to the side next to it.
    assert_eq!(edges_after([1.0, 1.0, 0.0], [1.0, 1.0, 0.0]), 3);
}

#[test]
fn a_start_in_the_middle_of_a_side_is_left_out() {
    let square = [[0.5, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [0.0, 0.0]];
    assert_eq!(without_straight_points(&square), square[1..]);
}

#[test]
fn a_bend_and_a_way_back_keep_their_points() {
    let arc: Vec<[f64; 2]> = (0..48)
        .map(|i| 0.1 * f64::from(i))
        .map(|angle| [angle.cos(), angle.sin()])
        .collect();
    assert_eq!(without_straight_points(&arc), arc);
    let spike = [[0.0, 0.0], [2.0, 0.0], [1.0, 0.0], [1.0, 1.0]];
    assert_eq!(without_straight_points(&spike), spike);
}
