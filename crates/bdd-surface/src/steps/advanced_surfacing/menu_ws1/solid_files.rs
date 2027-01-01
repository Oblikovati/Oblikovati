// SPDX-License-Identifier: GPL-2.0-only
//! Read the files of a solid again: the triangles of an STL file and the slices of an SLC file
//! (#4405).

use std::collections::BTreeMap;

fn number(bytes: &[u8], at: usize) -> u32 {
    let part = bytes.get(at..at + 4).expect("the file ends too early");
    u32::from_le_bytes(part.try_into().expect("four bytes"))
}

/// The three corners of each triangle of a binary STL file, as the bits of their coordinates.
fn stl_triangles(bytes: &[u8]) -> Vec<[[u32; 3]; 3]> {
    let count = number(bytes, 80) as usize;
    assert_eq!(
        bytes.len(),
        84 + 50 * count,
        "size of an STL file with {count} triangles"
    );
    let corner = |start: usize| [0, 4, 8].map(|part| number(bytes, start + part));
    let triangle = |index: usize| [12, 24, 36].map(|part| corner(84 + 50 * index + part));
    (0..count).map(triangle).collect()
}

/// Each side of a closed mesh has two triangles, which run through it in opposite directions.
///
/// # Example
/// `assert_watertight(&std::fs::read("box.stl").unwrap());`
pub(super) fn assert_watertight(bytes: &[u8]) {
    let triangles = stl_triangles(bytes);
    assert!(
        triangles.len() >= 4,
        "a closed mesh of {} triangles",
        triangles.len()
    );
    let mut directed = BTreeMap::<_, usize>::new();
    for [a, b, c] in &triangles {
        for side in [(a, b), (b, c), (c, a)] {
            *directed.entry(side).or_default() += 1;
        }
    }
    let is_open =
        |((a, b), uses): &(&(_, _), &usize)| **uses != 1 || directed.get(&(*b, *a)) != Some(&1);
    let open = directed.iter().filter(is_open).count();
    assert_eq!(
        open,
        0,
        "open sides of a mesh of {} triangles",
        triangles.len()
    );
}

/// The height in mm and the number of closed contours of each slice of an SLC file.
///
/// # Example
/// `let count = contour_slices(&std::fs::read("box.slc").unwrap()).len();`
pub(super) fn contour_slices(bytes: &[u8]) -> Vec<(f32, usize)> {
    let header = bytes.iter().position(|byte| *byte == 0x1a);
    let header = header.expect("the end mark of the SLC header") + 1;
    let text = String::from_utf8_lossy(&bytes[..header]);
    assert!(
        text.contains("-SLCVER 2.0") && text.contains("-UNIT MM"),
        "SLC header {text:?}"
    );
    // 256 reserved bytes, then the sampling table: its length and four numbers for each range.
    let mut at = header + 256 + 1 + 16 * usize::from(bytes[header + 256]);
    let mut slices = Vec::new();
    loop {
        let (height, contours) = (f32::from_bits(number(bytes, at)), number(bytes, at + 4));
        at += 8;
        if contours == u32::MAX {
            assert_eq!(at, bytes.len(), "bytes after the last slice");
            return slices;
        }
        for _ in 0..contours {
            at = end_of_contour(bytes, at);
        }
        slices.push((height, contours as usize));
    }
}

fn end_of_contour(bytes: &[u8], at: usize) -> usize {
    let points = number(bytes, at) as usize;
    let point = |index: usize| [0, 4].map(|part| number(bytes, at + 8 + 8 * index + part));
    assert!(points >= 4, "a contour of {points} points has no area");
    assert_eq!(point(0), point(points - 1), "the contour is open");
    at + 8 + 8 * points
}
