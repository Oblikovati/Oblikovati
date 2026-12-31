// SPDX-License-Identifier: GPL-2.0-only
//! The pixels of an image follow its orientation, its mask, and its file (#4430).

use super::SketchPictureStore;
use base64::{Engine, engine::general_purpose::STANDARD};
use image::{ImageFormat, RgbImage};
use oblikovati_sketch::{SketchEntityId, SketchImage};
use std::{io::Cursor, sync::Arc};

const RED: [u8; 3] = [255, 0, 0];
const BLUE: [u8; 3] = [0, 0, 255];

/// A picture of two pixels in one row.
fn encoded(colors: [[u8; 3]; 2]) -> Vec<u8> {
    let picture = RgbImage::from_raw(2, 1, colors.concat()).unwrap();
    let mut bytes = Cursor::new(Vec::new());
    picture.write_to(&mut bytes, ImageFormat::Png).unwrap();
    bytes.into_inner()
}

fn red_and_blue() -> SketchImage {
    let id = SketchEntityId(4);
    let mut image = SketchImage::new(id, "a.png".into(), [0.0; 2], 2.0, 1.0, 0.0, 1.0);
    image.embedded_bytes_base64 = Some(STANDARD.encode(encoded([RED, BLUE])));
    image
}

fn alphas(rgba: &[u8]) -> Vec<u8> {
    rgba.chunks(4).map(|pixel| pixel[3]).collect()
}

#[test]
fn an_unchanged_image_keeps_its_pixels() {
    let mut store = SketchPictureStore::default();
    let mut image = red_and_blue();
    let (_, first) = store.picture(&image).unwrap();
    image.anchor = [5.0, 5.0];
    assert!(Arc::ptr_eq(&first, &store.picture(&image).unwrap().1));
}

#[test]
fn a_quarter_turn_to_the_left_puts_the_right_side_at_the_top() {
    let mut image = red_and_blue();
    image.orientation = image.orientation.rotate_ccw();
    let (extent, rgba) = SketchPictureStore::default().picture(&image).unwrap();
    assert_eq!(extent, [1, 2]);
    assert_eq!(*rgba, [0, 0, 255, 255, 255, 0, 0, 255]);
}

#[test]
fn the_mask_hides_only_the_color_of_the_key() {
    let mut store = SketchPictureStore::default();
    let mut image = red_and_blue();
    image.chroma_key = Some(BLUE);
    assert_eq!(alphas(&store.picture(&image).unwrap().1), [255, 255]);
    image.use_mask = true;
    assert_eq!(alphas(&store.picture(&image).unwrap().1), [255, 0]);
}

#[test]
fn the_opacity_goes_into_the_alpha() {
    let mut image = red_and_blue();
    image.opacity = 0.4;
    let (_, rgba) = SketchPictureStore::default().picture(&image).unwrap();
    assert_eq!(alphas(&rgba), [102, 102]);
}

#[test]
fn the_file_comes_before_the_kept_pixels() {
    let mut store = SketchPictureStore::default();
    let image = red_and_blue();
    store.files.insert("a.png".into(), encoded([BLUE, BLUE]));
    let (_, rgba) = store.picture(&image).unwrap();
    assert_eq!(rgba[..3], BLUE);
}

#[test]
fn an_image_without_pixels_tells_its_file() {
    let mut image = red_and_blue();
    image.embedded_bytes_base64 = None;
    let cause = SketchPictureStore::default().picture(&image).unwrap_err();
    assert!(cause.contains("a.png"), "{cause}");
}
