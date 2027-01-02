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
    ptr::NonNull,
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
    let (Some(path_nn), Some(out_nn)) = (NonNull::new(path_utf8.cast_mut()), NonNull::new(out))
    else {
        return OBK_THUMB_ERR;
    };
    // SAFETY: Caller guarantees `path_nn` is a valid NUL-terminated C string.
    let path_cstr = unsafe { CStr::from_ptr(path_nn.as_ptr().cast_const()) };
    let rendered = catch_unwind(|| render_path_inner(path_cstr, max_size));
    // SAFETY: Caller guarantees `out_nn` is a valid aligned writable pointer.
    unsafe { write_render_result(rendered, out_nn) }
}

unsafe fn write_render_result(
    rendered: std::thread::Result<Result<Option<ObkThumbnailBuffer>, ()>>,
    out_nn: NonNull<ObkThumbnailBuffer>,
) -> i32 {
    match rendered {
        Ok(Ok(Some(buf))) => {
            unsafe { out_nn.as_ptr().write(buf) };
            OBK_THUMB_OK
        }
        Ok(Ok(None)) => OBK_THUMB_NONE,
        Ok(Err(())) | Err(_) => OBK_THUMB_ERR,
    }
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

fn render_path_inner(path: &CStr, max_size: u32) -> Result<Option<ObkThumbnailBuffer>, ()> {
    let path_str = path.to_str().map_err(|_| ())?;
    let file = File::open(Path::new(path_str)).map_err(|_| ())?;
    let maybe = render_reader(
        BufReader::new(file),
        max_size,
        PixelFormat::PremultipliedRgba8,
    )
    .map_err(|_| ())?;
    Ok(maybe.map(into_ffi_buffer))
}

fn into_ffi_buffer(thumb: crate::render::RenderedThumbnail) -> ObkThumbnailBuffer {
    let boxed: Box<[u8]> = thumb.pixels.into_boxed_slice();
    let len = boxed.len();
    let data = Box::into_raw(boxed) as *mut u8;
    ObkThumbnailBuffer {
        width: thumb.width,
        height: thumb.height,
        data,
        len,
    }
}
