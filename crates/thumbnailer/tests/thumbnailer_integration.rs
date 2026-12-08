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

fn assert_png_dimensions(path: &Path, expected: (u32, u32)) {
    let bytes = std::fs::read(path).unwrap();
    assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
    let reader = png::Decoder::new(Cursor::new(&bytes)).read_info().unwrap();
    assert_eq!((reader.info().width, reader.info().height), expected);
}

#[cfg(target_os = "linux")]
fn run_in_bwrap_sandbox(
    bin: &str,
    input: &Path,
    out_dir: &Path,
) -> std::io::Result<std::process::Output> {
    let mut cmd = Command::new("bwrap");
    cmd.args(["--ro-bind", "/usr", "/usr"]);
    for path in ["/lib", "/lib64", "/lib32", "/etc/ld.so.cache"] {
        cmd.args(["--ro-bind-try", path, path]);
    }
    cmd.args(["--dev", "/dev"])
        .args(["--ro-bind", bin, "/sandbox/oblikovati-thumbnailer"])
        .arg("--ro-bind")
        .arg(input)
        .arg("/sandbox/input.opd")
        .arg("--bind")
        .arg(out_dir)
        .arg("/sandbox/out")
        .args(["--unshare-net", "--die-with-parent"])
        .args([
            "/sandbox/oblikovati-thumbnailer",
            "--size",
            "128",
            "/sandbox/input.opd",
            "/sandbox/out/sandboxed.png",
        ])
        .output()
}

#[cfg(target_os = "linux")]
fn is_userns_permission_block(stderr: &str) -> bool {
    let lower = stderr.to_ascii_lowercase();
    lower.contains("operation not permitted")
        || lower.contains("permission denied")
        || lower.contains("creating new namespace")
        || lower.contains("uid map")
        || lower.contains("eperm")
}

fn run_direct_thumbnailer(bin: &str, input: &Path, out: &Path) {
    let status = Command::new(bin)
        .args(["--size", "128"])
        .arg(input)
        .arg(out)
        .status()
        .unwrap();
    assert!(status.success());
    assert_png_dimensions(out, (128, 72));
}

#[test]
fn linux_binary_runs_inside_restricted_bwrap_sandbox_when_available() {
    let bin = env!("CARGO_BIN_EXE_oblikovati-thumbnailer");
    let dir = TempDir::new().unwrap();
    let out = dir.path().join("sandboxed.png");
    #[cfg(target_os = "linux")]
    match run_in_bwrap_sandbox(bin, &fixture_opd(), dir.path()) {
        Ok(output) if output.status.success() => {
            assert_png_dimensions(&out, (128, 72));
            return;
        }
        Ok(output) => {
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(
                is_userns_permission_block(&stderr),
                "bwrap failed unexpectedly ({:?}): {stderr}",
                output.status
            );
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(err) => panic!("failed to invoke bwrap: {err}"),
    }
    run_direct_thumbnailer(bin, &fixture_opd(), &out);
}

#[test]
fn hidpi_256px_preview_round_trips_through_storage_and_thumbnailer() {
    let dir = TempDir::new().unwrap();
    let rgb: Vec<[u8; 3]> = (0..(256 * 144))
        .map(|i| [(i % 256) as u8, ((i / 256) % 144) as u8, 180])
        .collect();
    let picture = SavedPicture {
        extent: [256, 144],
        rgb,
    };
    let section = oblikovati_storage::encode_preview_section(&picture);
    let png_b64 = section
        .get("png")
        .and_then(|v| v.as_str())
        .expect("HiDPI >= 256px preview must encode as compact png:");
    for (ext, doc_type) in [("opd", 1), ("oad", 2), ("odd", 3)] {
        let doc = dir.path().join(format!("hidpi.{ext}"));
        let yaml = format!(
            "schemaVersion: 3\ndocumentType: {doc_type}\npreviewPicture:\n  width: 256\n  height: 144\n  png: {png_b64}\nmodel: {{}}\n"
        );
        std::fs::write(&doc, yaml).unwrap();
        let restored = oblikovati_storage::preview_picture_of_file(&doc).unwrap();
        assert!(restored.extent[0].max(restored.extent[1]) >= 256);
        assert_eq!(restored, picture);
        let out = dir.path().join(format!("thumb-{ext}.png"));
        assert!(render_file_to_png(&doc, &out, 256).unwrap());
        assert_png_dimensions(&out, (256, 144));
    }
}
