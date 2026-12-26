// SPDX-License-Identifier: GPL-2.0-only
//! One attached scan with its placement, display settings, and crops.

use super::{
    samples::Samples,
    space::{IDENTITY, Placement},
};
use oblikovati_api::types::{
    POINT_CLOUD_DISPLAY_MODE_DEFAULT, POINT_CLOUD_DISPLAY_MODE_INTENSITY,
    POINT_CLOUD_DISPLAY_MODE_RGB, PointCloudDisplayMode,
};
use std::{fmt, sync::Arc};

/// The view stays fluent with this number of points; a larger cloud shows an even selection.
const DRAWN_LIMIT: usize = 3_000_000;
/// The color of a point without its own color.
const NEUTRAL: [u8; 3] = [184; 3];
/// The darkest gray, so that a point with a low intensity stays visible on a dark background.
const DARKEST: f32 = 40.;

/// The content of a scan file. The copies of the document for undo share it.
pub(super) struct Scan {
    pub(super) source: String,
    pub(super) bytes: Vec<u8>,
    pub(super) samples: Samples,
    /// Why the saved content gives no points.
    pub(super) issue: Option<String>,
}

impl fmt::Debug for Scan {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let points = self.samples.positions.len();
        write!(out, "Scan({:?}, {points} points)", self.source)
    }
}

/// A box in model space. A cloud shows the points in at least one of its active crops.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Crop {
    pub(super) name: String,
    pub(super) active: bool,
    pub(super) min: [f64; 3],
    pub(super) max: [f64; 3],
}

#[derive(Clone, Debug)]
pub(super) struct PointCloud {
    pub(super) name: String,
    pub(super) visible: bool,
    pub(super) mode: PointCloudDisplayMode,
    pub(super) placement: Placement,
    /// The largest number of points to show; zero is no limit of the user.
    pub(super) budget: usize,
    pub(super) crops: Vec<Crop>,
    pub(super) scan: Arc<Scan>,
    /// The number of points in the active crops.
    kept: usize,
}

/// A point that a view line hits: its number in the scan, its place, and the distance on the line.
pub(super) type CloudHit = (usize, [f64; 3], f64);

impl PointCloud {
    pub(super) fn new(name: String, scan: Scan) -> Self {
        Self {
            name,
            visible: true,
            mode: POINT_CLOUD_DISPLAY_MODE_RGB,
            placement: Placement {
                scale: 1.,
                cells: IDENTITY,
            },
            budget: 0,
            crops: Vec::new(),
            kept: scan.samples.positions.len(),
            scan: Arc::new(scan),
        }
    }

    pub(super) fn issue(&self) -> Option<String> {
        self.scan.issue.clone()
    }

    pub(super) fn set_mode(&mut self, mode: PointCloudDisplayMode) -> Result<(), String> {
        let known = [
            POINT_CLOUD_DISPLAY_MODE_DEFAULT,
            POINT_CLOUD_DISPLAY_MODE_RGB,
            POINT_CLOUD_DISPLAY_MODE_INTENSITY,
        ];
        if !known.contains(&mode) {
            return Err(format!(
                "display mode {:?}: expected default, rgb, or intensity",
                mode.0
            ));
        }
        self.mode = mode;
        Ok(())
    }

    pub(super) fn set_scale(&mut self, scale: f64) -> Result<(), String> {
        if !scale.is_normal() || scale < 0. {
            return Err(format!("scale {scale}: expected a number larger than zero"));
        }
        self.placement.scale = scale;
        Ok(())
    }

    pub(super) fn set_cells(&mut self, cells: [f64; 16]) -> Result<(), String> {
        let finite = cells.iter().all(|cell| cell.is_finite());
        if !finite || cells[12..] != IDENTITY[12..] {
            return Err(format!(
                "transform {cells:?}: expected 16 finite numbers in row order with the last row 0 0 0 1"
            ));
        }
        self.placement.cells = cells;
        Ok(())
    }

    /// Add a box between two opposite corners, with the first free name.
    pub(super) fn add_crop(&mut self, a: [f64; 3], b: [f64; 3]) -> Result<Crop, String> {
        if !a.iter().chain(&b).all(|cell| cell.is_finite()) {
            return Err(format!("crop from {a:?} to {b:?}: expected finite numbers"));
        }
        let crop = Crop {
            name: free_name("Crop", |name| {
                self.crops.iter().any(|crop| crop.name == name)
            }),
            active: true,
            min: std::array::from_fn(|axis| a[axis].min(b[axis])),
            max: std::array::from_fn(|axis| a[axis].max(b[axis])),
        };
        self.crops.push(crop.clone());
        Ok(crop)
    }

    /// Count the points again after a change of the placement or of the crops.
    pub(super) fn recount(&mut self) {
        self.kept = match self.crops.iter().any(|crop| crop.active) {
            true => self.cropped().count(),
            false => self.scan.samples.positions.len(),
        };
    }

    pub(super) fn displayed_count(&self) -> usize {
        let limit = match self.budget {
            0 => DRAWN_LIMIT,
            budget => budget.min(DRAWN_LIMIT),
        };
        self.kept.min(limit)
    }

    /// The number in the scan and the place in the model of each point in the active crops.
    pub(super) fn cropped(&self) -> impl Iterator<Item = (usize, [f64; 3])> + '_ {
        let crops: Vec<&Crop> = self.crops.iter().filter(|crop| crop.active).collect();
        let positions = self.scan.samples.positions.iter().enumerate();
        let placed = positions.map(|(index, at)| (index, self.placement.to_model(*at)));
        placed.filter(move |(_, at)| crops.is_empty() || crops.iter().any(|crop| crop.has(*at)))
    }

    /// The points that the view shows, evenly selected from the cropped points.
    pub(super) fn displayed(&self) -> impl Iterator<Item = (usize, [f64; 3])> + '_ {
        let (kept, shown) = (self.kept.max(1) as u64, self.displayed_count() as u64);
        let ranked = (0_u64..).zip(self.cropped());
        let chosen =
            ranked.filter(move |(rank, _)| rank * shown / kept != (rank + 1) * shown / kept);
        chosen.map(|(_, point)| point)
    }

    /// The sRGB color of each point for the display mode.
    pub(super) fn color(&self) -> impl Fn(usize) -> [u8; 3] + '_ {
        let samples = &self.scan.samples;
        let colored = self.mode == POINT_CLOUD_DISPLAY_MODE_RGB;
        let range = match self.mode == POINT_CLOUD_DISPLAY_MODE_INTENSITY {
            true => samples.intensity_range(),
            false => None,
        };
        move |index| {
            let own = samples.colors.get(index).copied().flatten();
            let level = samples.intensities.get(index).copied().flatten();
            let gray = range.zip(level).map(|(range, level)| gray(range, level));
            own.filter(|_| colored).or(gray).unwrap_or(NEUTRAL)
        }
    }

    /// The first shown point near the line `[origin, direction]` in a visible span. The radius
    /// around the line at distance `t` is `aperture[0] + aperture[1] * t`.
    pub(super) fn hit(
        &self,
        [origin, direction]: [[f64; 3]; 2],
        spans: &[([f64; 2], bool)],
        aperture: [f64; 2],
    ) -> Option<CloudHit> {
        use crate::vec3::{dot, norm, scale, sub};
        let square = dot(direction, direction);
        let near = self.displayed().filter_map(|(index, at)| {
            let offset = sub(at, origin);
            let distance = dot(offset, direction) / square;
            let gap = norm(sub(offset, scale(direction, distance)));
            let mut spans = spans.iter();
            let seen = spans.any(|([enter, leave], _)| (*enter..=*leave).contains(&distance));
            (seen && gap <= aperture[0] + aperture[1] * distance).then_some((index, at, distance))
        });
        near.min_by(|a, b| a.2.total_cmp(&b.2))
    }
}

impl Crop {
    fn has(&self, at: [f64; 3]) -> bool {
        (0..3).all(|axis| (self.min[axis]..=self.max[axis]).contains(&at[axis]))
    }
}

fn gray([low, high]: [f32; 2], level: f32) -> [u8; 3] {
    let part = (level - low) / (high - low);
    [(DARKEST + part * (255. - DARKEST)).round() as u8; 3]
}

/// `prefix` with the smallest number that is not in use.
pub(super) fn free_name(prefix: &str, taken: impl Fn(&str) -> bool) -> String {
    let mut names = (1_u64..).map(|number| format!("{prefix}{number}"));
    names.find(|name| !taken(name)).unwrap_or_default()
}
