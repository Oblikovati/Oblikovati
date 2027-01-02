// SPDX-License-Identifier: GPL-2.0-only
//! The binary SLC file of the version 2.0: a text header, a sampling table, and the contours.

use super::{ExportedMesh, Slice};

/// The specification keeps 256 bytes after the header.
const RESERVED: [u8; 256] = [0; 256];
/// The number of contours that ends the file.
const END: u32 = u32::MAX;

fn put(bytes: &mut Vec<u8>, values: &[f64]) {
    bytes.extend(
        values
            .iter()
            .flat_map(|value| (*value as f32).to_le_bytes()),
    );
}

fn put_count(bytes: &mut Vec<u8>, count: u32) {
    bytes.extend(count.to_le_bytes());
}

fn put_slice(bytes: &mut Vec<u8>, slice: &Slice) {
    put(bytes, &[slice.height_mm]);
    put_count(bytes, slice.contours.len() as u32);
    for contour in &slice.contours {
        // The first point comes again at the end, and a closed contour has no gaps.
        put_count(bytes, contour.len() as u32 + 1);
        put_count(bytes, 0);
        contour
            .iter()
            .chain(contour.first())
            .for_each(|at| put(bytes, at));
    }
}

impl ExportedMesh {
    /// Write the slices as a binary SLC file in mm, and return the number of the slices.
    /// Example: `let (bytes, count) = mesh.contour_file(0.1)?;`.
    pub(crate) fn contour_file(&self, thickness_mm: f64) -> Result<(Vec<u8>, usize), String> {
        let slices = self.slices(thickness_mm)?;
        let (Some(first), Some(last)) = (slices.first(), slices.last()) else {
            return Err(format!(
                "thickness {thickness_mm} mm: expected at most two times the height of the shell"
            ));
        };
        let mut bytes = self.contour_header().into_bytes();
        bytes.extend(b"\r\n\x1a");
        bytes.extend(RESERVED);
        // One sampling range: the first height, the thickness, no line width, one spare value.
        bytes.push(1);
        put(&mut bytes, &[first.height_mm, thickness_mm, 0.0, 0.0]);
        slices.iter().for_each(|slice| put_slice(&mut bytes, slice));
        put(&mut bytes, &[last.height_mm + thickness_mm]);
        put_count(&mut bytes, END);
        Ok((bytes, slices.len()))
    }

    fn contour_header(&self) -> String {
        let extents = [0, 1, 2].map(|axis| {
            let values = self.corners.iter().map(|corner| corner[axis]);
            let least = values.clone().fold(f64::INFINITY, f64::min);
            format!("{least},{}", values.fold(f64::NEG_INFINITY, f64::max))
        });
        let extents = extents.join(" ");
        format!("-SLCVER 2.0 -UNIT MM -TYPE PART -PACKAGE OBLIKOVATI -EXTENTS {extents}")
    }
}
