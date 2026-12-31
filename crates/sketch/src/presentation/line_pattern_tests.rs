// SPDX-License-Identifier: GPL-2.0-only
//! The dashes of a loaded line type (#4430).

use super::dashes;

const LEVEL: [[f64; 2]; 2] = [[0.0, 0.0], [10.0, 0.0]];

fn spans(pattern: &[f64], pixel: f64) -> Vec<[f64; 2]> {
    let parts = dashes(&[LEVEL.to_vec()], pattern, pixel).into_iter();
    let ends = |part: Vec<[f64; 2]>| [part[0][0], part[part.len() - 1][0]];
    parts.map(ends).collect()
}

fn assert_near(found: &[[f64; 2]], wanted: &[[f64; 2]]) {
    assert!(found.len() >= wanted.len(), "{found:?}");
    for (found, wanted) in found.iter().flatten().zip(wanted.iter().flatten()) {
        assert!((found - wanted).abs() < 1e-9, "{found} is not {wanted}");
    }
}

/// The gap is the shortest length, thus it has 6 pixels of 0.1 cm.
#[test]
fn each_length_of_the_pattern_has_its_part_of_the_line() {
    let border = spans(&[0.5, -0.25, 0.5, -0.25, 0.0, -0.25], 0.1);
    let wanted = [[0.0, 1.2], [1.8, 3.0], [3.6, 3.7], [4.3, 5.5]];
    assert_near(&border, &wanted);
}

#[test]
fn a_file_in_millimeters_gives_the_same_dashes_as_one_in_inches() {
    let inches = spans(&[0.5, -0.25], 0.1);
    assert_near(&spans(&[12.7, -6.35], 0.1), &inches);
}

#[test]
fn the_dashes_keep_their_size_on_the_screen() {
    let [near, far] = [0.05, 0.1].map(|pixel| spans(&[0.5, -0.25], pixel)[0][1] / pixel);
    assert!((near - far).abs() < 1e-9, "{near} and {far} pixels");
}

#[test]
fn a_dash_goes_around_a_corner() {
    let corner = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]];
    let parts = dashes(&[corner], &[2.0, -1.0], 0.1);
    assert_eq!(parts[0].len(), 3, "{parts:?}");
    assert_near(&[parts[0][1], parts[0][2]], &[[1.0, 0.0], [1.0, 0.2]]);
}

#[test]
fn a_pattern_without_a_gap_keeps_the_line() {
    assert_eq!(spans(&[1.0], 0.1), [[0.0, 10.0]]);
    assert_eq!(spans(&[], 0.1), [[0.0, 10.0]]);
}

#[test]
fn a_very_near_view_has_a_limited_number_of_dashes() {
    assert!(spans(&[0.5, -0.25], 1e-9).len() <= 4097);
}
