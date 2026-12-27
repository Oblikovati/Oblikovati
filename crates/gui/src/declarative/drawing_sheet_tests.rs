// SPDX-License-Identifier: GPL-2.0-only
//! A sheet fits its window, keeps the point under the pointer, and has dashes that continue.

use super::SheetView;
use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::declarative::sheet_canvas::{dashes, triangle};

const AREA: WorkspaceArea = WorkspaceArea {
    left: 100.,
    top: 50.,
    right: 948.,
    bottom: 698.,
};
const A3: [f64; 2] = [420., 297.];

#[test]
fn a_new_request_shows_the_full_sheet_again() {
    let mut view = SheetView::default();
    let full = view.placement(AREA, A3);
    view.zoom_at(AREA, A3, [300., 200.], 5.);
    view.fit_on_request(0);
    assert_ne!(view.placement(AREA, A3), full, "no new request");
    view.fit_on_request(1);
    assert_eq!(view.placement(AREA, A3), full);
}

#[test]
fn a_new_sheet_fits_its_window_with_its_lower_left_corner_at_zero() {
    let placement = SheetView::default().placement(AREA, A3);
    let [x, y] = placement.to_sheet([524., 374.]);
    assert!((x - 210.).abs() < 1e-3 && (y - 148.5).abs() < 1e-3);
    let [left, bottom] = placement.to_window([0.; 2]);
    assert!((left - 124.).abs() < 1e-2, "{left}");
    assert!(bottom < AREA.bottom && bottom > 374.);
}

#[test]
fn the_wheel_keeps_the_point_under_the_pointer() {
    let mut view = SheetView::default();
    let pointer = [300., 200.];
    let before = view.placement(AREA, A3).to_sheet(pointer);
    view.zoom_at(AREA, A3, pointer, 5.);
    let zoomed = view.placement(AREA, A3);
    let after = zoomed.to_sheet(pointer);
    for axis in 0..2 {
        assert!(
            (before[axis] - after[axis]).abs() < 1e-2,
            "{before:?} {after:?}"
        );
    }
    assert!(zoomed.pixels_per_mm > 3.);
}

#[test]
fn dashes_continue_around_a_corner() {
    let corner = [[0., 0.], [5., 0.], [5., 10.]];
    let drawn = dashes(&corner, [4., 2.]);
    // The first space goes one unit around the corner.
    let expected = [
        [[0., 0.], [4., 0.]],
        [[5., 1.], [5., 5.]],
        [[5., 7.], [5., 10.]],
    ];
    assert_eq!(drawn, expected);
}

#[test]
fn a_direction_mark_points_up_in_the_window_when_it_points_up_on_the_sheet() {
    let [tip, a, b] = triangle([0., 0.], [10., 20.], [0., 1.]);
    assert_eq!(tip, [5., 0.]);
    assert_eq!([a[1], b[1]], [20., 20.]);
    let [tip, ..] = triangle([0., 0.], [10., 20.], [-1., 0.]);
    assert_eq!(tip, [0., 10.]);
}
