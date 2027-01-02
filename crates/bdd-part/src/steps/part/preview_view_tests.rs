// SPDX-License-Identifier: GPL-2.0-only
//! The search for the changed faces in a picture (#4432).
use super::{PreviewArea, changed_area, different_pixels};

const GREY: [u8; 3] = [160, 165, 172];
const GREEN: [u8; 3] = [92, 150, 110];

#[test]
fn a_changed_face_gives_its_area_and_a_thin_line_does_not() {
    let (width, height) = (40, 20);
    let mut pixels = vec![GREY; width * height];
    for y in 5..11 {
        pixels[y * width + 10..y * width + 30].fill(GREEN);
    }
    // The green axis of the triad.
    for y in 12..20 {
        pixels[y * width + 2..y * width + 4].fill(GREEN);
    }
    let area = changed_area(width, &pixels);
    let expected = PreviewArea {
        pixels: 120,
        left: 10,
        top: 5,
        right: 30,
        bottom: 11,
    };
    assert_eq!(area, expected);
    assert_eq!((area.right - area.left, area.bottom - area.top), (20, 6));
}

/// The edge of a selected sketch along the block was a preview that did not go away (#4405).
#[test]
fn a_line_along_a_row_is_no_preview() {
    const EDGE: [u8; 3] = [64, 212, 180];
    let (width, height) = (240, 20);
    let mut pixels = vec![GREY; width * height];
    pixels[8 * width..10 * width].fill(EDGE);
    assert_eq!(changed_area(width, &pixels), PreviewArea::default());
}

/// The highlight of a selected sketch plane was a preview that did not go away (#4432).
#[test]
fn a_cut_has_an_area_and_a_selected_plane_does_not() {
    const CUT: [u8; 3] = [150, 95, 92];
    const PLANES: [[u8; 3]; 3] = [[87, 58, 30], [88, 60, 36], [88, 58, 32]];
    assert_eq!(changed_area(8, &[CUT; 64]).pixels, 64);
    for plane in PLANES {
        assert_eq!(changed_area(8, &[plane; 64]), PreviewArea::default());
    }
}

#[test]
fn a_model_without_a_change_has_no_area() {
    let area = changed_area(8, &[GREY; 64]);
    assert_eq!(area, PreviewArea::default());
}

#[test]
fn only_a_clear_change_of_a_color_is_a_different_pixel() {
    let kept = [GREY; 4].concat();
    let faint = [162, 165, 172];
    assert_eq!(different_pixels(&kept, &[GREY; 4]), 0);
    assert_eq!(different_pixels(&kept, &[GREY, faint, GREEN, GREEN]), 2);
}
