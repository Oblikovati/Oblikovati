// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::MemoryDocumentFiles;

#[test]
fn a_large_picture_becomes_smaller_and_keeps_its_alpha() {
    let mut bytes = std::io::Cursor::new(Vec::new());
    let pixels = image::RgbaImage::from_pixel(8, 4, image::Rgba([9, 8, 7, 0]));
    pixels
        .write_to(&mut bytes, image::ImageFormat::Png)
        .unwrap();
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    ws.write_export_file("/p.png", bytes.get_ref()).unwrap();
    let mut read = |side| ws.picture_pixels(Path::new("/p.png"), side).unwrap();
    let (whole, extents) = read(8);
    assert_eq!((whole.len(), extents), (32, [[8, 4]; 2]));
    assert_eq!(whole[0], [9, 8, 7, 0]);
    assert_eq!(read(4).1, [[4, 2], [8, 4]]);
}
