// SPDX-License-Identifier: GPL-2.0-only
use super::*;
fn capture(
    extent: [u32; 2],
    pixel: impl Fn(u32, u32) -> [u8; 4],
) -> oblikovati_viewport::ViewportCapture {
    let mut rgba = Vec::with_capacity((extent[0] * extent[1] * 4) as usize);
    for y in 0..extent[1] {
        for x in 0..extent[0] {
            rgba.extend_from_slice(&pixel(x, y));
        }
    }
    oblikovati_viewport::ViewportCapture {
        view_id: 0,
        scene_generation: 0,
        camera_generation: 0,
        surface_generation: 0,
        overlay_generation: 0,
        extent,
        rgba,
    }
}
#[test]
fn a_preview_has_a_fixed_hidpi_size_whatever_the_window() {
    assert!(PREVIEW_CELLS[0].max(PREVIEW_CELLS[1]) >= 256);
    for extent in [[64, 36], [256, 144], [1440, 900], [100, 2000]] {
        let image = downsampled_preview(&capture(extent, |_, _| [1, 2, 3, 255]));
        assert_eq!(image.extent, PREVIEW_CELLS);
        assert_eq!(
            image.rgb.len(),
            (PREVIEW_CELLS[0] * PREVIEW_CELLS[1]) as usize
        );
        assert!(image.rgb.iter().all(|cell| *cell == [1, 2, 3]));
    }
}
#[test]
fn cells_read_from_their_own_part_of_the_window() {
    let image = downsampled_preview(&capture([512, 288], |x, y| {
        [(x / 2) as u8, (y / 2) as u8, 0, 255]
    }));
    assert_eq!(image.extent, [256, 144]);
    assert_eq!(image.rgb[0], [0, 0, 0]);
    assert_eq!(image.rgb[255], [255, 0, 0]);
    assert_eq!(image.rgb[256 * 143], [0, 143, 0]);
}
#[test]
fn hidpi_preview_round_trips_through_opd_oad_and_odd_packages() {
    use oblikovati_api::types::{DOCUMENT_ASSEMBLY, DOCUMENT_DRAWING, DOCUMENT_PART};
    use oblikovati_persistence::package::{DocumentPackage, SavedPicture};

    let image = downsampled_preview(&capture([512, 288], |x, y| {
        [(x / 2) as u8, (y / 2) as u8, 96, 255]
    }));
    let saved = SavedPicture {
        extent: image.extent,
        rgb: image.rgb.as_ref().clone(),
    };
    assert!(saved.extent[0].max(saved.extent[1]) >= 256);
    for (kind, name) in [
        (DOCUMENT_PART, "Part1"),
        (DOCUMENT_ASSEMBLY, "Assembly1"),
        (DOCUMENT_DRAWING, "Drawing1"),
    ] {
        let pkg = DocumentPackage::empty(kind, name).with_preview_picture(Some(&saved));
        let decoded = DocumentPackage::decode(&pkg.encode().unwrap()).unwrap();
        let restored = decoded.restore_preview_picture().unwrap().unwrap();
        assert_eq!(restored, saved);
    }
}
