// SPDX-License-Identifier: GPL-2.0-only
//! Bitmaps of the `sketch/image` scenarios, and the picture file of the appearance editor.

type Color = [u8; 3];

const DARK: Color = [30, 30, 30];
const RED: Color = [240, 30, 30];
const GREEN: Color = [30, 210, 70];
const BLUE: Color = [30, 80, 240];
const WHITE: Color = [235, 235, 235];
const YELLOW: Color = [240, 180, 40];
const CYAN: Color = [20, 220, 220];
/// 72 dots per inch.
const PIXELS_PER_METER: u32 = 2835;

/// 64 x 48 pixels. The description does not give the size of a square.
pub(super) fn checkerboard() -> Vec<u8> {
    bitmap([64, 48], |x, y| {
        if (x / 8 + y / 8) % 2 == 0 {
            WHITE
        } else {
            DARK
        }
    })
}

/// 64 x 64 pixels. The scenario gives only the colors, the pattern and the file type.
pub(super) fn blue_and_gold_checker() -> Vec<u8> {
    const SIDE: u32 = 64;
    let places = (0..SIDE).flat_map(|y| (0..SIDE).map(move |x| [x, y]));
    let is_blue = |[x, y]: [u32; 2]| (x / 16 + y / 16) % 2 == 0;
    let pixels = places.flat_map(|place| if is_blue(place) { BLUE } else { YELLOW });
    let mut bytes = Vec::new();
    let mut picture = png::Encoder::new(&mut bytes, SIDE, SIDE);
    picture.set_color(png::ColorType::Rgb);
    // The settings of png 0.17. The bytes of a file must not change with the package.
    picture.set_deflate_compression(png::DeflateCompression::FdeflateUltraFast);
    picture.set_filter(png::Filter::Sub);
    let mut writer = picture.write_header().expect("a header in memory");
    let written = writer.write_image_data(&pixels.collect::<Vec<u8>>());
    written.expect("three bytes for each pixel");
    writer.finish().expect("a picture in memory can end");
    bytes
}

/// 80 x 60 pixels, with a different color in each corner. `p.png` of the snapshot is the same picture.
pub(super) fn color_reference() -> Vec<u8> {
    bitmap([80, 60], |x, y| reference_color(x, y, YELLOW))
}

/// The same picture on cyan. Its bytes have the SHA-256 that `FIXTURES.md` records.
pub(super) fn changed_color_reference() -> Vec<u8> {
    bitmap([80, 60], |x, y| reference_color(x, y, CYAN))
}

/// 50 bytes: the header has a very large size, and the file ends before the header ends.
pub(super) fn malformed() -> Vec<u8> {
    let mut bytes = headers([i32::MAX as u32, i32::MAX as u32], 0);
    bytes.truncate(50);
    bytes
}

fn reference_color(x: u32, y: u32, background: Color) -> Color {
    match (x, y) {
        (0..20, 0..20) => RED,
        (60.., 0..20) => GREEN,
        (0..20, 40..) => BLUE,
        (60.., 40..) => WHITE,
        (34..46, 10..50) => DARK,
        _ => background,
    }
}

/// An uncompressed bitmap of 24 bits. The width is a multiple of four, thus a row has no padding.
fn bitmap([width, height]: [u32; 2], color: impl Fn(u32, u32) -> Color) -> Vec<u8> {
    let mut bytes = headers([width, height], width * height * 3);
    for y in (0..height).rev() {
        bytes.extend((0..width).flat_map(|x| {
            let [red, green, blue] = color(x, y);
            [blue, green, red]
        }));
    }
    bytes
}

fn headers([width, height]: [u32; 2], pixel_bytes: u32) -> Vec<u8> {
    let mut bytes = b"BM".to_vec();
    let mut put = |values: &[u32]| bytes.extend(values.iter().flat_map(|v| v.to_le_bytes()));
    put(&[54 + pixel_bytes, 0, 54, 40, width, height]);
    // One plane in the low half, and 24 bits for each pixel in the high half.
    put(&[1 | 24 << 16, 0, pixel_bytes]);
    put(&[PIXELS_PER_METER, PIXELS_PER_METER, 0, 0]);
    bytes
}
