// SPDX-License-Identifier: GPL-2.0-only
use super::{CURVE, REACH, has_color, new_color, parse, target_colors};
use crate::steps::drawing::frame_probe::RgbaImage;

const LINE: [i32; 3] = [150, 140, 255];
const HIGHLIGHT: [i32; 3] = [60, 200, 220];

fn picture(line: &[[i32; 3]]) -> RgbaImage {
    let mut pixels = vec![20_u8; 40 * 40 * 4];
    for (index, color) in line.iter().enumerate() {
        let at = (18 * 40 + 20 + index) * 4;
        pixels[at..at + 3].copy_from_slice(&color.map(|channel| channel as u8));
    }
    RgbaImage {
        width: 40,
        height: 40,
        pixels,
    }
}

#[test]
fn the_kept_colors_are_the_colors_near_the_middle() {
    let colors = target_colors(&picture(&[LINE]));
    assert_eq!(colors, [[20; 3], LINE]);
    assert_eq!(parse(&format!("{colors:?}")), colors);
}

#[test]
fn a_highlight_that_leaves_a_part_of_the_line_is_a_new_color() {
    let before = target_colors(&picture(&[LINE]));
    let now = target_colors(&picture(&[LINE, HIGHLIGHT]));
    assert_eq!(new_color(&before, &now), Some(HIGHLIGHT));
}

#[test]
fn a_small_difference_is_not_a_new_color() {
    let before = target_colors(&picture(&[LINE]));
    let now = target_colors(&picture(&[[140, 150, 240]]));
    assert_eq!(new_color(&before, &now), None);
}

#[test]
fn a_color_counts_only_at_its_distances_from_the_middle() {
    let near = picture(&[HIGHLIGHT]);
    assert!(has_color(&near, 0..=REACH, HIGHLIGHT) && !has_color(&near, 0..=REACH, LINE));
    assert!(!has_color(&near, CURVE, HIGHLIGHT));
    let long = picture(&[HIGHLIGHT; 20]);
    assert!(has_color(&long, 10..=19, HIGHLIGHT));
}
