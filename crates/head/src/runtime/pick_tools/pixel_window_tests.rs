// SPDX-License-Identifier: GPL-2.0-only
//! Boxes and distances in pixels (#4405).
use super::*;

const INSIDE: [[Pixel; 2]; 1] = [[[2, 2], [8, 8]]];
const PARTLY: [[Pixel; 2]; 2] = [[[2, 2], [8, 8]], [[8, 8], [20, 8]]];
const THROUGH: [[Pixel; 2]; 1] = [[[-5, 5], [20, 5]]];

#[test]
fn a_drag_to_the_right_takes_only_complete_objects() {
    let window = PixelWindow::of_drag([0, 10], [10, 0]);
    assert!(window.takes(&INSIDE));
    assert!(!window.takes(&PARTLY) && !window.takes(&THROUGH) && !window.takes(&[]));
}

#[test]
fn a_drag_to_the_left_takes_also_objects_that_cross_the_border() {
    let window = PixelWindow::of_drag([10, 0], [0, 10]);
    assert!(window.takes(&INSIDE) && window.takes(&PARTLY) && window.takes(&THROUGH));
    assert!(!window.takes(&[[[12, 0], [12, 10]]]), "beside the box");
    assert!(!window.takes(&[[[-6, 3], [3, -6]]]), "around a corner");
}

#[test]
fn the_gap_to_a_line_ends_at_its_ends() {
    let line = [[0, 0], [10, 0]];
    let gaps = [[5, 3], [13, 4]].map(|at| gap_to_line(at, line));
    assert_eq!(gaps, [3.0, 5.0]);
    assert_eq!(gap_to_line([3, 4], [[0, 0]; 2]), 5.0);
}

#[test]
fn a_point_is_inside_or_outside_a_polygon() {
    let corners = [[0, 0], [10, 0], [10, 10], [0, 10]];
    assert!(is_inside([5, 5], &corners));
    assert!(!is_inside([15, 5], &corners));
}

#[test]
fn two_boxes_have_a_common_part_or_none() {
    let window = PixelWindow::of_drag([0, 0], [10, 10]);
    assert_eq!(window.common([[5, 5], [20, 20]]), Some([[5, 5], [10, 10]]));
    assert_eq!(window.common([[11, 0], [20, 20]]), None);
    assert_eq!(bounds([[3, 9], [5, 1]].into_iter()), Some([[3, 1], [5, 9]]));
}
