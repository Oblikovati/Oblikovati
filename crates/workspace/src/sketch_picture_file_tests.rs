// SPDX-License-Identifier: GPL-2.0-only
//! The size of a picture comes from the resolution in its file (#4430).

use super::{decode_picture, picture_size_cm, pixels_per_cm};
use image::{ImageFormat, RgbImage};
use std::io::Cursor;

fn encoded(format: ImageFormat) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    let picture = RgbImage::from_pixel(64, 48, image::Rgb([240, 180, 40]));
    picture.write_to(&mut bytes, format).unwrap();
    bytes.into_inner()
}

fn size_of(bytes: &[u8]) -> [f64; 2] {
    picture_size_cm(bytes, &decode_picture(bytes).unwrap())
}

#[test]
fn a_bitmap_has_the_size_of_its_resolution() {
    let mut bytes = encoded(ImageFormat::Bmp);
    for at in [38, 42] {
        bytes[at..at + 4].copy_from_slice(&2835_u32.to_le_bytes());
    }
    let [width, height] = size_of(&bytes);
    assert!((width - 2.2575).abs() < 1.0e-4 && (height - 1.6931).abs() < 1.0e-4);
}

#[test]
fn a_png_has_the_size_of_its_resolution() {
    let mut bytes = encoded(ImageFormat::Png);
    // The first chunk ends after its length, its name, its 13 bytes, and its checksum.
    let mut chunk = 9_u32.to_be_bytes().to_vec();
    chunk.extend(b"pHYs");
    chunk.extend(1000_u32.to_be_bytes());
    chunk.extend(2000_u32.to_be_bytes());
    chunk.extend([1, 0, 0, 0, 0]);
    bytes.splice(33..33, chunk);
    assert_eq!(pixels_per_cm(&bytes), Some([10.0, 20.0]));
}

#[test]
fn a_picture_without_a_resolution_has_96_pixels_in_an_inch() {
    let [width, height] = size_of(&encoded(ImageFormat::Png));
    assert!((width - 64.0 / 96.0 * 2.54).abs() < 1.0e-9);
    assert!((height - 48.0 / 96.0 * 2.54).abs() < 1.0e-9);
}

#[test]
fn a_jpeg_gives_its_resolution_for_each_unit() {
    let mut bytes = b"\xff\xd8\xff\xe0\0\x10JFIF\0\x01\x01\x01\0\x48\0\x48".to_vec();
    let inch = pixels_per_cm(&bytes).unwrap();
    assert!((inch[0] - 72.0 / 2.54).abs() < 1.0e-9);
    bytes[13] = 2;
    assert_eq!(pixels_per_cm(&bytes), Some([72.0; 2]));
}

#[test]
fn bytes_that_are_no_picture_are_refused() {
    let cause = decode_picture(b"Capture fixture").unwrap_err();
    assert!(cause.contains("expected a bitmap"), "{cause}");
}
