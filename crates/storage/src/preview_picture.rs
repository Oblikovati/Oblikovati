// SPDX-License-Identifier: GPL-2.0-only
//! Bounded, streaming `previewPicture` codec supporting v2/v3 `rgb:` and HiDPI `png:` payloads (ADR-0028, #4288).

use crate::{binary_text::decode_base64, raw_package::PackageCodecError};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_yaml_ng::Value;
use std::{
    fs::File,
    io::{BufRead, BufReader, Cursor},
    path::Path,
};

const SECTION: &str = "previewPicture";
const WIDTH: &str = "width";
const HEIGHT: &str = "height";
const RGB: &str = "rgb";
const PNG: &str = "png";
const BYTES_PER_RGB: usize = 3;

/// Maximum permitted preview width or height in pixels (ADR-0028).
pub const MAX_PREVIEW_DIM: u32 = 2048;

/// Maximum permitted byte length of an encoded `previewPicture:` YAML section.
pub const MAX_PREVIEW_SECTION_BYTES: usize = 8 * 1024 * 1024;

/// Decoded preview thumbnail in reading order, three RGB8 bytes per pixel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedPicture {
    pub extent: [u32; 2],
    pub rgb: Vec<[u8; 3]>,
}

/// Stream a native Oblikovati YAML document and extract `previewPicture` in `O(1)` memory.
pub fn extract_preview_picture_reader<R: BufRead>(
    mut reader: R,
) -> Result<Option<SavedPicture>, PackageCodecError> {
    let Some(block) = scan_preview_section(&mut reader)? else {
        return Ok(None);
    };
    let parsed: Value = serde_yaml_ng::from_str(&block)
        .map_err(|err| PackageCodecError(format!("{SECTION}: malformed YAML: {err}")))?;
    let section = parsed
        .get(SECTION)
        .ok_or_else(|| PackageCodecError(format!("{SECTION}: expected mapping root")))?;
    decode_preview_section(section).map(Some)
}

/// Stream a closed file's preview picture without parsing CAD geometry; returns `None` if absent/unreadable.
pub fn preview_picture_of_file(path: &Path) -> Option<SavedPicture> {
    let file = File::open(path).ok()?;
    extract_preview_picture_reader(BufReader::new(file))
        .ok()
        .flatten()
}

/// Decode a parsed `previewPicture` YAML mapping (`rgb:` or `png:`) with checked ADR-0028 bounds.
pub fn decode_preview_section(section: &Value) -> Result<SavedPicture, PackageCodecError> {
    let extent = parse_checked_extent(section)?;
    if let Some(png_text) = section.get(PNG).and_then(Value::as_str) {
        return decode_png_payload(extent, png_text);
    }
    if let Some(rgb_text) = section.get(RGB).and_then(Value::as_str) {
        return decode_rgb_payload(extent, rgb_text);
    }
    Err(PackageCodecError(format!(
        "{SECTION} {section:?}: expected {WIDTH}, {HEIGHT}, and base64 {RGB} or {PNG}"
    )))
}

/// Encode `picture` as a `previewPicture` YAML mapping (uses compact PNG for HiDPI `>= 128px`).
pub fn encode_preview_section(picture: &SavedPicture) -> Value {
    if picture.extent[0].max(picture.extent[1]) >= 128
        && let Ok(val) = encode_preview_section_png(picture)
    {
        return val;
    }
    encode_preview_section_rgb(picture)
}

/// Encode `picture` as a legacy `v2`/`v3` raw Base64 `rgb:` YAML mapping.
pub fn encode_preview_section_rgb(picture: &SavedPicture) -> Value {
    let bytes: Vec<u8> = picture.rgb.iter().flatten().copied().collect();
    let mut section = serde_yaml_ng::Mapping::new();
    section.insert(WIDTH.into(), picture.extent[0].into());
    section.insert(HEIGHT.into(), picture.extent[1].into());
    section.insert(RGB.into(), STANDARD.encode(bytes).into());
    Value::Mapping(section)
}

/// Encode `picture` as a compact Base64 `png:` YAML mapping for HiDPI thumbnails.
pub fn encode_preview_section_png(picture: &SavedPicture) -> Result<Value, PackageCodecError> {
    validate_extent(picture.extent)?;
    let expected = checked_rgb_len(picture.extent)?;
    let bytes: Vec<u8> = picture.rgb.iter().flatten().copied().collect();
    if bytes.len() != expected {
        return Err(PackageCodecError(format!(
            "{SECTION} {:?}: got {} RGB bytes, expected {expected}",
            picture.extent,
            bytes.len()
        )));
    }
    let mut encoded = Vec::new();
    write_rgb_png(picture.extent, &bytes, &mut encoded)?;
    let mut section = serde_yaml_ng::Mapping::new();
    section.insert(WIDTH.into(), picture.extent[0].into());
    section.insert(HEIGHT.into(), picture.extent[1].into());
    section.insert(PNG.into(), STANDARD.encode(encoded).into());
    Ok(Value::Mapping(section))
}

fn scan_preview_section<R: BufRead>(reader: &mut R) -> Result<Option<String>, PackageCodecError> {
    let mut line = String::new();
    let mut capturing = false;
    let mut out = String::new();
    loop {
        line.clear();
        let n = reader
            .read_line(&mut line)
            .map_err(|err| PackageCodecError(format!("{SECTION}: stream read error: {err}")))?;
        if n == 0 {
            break;
        }
        if !process_stream_line(&line, &mut capturing, &mut out)? {
            break;
        }
    }
    Ok(if out.is_empty() { None } else { Some(out) })
}

fn process_stream_line(
    line: &str,
    capturing: &mut bool,
    out: &mut String,
) -> Result<bool, PackageCodecError> {
    if !*capturing {
        if line.starts_with("previewPicture:") {
            *capturing = true;
            append_bounded(out, line)?;
        }
        return Ok(true);
    }
    if is_next_top_level_key(line) {
        return Ok(false);
    }
    append_bounded(out, line)?;
    Ok(true)
}

fn is_next_top_level_key(line: &str) -> bool {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return false;
    }
    !line.starts_with(' ') && !line.starts_with('\t')
}

fn append_bounded(out: &mut String, line: &str) -> Result<(), PackageCodecError> {
    if out.len().saturating_add(line.len()) > MAX_PREVIEW_SECTION_BYTES {
        return Err(PackageCodecError(format!(
            "{SECTION}: section exceeds {MAX_PREVIEW_SECTION_BYTES} byte limit"
        )));
    }
    out.push_str(line);
    Ok(())
}

fn parse_checked_extent(section: &Value) -> Result<[u32; 2], PackageCodecError> {
    let side = |name: &str| {
        section
            .get(name)
            .and_then(Value::as_u64)
            .and_then(|v| u32::try_from(v).ok())
    };
    let Some(w) = side(WIDTH) else {
        return Err(PackageCodecError(format!(
            "{SECTION}: missing or non-u32 {WIDTH}"
        )));
    };
    let Some(h) = side(HEIGHT) else {
        return Err(PackageCodecError(format!(
            "{SECTION}: missing or non-u32 {HEIGHT}"
        )));
    };
    validate_extent([w, h])?;
    Ok([w, h])
}

fn validate_extent(extent: [u32; 2]) -> Result<(), PackageCodecError> {
    let [w, h] = extent;
    if w == 0 || h == 0 || w > MAX_PREVIEW_DIM || h > MAX_PREVIEW_DIM {
        return Err(PackageCodecError(format!(
            "{SECTION} extent [{w}, {h}]: expected dimensions in 1..={MAX_PREVIEW_DIM}"
        )));
    }
    Ok(())
}

fn checked_rgb_len(extent: [u32; 2]) -> Result<usize, PackageCodecError> {
    let pixels = usize::try_from(extent[0])
        .ok()
        .and_then(|w| {
            usize::try_from(extent[1])
                .ok()
                .and_then(|h| w.checked_mul(h))
        })
        .and_then(|px| px.checked_mul(BYTES_PER_RGB));
    pixels.ok_or_else(|| {
        PackageCodecError(format!(
            "{SECTION} extent {extent:?}: pixel byte length overflowed"
        ))
    })
}

fn decode_rgb_payload(extent: [u32; 2], text: &str) -> Result<SavedPicture, PackageCodecError> {
    let expected = checked_rgb_len(extent)?;
    let bytes = decode_base64(SECTION, text)?;
    if bytes.len() != expected {
        return Err(PackageCodecError(format!(
            "{SECTION} {extent:?} with {} bytes: expected {expected} bytes",
            bytes.len()
        )));
    }
    let rgb = bytes.as_chunks::<BYTES_PER_RGB>().0.to_vec();
    Ok(SavedPicture { extent, rgb })
}

fn decode_png_payload(extent: [u32; 2], text: &str) -> Result<SavedPicture, PackageCodecError> {
    let raw_png = decode_base64(SECTION, text)?;
    let mut reader = open_png_reader(raw_png, extent)?;
    let buf_size = checked_png_buf_size(&reader)?;
    let mut buf = vec![0u8; buf_size];
    let frame = reader
        .next_frame(&mut buf)
        .map_err(|err| PackageCodecError(format!("{SECTION} png decode: {err}")))?;
    let rgb = convert_png_frame_to_rgb(&buf[..frame.buffer_size()], frame.color_type)?;
    Ok(SavedPicture { extent, rgb })
}

fn open_png_reader(
    raw_png: Vec<u8>,
    extent: [u32; 2],
) -> Result<png::Reader<Cursor<Vec<u8>>>, PackageCodecError> {
    let mut decoder = png::Decoder::new(Cursor::new(raw_png));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let reader = decoder
        .read_info()
        .map_err(|err| PackageCodecError(format!("{SECTION} png header: {err}")))?;
    let info = reader.info();
    if info.width != extent[0] || info.height != extent[1] {
        return Err(PackageCodecError(format!(
            "{SECTION} png header [{}x{}]: expected declared extent {extent:?}",
            info.width, info.height
        )));
    }
    Ok(reader)
}

fn checked_png_buf_size(reader: &png::Reader<Cursor<Vec<u8>>>) -> Result<usize, PackageCodecError> {
    let buf_size = reader
        .output_buffer_size()
        .ok_or_else(|| PackageCodecError(format!("{SECTION} png: output size overflow")))?;
    if buf_size > MAX_PREVIEW_SECTION_BYTES {
        return Err(PackageCodecError(format!(
            "{SECTION} png: decoded size {buf_size} exceeds limit"
        )));
    }
    Ok(buf_size)
}

fn convert_png_frame_to_rgb(
    bytes: &[u8],
    color_type: png::ColorType,
) -> Result<Vec<[u8; 3]>, PackageCodecError> {
    let rgb = match color_type {
        png::ColorType::Rgb => bytes.as_chunks::<3>().0.to_vec(),
        png::ColorType::Rgba => rgba_to_rgb(bytes),
        png::ColorType::Grayscale => bytes.iter().map(|&g| [g, g, g]).collect(),
        png::ColorType::GrayscaleAlpha => gray_alpha_to_rgb(bytes),
        other => {
            return Err(PackageCodecError(format!(
                "{SECTION} png color type {other:?}: unsupported"
            )));
        }
    };
    Ok(rgb)
}

fn rgba_to_rgb(bytes: &[u8]) -> Vec<[u8; 3]> {
    bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| [p[0], p[1], p[2]])
        .collect()
}

fn gray_alpha_to_rgb(bytes: &[u8]) -> Vec<[u8; 3]> {
    bytes.as_chunks::<2>().0.iter().map(|p| [p[0]; 3]).collect()
}

fn write_rgb_png(extent: [u32; 2], rgb: &[u8], out: &mut Vec<u8>) -> Result<(), PackageCodecError> {
    let mut encoder = png::Encoder::new(out, extent[0], extent[1]);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder
        .write_header()
        .map_err(|err| PackageCodecError(format!("{SECTION} png header write: {err}")))?;
    writer
        .write_image_data(rgb)
        .map_err(|err| PackageCodecError(format!("{SECTION} png data write: {err}")))
}
