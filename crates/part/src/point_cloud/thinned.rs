// SPDX-License-Identifier: GPL-2.0-only
//! A scan with fewer points, for an import with sampling (#4405).

use super::{
    document::refused,
    samples::{CM_PER_MILLIMETER, Samples, decode},
};
use crate::document::PartDocument;
use oblikovati_api::wire::PointCloudInfo;
use oblikovati_foundation::DomainError;
use std::{fmt::Write, path::Path};

/// The number of points that stay from `count` points.
fn kept_count(count: usize, [percent, most]: [f64; 2]) -> usize {
    let sampled = (count as f64 * percent / 100.0).round().min(most);
    (sampled as usize).clamp(1, count)
}

/// The points `0..count` at equal distances, `kept` of them.
fn even_rows(count: usize, kept: usize) -> impl Iterator<Item = usize> {
    (0..kept).map(move |row| row * count / kept)
}

/// The text of a scan in mm, with the intensity and the color where the scan has both or one.
fn text_of_rows(samples: &Samples, rows: impl Iterator<Item = usize>) -> String {
    let mut text = String::new();
    for row in rows {
        let [x, y, z] = samples.positions[row].map(|at| at / CM_PER_MILLIMETER);
        let _ = write!(text, "{x} {y} {z}");
        if let Some(intensity) = samples.intensities.get(row).copied().flatten() {
            let _ = write!(text, " {intensity}");
        }
        if let Some([r, g, b]) = samples.colors.get(row).copied().flatten() {
            let _ = write!(text, " {r} {g} {b}");
        }
        text.push('\n');
    }
    text
}

impl PartDocument {
    /// Attach `percent` of the points of a scan file, and at most `most` points. The points that
    /// stay are at equal distances in the file. The document keeps only these points.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// let mut part = oblikovati_part::PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let scan = b"0 0 0\n1 0 0\n2 0 0\n3 0 0\n";
    /// let info = part.attach_thinned_cloud("scan.xyz", scan, [50.0, 1e6]).unwrap();
    /// assert_eq!(info.total_point_count, 2);
    /// ```
    pub fn attach_thinned_cloud(
        &mut self,
        source: &str,
        bytes: &[u8],
        [percent, most]: [f64; 2],
    ) -> Result<PointCloudInfo, DomainError> {
        let samples = decode(source, bytes).map_err(refused)?;
        let count = samples.positions.len();
        let kept = kept_count(count, [percent, most]);
        if kept == count {
            return self.attach_point_cloud("", source, bytes.to_vec());
        }
        let text = text_of_rows(&samples, even_rows(count, kept));
        // The kept points are text, thus the name of the source must have the ending of a text.
        let source = Path::new(source).with_extension("xyz");
        self.attach_point_cloud("", &source.to_string_lossy(), text.into_bytes())
    }
}

#[cfg(test)]
#[path = "thinned_tests.rs"]
mod tests;
