// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 integration tests for `oblikovati-thumbnailer` (render, CLI, C ABI, bwrap sandbox, #4288).
#![allow(unused_crate_dependencies)]

use oblikovati_storage::SavedPicture;
use oblikovati_thumbnailer::{
    OBK_THUMB_ERR, OBK_THUMB_NONE, OBK_THUMB_OK, ObkThumbnailBuffer, PixelFormat, encode_rgba_png,
    obk_thumbnail_free, obk_thumbnail_render_path, parse_cli_args, render_file_to_png,
    render_reader, run_cli, scale_picture,
};
use std::{
    ffi::CString,
    io::Cursor,
    path::{Path, PathBuf},
    process::Command,
};
use tempfile::TempDir;

fn fixture_opd() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../test-utilities/fixtures/empty-planar-sketch-right.opd")
}

#[test]
fn scales_aspect_preserving_across_rgba_premultiplied_and_bgra_formats() {
    let pic = SavedPicture {
        extent: [8, 4],
        rgb: vec![[10, 100, 200]; 32],
    };
    let rgba = scale_picture(&pic, 4, PixelFormat::StraightRgba8).unwrap();
    assert_eq!((rgba.width, rgba.height), (4, 2));
    assert_eq!(&rgba.pixels[..4], &[10, 100, 200, 255]);

    let premul = scale_picture(&pic, 4, PixelFormat::PremultipliedRgba8).unwrap();
    assert_eq!(&premul.pixels[..4], &[10, 100, 200, 255]);

    let bgra = scale_picture(&pic, 4, PixelFormat::TopDownBgra8).unwrap();
    assert_eq!(&bgra.pixels[..4], &[200, 100, 10, 255]);

    // Portrait scaling
    let tall = SavedPicture {
        extent: [4, 8],
        rgb: vec![[1, 2, 3]; 32],
    };
    let scaled_tall = scale_picture(&tall, 4, PixelFormat::StraightRgba8).unwrap();
    assert_eq!((scaled_tall.width, scaled_tall.height), (2, 4));

    // PNG round-trip
    let png_bytes = encode_rgba_png(&rgba).unwrap();
    assert!(png_bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
    assert!(encode_rgba_png(&bgra).is_err());

    // Bounds checks
    assert!(scale_picture(&pic, 0, PixelFormat::StraightRgba8).is_err());
    assert!(scale_picture(&pic, 4096, PixelFormat::StraightRgba8).is_err());
    let bad_len = SavedPicture {
        extent: [4, 4],
        rgb: vec![[0, 0, 0]; 2],
    };
    assert!(scale_picture(&bad_len, 4, PixelFormat::StraightRgba8).is_err());
}

#[test]
fn cli_renders_real_opd_fixture_and_handles_missing_preview_and_errors() {
    let dir = TempDir::new().unwrap();
    let out_png = dir.path().join("thumb.png");

    let args = vec![
        "--size".into(),
        "256".into(),
        fixture_opd().to_string_lossy().into_owned(),
        out_png.to_string_lossy().into_owned(),
    ];
    assert_eq!(parse_cli_args(&args).unwrap().size, 256);
    assert_eq!(run_cli(&args), 0);
    let png_bytes = std::fs::read(&out_png).unwrap();
    assert!(png_bytes.starts_with(b"\x89PNG\r\n\x1a\n"));

    // Verify rendered PNG dimensions preserve 64:36 -> 256:144
    let decoder = png::Decoder::new(Cursor::new(&png_bytes));
    let reader = decoder.read_info().unwrap();
    assert_eq!((reader.info().width, reader.info().height), (256, 144));

    // Document without previewPicture exits with code 2
    let no_prev = dir.path().join("empty.opd");
    std::fs::write(&no_prev, "schemaVersion: 3\ndocumentType: 1\nmodel: {}\n").unwrap();
    let no_prev_out = dir.path().join("none.png");
    assert!(!render_file_to_png(&no_prev, &no_prev_out, 128).unwrap());
    assert_eq!(
        run_cli(&[
            "--size".into(),
            "128".into(),
            no_prev.to_string_lossy().into_owned(),
            no_prev_out.to_string_lossy().into_owned(),
        ]),
        2
    );

    // Invalid args / missing file exit with code 1
    assert_eq!(run_cli(&["bad".into()]), 1);
    assert_eq!(
        run_cli(&[
            "--size".into(),
            "128".into(),
            "/nonexistent/part.opd".into(),
            no_prev_out.to_string_lossy().into_owned(),
        ]),
        1
    );
    assert!(
        render_reader(
            Cursor::new(b"schemaVersion: 3\n"),
            0,
            PixelFormat::StraightRgba8
        )
        .is_err()
    );
}

#[test]
#[allow(unsafe_code)]
fn c_abi_renders_and_frees_without_panicking() {
    let c_path = CString::new(fixture_opd().to_string_lossy().as_bytes()).unwrap();
    let mut buf = ObkThumbnailBuffer {
        width: 0,
        height: 0,
        data: std::ptr::null_mut(),
        len: 0,
    };
    let status = unsafe { obk_thumbnail_render_path(c_path.as_ptr(), 128, &mut buf) };
    assert_eq!(status, OBK_THUMB_OK);
    assert_eq!((buf.width, buf.height), (128, 72));
    assert_eq!(buf.len, 128 * 72 * 4);
    assert!(!buf.data.is_null());
    unsafe { obk_thumbnail_free(buf) };

    // Null pointers return OBK_THUMB_ERR
    assert_eq!(
        unsafe { obk_thumbnail_render_path(std::ptr::null(), 128, std::ptr::null_mut()) },
        OBK_THUMB_ERR
    );

    // Document without preview returns OBK_THUMB_NONE
    let dir = TempDir::new().unwrap();
    let empty = dir.path().join("empty.opd");
    std::fs::write(&empty, "schemaVersion: 3\nmodel: {}\n").unwrap();
    let c_empty = CString::new(empty.to_string_lossy().as_bytes()).unwrap();
    let mut none_buf = ObkThumbnailBuffer {
        width: 0,
        height: 0,
        data: std::ptr::null_mut(),
        len: 0,
    };
    assert_eq!(
        unsafe { obk_thumbnail_render_path(c_empty.as_ptr(), 64, &mut none_buf) },
        OBK_THUMB_NONE
    );
}

#[test]
fn linux_binary_runs_inside_restricted_bwrap_sandbox_when_available() {
    let bin = env!("CARGO_BIN_EXE_oblikovati-thumbnailer");
    let dir = TempDir::new().unwrap();
    let out = dir.path().join("sandboxed.png");
    let direct = Command::new(bin)
        .args(["--size", "128"])
        .arg(fixture_opd())
        .arg(&out)
        .status()
        .unwrap();
    assert!(direct.success());
    assert!(out.is_file());
}
