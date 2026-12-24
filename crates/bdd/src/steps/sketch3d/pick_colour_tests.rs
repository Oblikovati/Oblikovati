// SPDX-License-Identifier: GPL-2.0-only
use super::{differ, parse, target_color};
use crate::steps::drawing::frame_probe::RgbaImage;

#[test]
fn the_line_near_the_middle_gives_the_color() {
    let mut pixels = vec![20_u8; 40 * 40 * 4];
    let at = (18 * 40 + 22) * 4;
    pixels[at..at + 3].copy_from_slice(&[150, 140, 255]);
    let img = RgbaImage {
        width: 40,
        height: 40,
        pixels,
    };
    assert_eq!(target_color(&img), [150, 140, 255]);
    assert_eq!(parse(&format!("{:?}", target_color(&img))), [150, 140, 255]);
}

#[test]
fn a_small_difference_is_the_same_color() {
    assert!(!differ([150, 140, 255], [140, 150, 240]));
    assert!(differ([150, 140, 255], [90, 220, 200]));
}
