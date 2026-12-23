// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn sheet_canvas_puts_the_sheet_in_the_middle_with_y_up() {
    let place = SheetPlacement::fit([100, 50, 1100, 750], [420.0, 297.0]).unwrap();
    let [low, high] = [[0.0, 0.0], [420.0, 297.0]].map(|corner| place.pixel(corner));
    assert!(low[1] > high[1], "the origin is at the lower corner");
    assert!((low[0] - 100.0 - (1100.0 - high[0])).abs() < 1e-9); // tol:test
    assert!((high[1] - 50.0 - (750.0 - low[1])).abs() < 1e-9); // tol:test
    assert!((high[1] - 62.0).abs() < 1e-9 || (low[0] - 112.0).abs() < 1e-9); // tol:test
}

#[test]
fn sheet_canvas_finds_the_sheet_point_of_its_own_pixels() {
    let place = SheetPlacement::fit([0, 0, 1000, 700], [420.0, 297.0]).unwrap();
    let pixel = place.pixel([80.0, 220.0]).map(|value| value.round() as i32);
    let [x, y] = place.sheet_mm(pixel);
    let half_pixel = place.length_mm(0.5);
    assert!((x - 80.0).abs() <= half_pixel && (y - 220.0).abs() <= half_pixel);
}

#[test]
fn sheet_canvas_dashes_continue_around_a_corner() {
    let dashes = dashed(&[[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]]);
    let expected = [
        [[0.0, 0.0], [5.0, 0.0]],
        [[8.0, 0.0], [10.0, 0.0]],
        [[10.0, 0.0], [10.0, 3.0]],
        [[10.0, 6.0], [10.0, 10.0]],
    ];
    assert_eq!(dashes, expected);
}
