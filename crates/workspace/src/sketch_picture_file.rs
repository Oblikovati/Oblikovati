// SPDX-License-Identifier: GPL-2.0-only
//! Reads a picture file for a sketch: its pixels, and the size that its resolution gives (#4430).

use image::{DynamicImage, GenericImageView, ImageFormat};

/// A picture without a resolution has this many pixels in one inch, as in a web browser.
const DEFAULT_PIXELS_PER_CM: f64 = 96.0 / 2.54;
const BMP_RESOLUTION: usize = 38;
const PNG_RESOLUTION: &[u8] = b"pHYs";
/// The unit byte of a PNG resolution that means pixels per meter.
const PER_METER: u8 = 1;
const PER_INCH: u8 = 1;
const PER_CM: u8 = 2;

/// Decode the bytes of a bitmap, GIF, JPEG, or PNG picture.
///
/// # Errors
/// Returns the cause when the bytes are not one of these formats.
pub(crate) fn decode_picture(bytes: &[u8]) -> Result<DynamicImage, String> {
    let expected = "expected a bitmap, GIF, JPEG, or PNG picture";
    image::load_from_memory(bytes).map_err(|cause| format!("{expected}: {cause}"))
}

/// The width and the height of the picture in centimeters.
pub(crate) fn picture_size_cm(bytes: &[u8], picture: &DynamicImage) -> [f64; 2] {
    let (width, height) = picture.dimensions();
    let density = pixels_per_cm(bytes).unwrap_or([DEFAULT_PIXELS_PER_CM; 2]);
    [
        f64::from(width) / density[0],
        f64::from(height) / density[1],
    ]
}

fn pixels_per_cm(bytes: &[u8]) -> Option<[f64; 2]> {
    let found = match image::guess_format(bytes).ok()? {
        ImageFormat::Bmp => per_meter([
            u32::from_le_bytes(four_bytes(bytes, BMP_RESOLUTION)?),
            u32::from_le_bytes(four_bytes(bytes, BMP_RESOLUTION + 4)?),
        ]),
        ImageFormat::Png => png_density(bytes)?,
        ImageFormat::Jpeg => jpeg_density(bytes)?,
        _ => return None,
    };
    found.iter().all(|density| *density > 0.0).then_some(found)
}

fn per_meter(pixels: [u32; 2]) -> [f64; 2] {
    pixels.map(|count| f64::from(count) / 100.0)
}

fn four_bytes(bytes: &[u8], at: usize) -> Option<[u8; 4]> {
    bytes.get(at..at + 4)?.try_into().ok()
}

/// The chunk has two counts and the byte of the unit after its name.
fn png_density(bytes: &[u8]) -> Option<[f64; 2]> {
    let name = bytes
        .windows(PNG_RESOLUTION.len())
        .position(|part| part == PNG_RESOLUTION)?;
    let values = name + PNG_RESOLUTION.len();
    let counts = [
        u32::from_be_bytes(four_bytes(bytes, values)?),
        u32::from_be_bytes(four_bytes(bytes, values + 4)?),
    ];
    (*bytes.get(values + 8)? == PER_METER).then(|| per_meter(counts))
}

/// A JFIF file has the unit and two counts after its version.
fn jpeg_density(bytes: &[u8]) -> Option<[f64; 2]> {
    let marker = bytes.get(6..11)?;
    let [unit, x_high, x_low, y_high, y_low] = bytes.get(13..18)?.try_into().ok()?;
    let counts = [[x_high, x_low], [y_high, y_low]].map(u16::from_be_bytes);
    let density = counts.map(f64::from);
    match unit {
        _ if marker != b"JFIF\0" => None,
        PER_INCH => Some(density.map(|count| count / 2.54)),
        PER_CM => Some(density),
        _ => None,
    }
}

#[cfg(test)]
#[path = "sketch_picture_file_tests.rs"]
mod tests;
