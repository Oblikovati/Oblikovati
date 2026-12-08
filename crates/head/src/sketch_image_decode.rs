// SPDX-License-Identifier: GPL-2.0-only
//! Raster image decoding (BMP/PNG), base64 embedding, orientation, masking, and Windows HSL.
use oblikovati_model::document_sketch::SketchImageOrientation;
use std::path::Path;

/// Default 72 DPI resolution in pixels per meter when image metadata omits physical density.
const DEFAULT_PPM: f64 = 2835.0;

#[derive(Clone, Debug)]
#[doc(hidden)]
pub struct DecodedSketchImage {
    pub width: u32,
    pub height: u32,
    /// Physical `[width, height]` in model centimeters.
    pub physical_size_cm: [f64; 2],
    /// Top-down straight-alpha RGBA8 pixels (`width * height * 4`).
    pub rgba: Vec<u8>,
}

pub(crate) fn decode_image_file(path: &Path) -> Result<(DecodedSketchImage, Vec<u8>), String> {
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("image");
    let bytes = std::fs::read(path).map_err(|cause| format!("read {file_name}: {cause}"))?;
    let decoded = decode_image_bytes(&bytes, file_name)?;
    Ok((decoded, bytes))
}

pub(crate) fn decode_image_bytes(
    bytes: &[u8],
    file_name: &str,
) -> Result<DecodedSketchImage, String> {
    if bytes.starts_with(b"BM") {
        decode_bmp(bytes).ok_or_else(|| format!("{file_name} is too large to insert."))
    } else if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        decode_png(bytes).ok_or_else(|| format!("{file_name} is too large to insert."))
    } else {
        Err(format!("{file_name} is too large to insert."))
    }
}

fn decode_bmp(bytes: &[u8]) -> Option<DecodedSketchImage> {
    if bytes.len() < 54 {
        return None;
    }
    let offset = u32::from_le_bytes(bytes.get(10..14)?.try_into().ok()?) as usize;
    let dib_size = u32::from_le_bytes(bytes.get(14..18)?.try_into().ok()?);
    if dib_size < 40 {
        return None;
    }
    let width_i = i32::from_le_bytes(bytes.get(18..22)?.try_into().ok()?);
    let height_i = i32::from_le_bytes(bytes.get(22..26)?.try_into().ok()?);
    let bpp = u16::from_le_bytes(bytes.get(28..30)?.try_into().ok()?);
    let compression = u32::from_le_bytes(bytes.get(30..34)?.try_into().ok()?);
    if width_i <= 0 || height_i == 0 || compression != 0 || (bpp != 24 && bpp != 32) {
        return None;
    }
    let width = width_i as u32;
    let height = height_i.unsigned_abs();
    let xppm = i32::from_le_bytes(bytes.get(38..42)?.try_into().ok()?);
    let yppm = i32::from_le_bytes(bytes.get(42..46)?.try_into().ok()?);
    let bytes_per_pixel = usize::from(bpp / 8);
    let stride = (width as usize * bytes_per_pixel + 3) & !3;
    let needed = offset.checked_add(stride.checked_mul(height as usize)?)?;
    if bytes.len() < needed {
        return None;
    }
    let mut rgba = vec![0u8; width as usize * height as usize * 4];
    let bottom_up = height_i > 0;
    for y in 0..height as usize {
        let src_row = if bottom_up {
            height as usize - 1 - y
        } else {
            y
        };
        let row_start = offset + src_row * stride;
        for x in 0..width as usize {
            let si = row_start + x * bytes_per_pixel;
            let di = (y * width as usize + x) * 4;
            rgba[di] = bytes[si + 2];
            rgba[di + 1] = bytes[si + 1];
            rgba[di + 2] = bytes[si];
            rgba[di + 3] = if bytes_per_pixel == 4 {
                bytes[si + 3]
            } else {
                255
            };
        }
    }
    let px_per_m_x = if xppm > 0 {
        f64::from(xppm)
    } else {
        DEFAULT_PPM
    };
    let px_per_m_y = if yppm > 0 {
        f64::from(yppm)
    } else {
        DEFAULT_PPM
    };
    Some(DecodedSketchImage {
        width,
        height,
        physical_size_cm: [
            f64::from(width) / px_per_m_x * 100.0,
            f64::from(height) / px_per_m_y * 100.0,
        ],
        rgba,
    })
}

fn decode_png(bytes: &[u8]) -> Option<DecodedSketchImage> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    let samples = &buf[..info.buffer_size()];
    let width = info.width;
    let height = info.height;
    if width == 0 || height == 0 {
        return None;
    }
    let mut rgba = Vec::with_capacity(width as usize * height as usize * 4);
    match info.color_type {
        png::ColorType::Rgba => rgba.extend_from_slice(samples),
        png::ColorType::Rgb => {
            for &[r, g, b] in samples.as_chunks::<3>().0 {
                rgba.extend_from_slice(&[r, g, b, 255]);
            }
        }
        png::ColorType::Grayscale => {
            for &g in samples {
                rgba.extend_from_slice(&[g, g, g, 255]);
            }
        }
        png::ColorType::GrayscaleAlpha => {
            for &[g, a] in samples.as_chunks::<2>().0 {
                rgba.extend_from_slice(&[g, g, g, a]);
            }
        }
        png::ColorType::Indexed => return None,
    }
    Some(DecodedSketchImage {
        width,
        height,
        physical_size_cm: [
            f64::from(width) / DEFAULT_PPM * 100.0,
            f64::from(height) / DEFAULT_PPM * 100.0,
        ],
        rgba,
    })
}

/// Produce oriented RGBA8 pixels with optional chroma-key transparency masking.
#[cfg(all(any(test, feature = "test-support"), target_os = "linux"))]
#[allow(dead_code)]
pub(crate) fn render_oriented_rgba(
    img: &DecodedSketchImage,
    orientation: SketchImageOrientation,
    use_mask: bool,
    chroma_key: Option<[u8; 3]>,
) -> (u32, u32, Vec<u8>) {
    let src_w = img.width as usize;
    let src_h = img.height as usize;
    let (out_w, out_h) = orientation.output_dimensions(src_w, src_h);
    let mut out = vec![0u8; out_w * out_h * 4];
    for dy in 0..out_h {
        for dx in 0..out_w {
            let (sx, sy) = orientation.map_screen_to_source(dx, dy, src_w, src_h);
            let si = (sy * src_w + sx) * 4;
            let di = (dy * out_w + dx) * 4;
            let r = img.rgba[si];
            let g = img.rgba[si + 1];
            let b = img.rgba[si + 2];
            let mut a = img.rgba[si + 3];
            if use_mask && chroma_key == Some([r, g, b]) {
                a = 0;
            }
            out[di] = r;
            out[di + 1] = g;
            out[di + 2] = b;
            out[di + 3] = a;
        }
    }
    (out_w as u32, out_h as u32, out)
}

/// Lower-left pixel RGB of the oriented image (default chroma key when enabling Use Mask).
pub(crate) fn lower_left_rgb(
    img: &DecodedSketchImage,
    orientation: SketchImageOrientation,
) -> [u8; 3] {
    let src_w = img.width as usize;
    let src_h = img.height as usize;
    let (_out_w, out_h) = orientation.output_dimensions(src_w, src_h);
    let (sx, sy) = orientation.map_screen_to_source(0, out_h.saturating_sub(1), src_w, src_h);
    let si = (sy * src_w + sx) * 4;
    [img.rgba[si], img.rgba[si + 1], img.rgba[si + 2]]
}

/// Convert RGB (`0..=255`) to Windows Color Dialog HSL (`0..=240`).
pub(crate) fn rgb_to_win_hsl([r, g, b]: [u8; 3]) -> [u16; 3] {
    let rf = f64::from(r) / 255.0;
    let gf = f64::from(g) / 255.0;
    let bf = f64::from(b) / 255.0;
    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let delta = max - min;
    let l = (max + min) * 0.5;
    let s = if delta <= 1e-12 {
        0.0
    } else {
        delta / (1.0 - (2.0 * l - 1.0).abs())
    };
    let h_deg = if delta <= 1e-12 {
        0.0
    } else if (max - rf).abs() <= 1e-12 {
        60.0 * (((gf - bf) / delta).rem_euclid(6.0))
    } else if (max - gf).abs() <= 1e-12 {
        60.0 * (((bf - rf) / delta) + 2.0)
    } else {
        60.0 * (((rf - gf) / delta) + 4.0)
    };
    let h = ((h_deg / 360.0) * 240.0).round().clamp(0.0, 240.0) as u16;
    let s_u = (s * 240.0).round().clamp(0.0, 240.0) as u16;
    let l_u = (l * 240.0).round().clamp(0.0, 240.0) as u16;
    [h, s_u, l_u]
}

const B64_TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub(crate) fn encode_base64(input: &[u8]) -> String {
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = chunk.get(1).copied().map_or(0, u32::from);
        let b2 = chunk.get(2).copied().map_or(0, u32::from);
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64_TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(B64_TABLE[((triple >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            out.push(B64_TABLE[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(B64_TABLE[(triple & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

pub(crate) fn decode_base64(input: &str) -> Result<Vec<u8>, String> {
    let mut vals = Vec::with_capacity(input.len());
    for byte in input.bytes() {
        if byte.is_ascii_whitespace() {
            continue;
        }
        if byte == b'=' {
            vals.push(64u8);
            continue;
        }
        let val = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return Err("invalid base64 byte".into()),
        };
        vals.push(val);
    }
    if vals.len() % 4 != 0 {
        return Err("invalid base64 length".into());
    }
    let mut out = Vec::with_capacity(vals.len() / 4 * 3);
    for &[a, b, c, d] in vals.as_chunks::<4>().0 {
        if a >= 64 || b >= 64 {
            return Err("invalid base64 padding".into());
        }
        out.push((a << 2) | (b >> 4));
        if c < 64 {
            out.push((b << 4) | (c >> 2));
            if d < 64 {
                out.push((c << 6) | d);
            }
        }
    }
    Ok(out)
}
