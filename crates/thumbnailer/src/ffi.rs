// SPDX-License-Identifier: GPL-2.0-only
//! Audited panic-free C ABI for macOS Quick Look `.appex` (`liboblikovati_thumbnailer.a`, #4288).
#![allow(unsafe_code)]

use crate::render::{PixelFormat, render_reader};
use std::{
    ffi::{CStr, c_char},
    fs::File,
    io::BufReader,
    panic::catch_unwind,
    path::Path,
};

/// Return status: thumbnail rendered successfully into `out`.
pub const OBK_THUMB_OK: i32 = 0;
/// Return status: valid document, but no embedded `previewPicture` section exists.
pub const OBK_THUMB_NONE: i32 = 1;
/// Return status: invalid arguments, I/O error, or malformed preview section.
pub const OBK_THUMB_ERR: i32 = -1;

/// Owned premultiplied RGBA8 pixel buffer transferred across the C ABI.
#[repr(C)]
#[derive(Debug)]
pub struct ObkThumbnailBuffer {
    pub width: u32,
    pub height: u32,
    pub data: *mut u8,
    pub len: usize,
}

/// Render a premultiplied RGBA8 thumbnail for `path_utf8` into `out`.
///
/// # Safety
/// `path_utf8` must be a valid NUL-terminated UTF-8 C string and `out` must be a valid writable pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn obk_thumbnail_render_path(
    path_utf8: *const c_char,
    max_size: u32,
    out: *mut ObkThumbnailBuffer,
) -> i32 {
    if path_utf8.is_null() || out.is_null() {
        return OBK_THUMB_ERR;
    }
    let result = catch_unwind(|| render_path_inner(path_utf8, max_size, out));
    result.unwrap_or(OBK_THUMB_ERR)
}

/// Release a buffer allocated by `obk_thumbnail_render_path`.
///
/// # Safety
/// `buf` must have been produced by `obk_thumbnail_render_path` and not previously freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn obk_thumbnail_free(buf: ObkThumbnailBuffer) {
    if buf.data.is_null() || buf.len == 0 {
        return;
    }
    let _ = catch_unwind(|| {
        // SAFETY: `data` and `len` come directly from `Vec::into_boxed_slice` + `Box::into_raw`.
        let slice = std::ptr::slice_from_raw_parts_mut(buf.data, buf.len);
        let _ = unsafe { Box::from_raw(slice) };
    });
}

fn render_path_inner(path_utf8: *const c_char, max_size: u32, out: *mut ObkThumbnailBuffer) -> i32 {
    // SAFETY: Caller guarantees `path_utf8` is a valid NUL-terminated C string.
    let Ok(path_str) = unsafe { CStr::from_ptr(path_utf8) }.to_str() else {
        return OBK_THUMB_ERR;
    };
    let Ok(file) = File::open(Path::new(path_str)) else {
        return OBK_THUMB_ERR;
    };
    let Ok(maybe) = render_reader(
        BufReader::new(file),
        max_size,
        PixelFormat::PremultipliedRgba8,
    ) else {
        return OBK_THUMB_ERR;
    };
    let Some(thumb) = maybe else {
        return OBK_THUMB_NONE;
    };
    let boxed: Box<[u8]> = thumb.pixels.into_boxed_slice();
    let len = boxed.len();
    let data = Box::into_raw(boxed) as *mut u8;
    // SAFETY: Caller guarantees `out` is a valid writable `ObkThumbnailBuffer` pointer.
    unsafe {
        *out = ObkThumbnailBuffer {
            width: thumb.width,
            height: thumb.height,
            data,
            len,
        };
    }
    OBK_THUMB_OK
}
