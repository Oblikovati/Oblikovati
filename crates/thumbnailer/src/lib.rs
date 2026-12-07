// SPDX-License-Identifier: GPL-2.0-only
#![cfg_attr(test, allow(unused_crate_dependencies))]
//! Cross-platform OS file-manager thumbnail provider for Oblikovati YAML documents (`#4288`).
//!
//! ```
//! use oblikovati_thumbnailer::{PixelFormat, scale_picture};
//! use oblikovati_storage::SavedPicture;
//! let pic = SavedPicture { extent: [4, 2], rgb: vec![[10, 20, 30]; 8] };
//! let thumb = scale_picture(&pic, 2, PixelFormat::StraightRgba8).unwrap();
//! assert_eq!((thumb.width, thumb.height), (2, 1));
//! ```

pub mod cli;
pub mod ffi;
pub mod render;
#[cfg(windows)]
pub mod windows_com;

pub use cli::{CliArgs, parse_cli_args, run_cli};
pub use ffi::{
    OBK_THUMB_ERR, OBK_THUMB_NONE, OBK_THUMB_OK, ObkThumbnailBuffer, obk_thumbnail_free,
    obk_thumbnail_render_path,
};
pub use render::{
    PixelFormat, RenderedThumbnail, ThumbnailError, encode_rgba_png, render_file_to_png,
    render_reader, scale_picture,
};
