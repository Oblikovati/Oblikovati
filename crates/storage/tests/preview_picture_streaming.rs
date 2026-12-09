// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 streaming & ADR-0028 safety tests for `oblikovati-storage::preview_picture` (`#4288`).
#![allow(unused_crate_dependencies)]

use oblikovati_storage::{
    MAX_PREVIEW_DIM, SavedPicture, decode_preview_section, encode_preview_section,
    encode_preview_section_png, extract_preview_picture_reader, preview_picture_of_file,
};
use std::io::Cursor;
use tempfile::TempDir;

#[test]
fn streams_rgb_and_png_previews_while_skipping_multi_megabyte_model_sections() {
    // 1. HiDPI PNG preview (>= 256px max-edge uses compact PNG automatically)
    let hidpi = SavedPicture {
        extent: [256, 144],
        rgb: vec![[37, 99, 235]; 256 * 144],
    };
    let section = encode_preview_section(&hidpi);
    assert!(section.get("png").is_some());
    assert_eq!(decode_preview_section(&section).unwrap(), hidpi);

    // Build a document with a 4 MiB trailing `model:` block containing invalid YAML tokens
    let yaml_header = format!(
        "schemaVersion: 3\ndocumentType: 1\npreviewPicture:\n  width: 256\n  height: 144\n  png: {}\nmodel:\n",
        section.get("png").unwrap().as_str().unwrap()
    );
    let mut big_doc = yaml_header;
    let filler = "  hugeLine: \"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\"\n";
    for _ in 0..60_000 {
        big_doc.push_str(filler);
    }
    let extracted = extract_preview_picture_reader(Cursor::new(big_doc.as_bytes()))
        .unwrap()
        .unwrap();
    assert_eq!(extracted, hidpi);

    // 2. Round-trip via real file on disk
    let dir = TempDir::new().unwrap();
    let opd = dir.path().join("part.opd");
    std::fs::write(&opd, big_doc.as_bytes()).unwrap();
    assert_eq!(preview_picture_of_file(&opd).unwrap(), hidpi);

    // 3. Document without previewPicture returns Ok(None)
    let no_preview = "schemaVersion: 3\ndocumentType: 1\nmodel:\n  properties: []\n";
    assert_eq!(
        extract_preview_picture_reader(Cursor::new(no_preview.as_bytes())).unwrap(),
        None
    );
}

#[test]
fn rejects_zero_oversized_mismatched_and_corrupt_previews_without_panicking() {
    let valid_png = encode_preview_section_png(&SavedPicture {
        extent: [4, 4],
        rgb: vec![[10, 20, 30]; 16],
    })
    .unwrap();

    // Dimension mismatch between declared width/height and PNG header
    let mut mismatch = valid_png.clone();
    mismatch["width"] = 8.into();
    assert!(decode_preview_section(&mismatch).is_err());

    // Zero dimension
    let mut zero = valid_png.clone();
    zero["width"] = 0.into();
    assert!(decode_preview_section(&zero).is_err());

    // Oversized dimension (> MAX_PREVIEW_DIM)
    let mut huge = valid_png;
    huge["height"] = (MAX_PREVIEW_DIM + 1).into();
    assert!(decode_preview_section(&huge).is_err());

    // Truncated base64 in stream
    let bad_b64 = "schemaVersion: 3\npreviewPicture:\n  width: 2\n  height: 2\n  rgb: !!!bad!!!\n";
    assert!(extract_preview_picture_reader(Cursor::new(bad_b64.as_bytes())).is_err());

    // Real repo fixture check (empty-planar-sketch-right.opd has 64x36 rgb preview)
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../test-utilities/fixtures/empty-planar-sketch-right.opd");
    let pic = preview_picture_of_file(&fixture).unwrap();
    assert_eq!(pic.extent, [64, 36]);
    assert_eq!(pic.rgb.len(), 64 * 36);
}
