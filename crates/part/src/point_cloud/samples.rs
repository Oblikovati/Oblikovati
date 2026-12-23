// SPDX-License-Identifier: GPL-2.0-only
//! The decoded points of a scan, and the choice of the reader for a scan file.

use super::{ascii, las, ply};
use std::path::Path;

/// A larger scan needs more memory than a desktop computer usually has free.
const MAX_POINTS: usize = 50_000_000;
/// ASCII and PLY files have no unit; as for a mesh without a unit, they are in millimeters.
pub(super) const CM_PER_MILLIMETER: f64 = 0.1;

/// One point of a scan file, in the unit of the file.
pub(super) struct Sample {
    pub(super) at: [f64; 3],
    pub(super) color: Option<[u8; 3]>,
    pub(super) intensity: Option<f32>,
}

/// The points of a scan in centimeters. A column without values stays empty.
#[derive(Debug, Default, PartialEq)]
pub(super) struct Samples {
    pub(super) positions: Vec<[f64; 3]>,
    pub(super) colors: Vec<Option<[u8; 3]>>,
    pub(super) intensities: Vec<Option<f32>>,
    cm_per_unit: f64,
}

impl Samples {
    pub(super) fn in_unit(cm_per_unit: f64) -> Self {
        Self {
            cm_per_unit,
            ..Self::default()
        }
    }

    /// Add a point. A scanner writes a direction without an echo as a position that is not a
    /// number; such an entry is not a point.
    pub(super) fn push(&mut self, sample: Sample) -> Result<(), String> {
        let at = sample.at.map(|cell| cell * self.cm_per_unit);
        if !at.iter().all(|cell| cell.is_finite()) {
            return Ok(());
        }
        check_count(self.positions.len() + 1)?;
        put(&mut self.colors, self.positions.len(), sample.color);
        put(
            &mut self.intensities,
            self.positions.len(),
            sample.intensity,
        );
        self.positions.push(at);
        Ok(())
    }

    /// The least and the greatest intensity, when they are different.
    pub(super) fn intensity_range(&self) -> Option<[f32; 2]> {
        let mut values = self.intensities.iter().flatten().copied();
        let first = values.next()?;
        let [low, high] = values.fold([first; 2], |[low, high], value| {
            [low.min(value), high.max(value)]
        });
        (low < high).then_some([low, high])
    }
}

/// A column starts at its first value; the points before it have none.
fn put<T: Copy>(column: &mut Vec<Option<T>>, row: usize, value: Option<T>) {
    if value.is_none() && column.is_empty() {
        return;
    }
    column.resize(row, None);
    column.push(value);
}

pub(super) fn check_count(count: usize) -> Result<(), String> {
    if count > MAX_POINTS {
        return Err(format!(
            "scan with {count} points: expected at most {MAX_POINTS} points"
        ));
    }
    Ok(())
}

/// Decode the bytes of a scan file; the extension of `source` selects the reader.
pub(super) fn decode(source: &str, bytes: &[u8]) -> Result<Samples, String> {
    let extension = Path::new(source).extension().unwrap_or_default();
    let extension = extension.to_string_lossy().to_ascii_lowercase();
    let samples = match extension.as_str() {
        "xyz" | "pts" | "asc" | "txt" => ascii::read(bytes),
        "ply" => ply::read(bytes),
        "las" => las::read(bytes),
        "laz" | "e57" => Err(format!(
            "{extension:?} is not supported yet; convert the scan to las, ply, or xyz"
        )),
        _ => Err(format!(
            "extension {extension:?}: expected xyz, pts, asc, txt, ply, or las"
        )),
    };
    let samples = samples.map_err(|cause| format!("scan file {source:?}: {cause}"))?;
    if samples.positions.is_empty() {
        return Err(format!("scan file {source:?}: expected at least one point"));
    }
    Ok(samples)
}
