// SPDX-License-Identifier: GPL-2.0-only
//! Safe aspect-preserving thumbnail resizer and pixel-layout formatter (ADR-0028, #4288).
#![forbid(unsafe_code)]

use oblikovati_storage::{MAX_PREVIEW_DIM, SavedPicture, extract_preview_picture_reader};
use std::{
    fmt,
    fs::{self, File},
    io::{BufRead, BufReader},
    path::Path,
};

/// Output pixel format tailored to each OS thumbnail host.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PixelFormat {
    /// Straight RGBA8 used for PNG encoding on Linux (`oblikovati-thumbnailer`).
    StraightRgba8,
    /// Premultiplied RGBA8 used by macOS `CGImageAlphaInfo.premultipliedLast`.
    PremultipliedRgba8,
    /// Top-down 32-bit BGRA8 used by Windows `CreateDIBSection` (`WTSAT_ARGB`).
    TopDownBgra8,
}

/// Resized thumbnail pixel buffer ready for OS shell delivery or PNG writing.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RenderedThumbnail {
    pub width: u32,
    pub height: u32,
    pub format: PixelFormat,
    pub pixels: Vec<u8>,
}

/// Typed error for thumbnail extraction, scaling, and encoding.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ThumbnailError(pub String);

impl fmt::Display for ThumbnailError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ThumbnailError {}

/// Stream a document reader and render its embedded `previewPicture` into `format`.
pub fn render_reader<R: BufRead>(
    reader: R,
    max_size: u32,
    format: PixelFormat,
) -> Result<Option<RenderedThumbnail>, ThumbnailError> {
    validate_max_size(max_size)?;
    let Some(picture) = extract_preview_picture_reader(reader).map_err(|e| ThumbnailError(e.0))?
    else {
        return Ok(None);
    };
    scale_picture(&picture, max_size, format).map(Some)
}

/// Render a document file on disk to an atomic PNG at `output`; returns `Ok(false)` if no preview exists.
pub fn render_file_to_png(
    input: &Path,
    output: &Path,
    max_size: u32,
) -> Result<bool, ThumbnailError> {
    let file =
        File::open(input).map_err(|e| ThumbnailError(format!("open {}: {e}", input.display())))?;
    let Some(thumb) = render_reader(BufReader::new(file), max_size, PixelFormat::StraightRgba8)?
    else {
        return Ok(false);
    };
    let png_bytes = encode_rgba_png(&thumb)?;
    write_atomic(output, &png_bytes)?;
    Ok(true)
}

/// Resize `picture` preserving aspect ratio to fit within `max_size x max_size`.
pub fn scale_picture(
    picture: &SavedPicture,
    max_size: u32,
    format: PixelFormat,
) -> Result<RenderedThumbnail, ThumbnailError> {
    validate_max_size(max_size)?;
    let [sw, sh] = picture.extent;
    validate_source(sw, sh, picture.rgb.len())?;
    let (dw, dh) = fit_dimensions(sw, sh, max_size);
    let pixels = render_scaled_pixels(picture, dw, dh, format)?;
    Ok(RenderedThumbnail {
        width: dw,
        height: dh,
        format,
        pixels,
    })
}

fn render_scaled_pixels(
    picture: &SavedPicture,
    dw: u32,
    dh: u32,
    format: PixelFormat,
) -> Result<Vec<u8>, ThumbnailError> {
    let [sw, sh] = picture.extent;
    let mut pixels = Vec::with_capacity(checked_rgba_len(dw, dh)?);
    for dy in 0..dh {
        let sy = map_coord(dy, dh, sh);
        for dx in 0..dw {
            let sx = map_coord(dx, dw, sw);
            push_pixel(&mut pixels, sample_bilinear(picture, sx, sy), format);
        }
    }
    Ok(pixels)
}

/// Encode a `StraightRgba8` thumbnail as a standard 8-bit RGBA PNG.
pub fn encode_rgba_png(thumb: &RenderedThumbnail) -> Result<Vec<u8>, ThumbnailError> {
    if thumb.format != PixelFormat::StraightRgba8 {
        return Err(ThumbnailError(format!(
            "encode_rgba_png format {:?}: expected StraightRgba8",
            thumb.format
        )));
    }
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, thumb.width, thumb.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder
        .write_header()
        .map_err(|e| ThumbnailError(format!("png header: {e}")))?;
    writer
        .write_image_data(&thumb.pixels)
        .map_err(|e| ThumbnailError(format!("png data: {e}")))?;
    drop(writer);
    Ok(out)
}

fn validate_max_size(max_size: u32) -> Result<(), ThumbnailError> {
    if max_size == 0 || max_size > MAX_PREVIEW_DIM {
        return Err(ThumbnailError(format!(
            "max_size {max_size}: expected 1..={MAX_PREVIEW_DIM}"
        )));
    }
    Ok(())
}

fn validate_source(sw: u32, sh: u32, len: usize) -> Result<(), ThumbnailError> {
    if sw == 0 || sh == 0 || sw > MAX_PREVIEW_DIM || sh > MAX_PREVIEW_DIM {
        return Err(ThumbnailError(format!(
            "source extent [{sw}, {sh}]: expected 1..={MAX_PREVIEW_DIM}"
        )));
    }
    let expected = usize::try_from(sw)
        .ok()
        .and_then(|w| usize::try_from(sh).ok().and_then(|h| w.checked_mul(h)));
    if expected != Some(len) {
        return Err(ThumbnailError(format!(
            "source pixel count {len}: expected {expected:?}"
        )));
    }
    Ok(())
}

fn fit_dimensions(sw: u32, sh: u32, max_size: u32) -> (u32, u32) {
    let long = sw.max(sh);
    if sw >= sh {
        let dh = ((u64::from(sh) * u64::from(max_size) + u64::from(long) / 2) / u64::from(long))
            .max(1) as u32;
        (max_size, dh)
    } else {
        let dw = ((u64::from(sw) * u64::from(max_size) + u64::from(long) / 2) / u64::from(long))
            .max(1) as u32;
        (dw, max_size)
    }
}

fn checked_rgba_len(w: u32, h: u32) -> Result<usize, ThumbnailError> {
    usize::try_from(w)
        .ok()
        .and_then(|x| usize::try_from(h).ok().and_then(|y| x.checked_mul(y)))
        .and_then(|px| px.checked_mul(4))
        .ok_or_else(|| ThumbnailError(format!("output [{w}x{h}]: byte count overflow")))
}

fn map_coord(dst: u32, dst_len: u32, src_len: u32) -> f32 {
    if dst_len <= 1 || src_len <= 1 {
        return 0.0;
    }
    let ratio = (dst as f32 + 0.5) * (src_len as f32) / (dst_len as f32) - 0.5;
    ratio.clamp(0.0, (src_len - 1) as f32)
}

fn sample_bilinear(pic: &SavedPicture, fx: f32, fy: f32) -> [u8; 3] {
    let [sw, sh] = pic.extent;
    let x0 = (fx.floor() as u32).min(sw - 1);
    let y0 = (fy.floor() as u32).min(sh - 1);
    let x1 = (x0 + 1).min(sw - 1);
    let y1 = (y0 + 1).min(sh - 1);
    let tx = fx - x0 as f32;
    let ty = fy - y0 as f32;
    let p00 = pic.rgb[(y0 * sw + x0) as usize];
    let p10 = pic.rgb[(y0 * sw + x1) as usize];
    let p01 = pic.rgb[(y1 * sw + x0) as usize];
    let p11 = pic.rgb[(y1 * sw + x1) as usize];
    let mut out = [0u8; 3];
    for c in 0..3 {
        let top = p00[c] as f32 * (1.0 - tx) + p10[c] as f32 * tx;
        let bot = p01[c] as f32 * (1.0 - tx) + p11[c] as f32 * tx;
        out[c] = (top * (1.0 - ty) + bot * ty).round().clamp(0.0, 255.0) as u8;
    }
    out
}

fn push_pixel(out: &mut Vec<u8>, rgb: [u8; 3], format: PixelFormat) {
    match format {
        PixelFormat::StraightRgba8 | PixelFormat::PremultipliedRgba8 => {
            out.extend_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
        }
        PixelFormat::TopDownBgra8 => {
            out.extend_from_slice(&[rgb[2], rgb[1], rgb[0], 255]);
        }
    }
}

fn write_atomic(output: &Path, bytes: &[u8]) -> Result<(), ThumbnailError> {
    if let Some(parent) = output.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|e| ThumbnailError(format!("create_dir {}: {e}", parent.display())))?;
    }
    let tmp = output.with_extension("png.tmp");
    fs::write(&tmp, bytes).map_err(|e| ThumbnailError(format!("write {}: {e}", tmp.display())))?;
    fs::rename(&tmp, output).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        ThumbnailError(format!(
            "rename {} -> {}: {e}",
            tmp.display(),
            output.display()
        ))
    })
}
