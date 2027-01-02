// SPDX-License-Identifier: GPL-2.0-only
//! Picked closed regions as API results, their sum, and the lines that shade them (#4430).

use super::{SketchKernelService, SolvedSketchProfile, sketch_region::SketchRegionMeasure};
use crate::{
    presentation::{fill_strokes, with_fill},
    sketch::Sketch2D,
};
use oblikovati_api::wire::RegionPropertiesResult;
use oblikovati_command_core::{SketchOverlaySampler, SketchRenderPlane};
use std::sync::Arc;

/// The shade has this number of lines from the bottom to the top of a region.
const SHADE_LINES: u32 = 160;

type Segment = [[f64; 2]; 2];

impl SketchKernelService {
    /// The smallest closed region at `point`, or at most `radius` away from it: its measures, and
    /// its outline as short lines. A region that the kernel cannot build is no region.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchKernelService};
    /// assert_eq!(SketchKernelService::region_at(&Sketch2D::default(), [0.0; 2], 0.1), None);
    /// ```
    pub fn region_at(
        sketch: &Sketch2D,
        point: [f64; 2],
        radius: f64,
    ) -> Option<(RegionPropertiesResult, Vec<Segment>)> {
        let picked = Self::pick_profile_at(sketch, point, radius).ok()??;
        let outline = picked.outline.clone();
        Some((total_of(&[picked])?, outline))
    }

    /// Measure all `regions` as one area; `None` when there is no region.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::SketchKernelService;
    /// assert_eq!(SketchKernelService::total_of_regions(&[]), None);
    /// ```
    pub fn total_of_regions(regions: &[RegionPropertiesResult]) -> Option<RegionPropertiesResult> {
        let regions: Option<Vec<_>> = regions.iter().map(profile_of).collect();
        total_of(&regions?)
    }

    /// The strokes `under` on a shade of the areas that `outline` encloses.
    ///
    /// # Example
    /// `SketchKernelService::shade_regions(strokes, plane, &outline)`
    pub fn shade_regions(
        under: Arc<dyn SketchOverlaySampler>,
        plane: SketchRenderPlane,
        outlines: &[&[Segment]],
    ) -> Arc<dyn SketchOverlaySampler> {
        let lines: Vec<Segment> = outlines.iter().flat_map(|it| shade_of(it)).collect();
        match fill_strokes(plane, &lines) {
            Some(fill) => with_fill(fill, under),
            None => under,
        }
    }
}

fn profile_of(region: &RegionPropertiesResult) -> Option<SolvedSketchProfile> {
    let centroid = region.centroid.as_deref()?.try_into().ok()?;
    let measure = SketchRegionMeasure {
        area: region.area,
        perimeter: region.perimeter,
        centroid,
    };
    Some(SolvedSketchProfile {
        measure,
        inertia: region.moments_of_inertia.as_deref()?.try_into().ok()?,
        outline: Vec::new(),
    })
}

fn total_of(regions: &[SolvedSketchProfile]) -> Option<RegionPropertiesResult> {
    if regions.is_empty() {
        return None;
    }
    let measures = || regions.iter().map(|region| region.measure);
    let (area, centroid) = area_and_center(regions);
    let inertia = inertia_about(centroid, regions);
    let (principal, angle) = principal_axes(inertia);
    let (cos, sin) = (angle.cos(), angle.sin());
    Some(RegionPropertiesResult {
        area,
        perimeter: measures().map(|it| it.perimeter).sum(),
        centroid: Some(centroid.to_vec()),
        moments_of_inertia: Some(inertia.to_vec()),
        principal_moments: Some(principal.to_vec()),
        rotation_angle: angle,
        principal_axes: Some(vec![Some(vec![cos, sin]), Some(vec![-sin, cos])]),
        ..RegionPropertiesResult::default()
    })
}

fn area_and_center(regions: &[SolvedSketchProfile]) -> (f64, [f64; 2]) {
    let measures = || regions.iter().map(|region| region.measure);
    let area: f64 = measures().map(|it| it.area).sum();
    let centroid = [0, 1].map(|axis| {
        let moments = measures().map(|it| it.area * it.centroid[axis]);
        moments.sum::<f64>() / area
    });
    (area, centroid)
}

/// The largest and the smallest second moment, and the angle of the axis of the first one.
fn principal_axes([ixx, iyy, ixy]: [f64; 3]) -> ([f64; 2], f64) {
    let (middle, half) = (f64::midpoint(ixx, iyy), 0.5 * (ixx - iyy));
    let reach = half.hypot(ixy);
    let angle = 0.5 * (-2.0 * ixy).atan2(ixx - iyy);
    ([middle + reach, (middle - reach).max(0.0)], angle)
}

/// Move the second moments of each region from its own centroid to `center`.
fn inertia_about(center: [f64; 2], regions: &[SolvedSketchProfile]) -> [f64; 3] {
    regions.iter().fold([0.0; 3], |[ixx, iyy, ixy], region| {
        let area = region.measure.area;
        let [x, y] = [0, 1].map(|axis| region.measure.centroid[axis] - center[axis]);
        let [own_xx, own_yy, own_xy] = region.inertia;
        [
            ixx + own_xx + area * y * y,
            iyy + own_yy + area * x * x,
            ixy + own_xy + area * x * y,
        ]
    })
}

fn shade_of(outline: &[Segment]) -> Vec<Segment> {
    let heights = outline.iter().flatten().map(|at| at[1]);
    let range = [f64::INFINITY, f64::NEG_INFINITY];
    let [bottom, top] = heights.fold(range, |[low, high], y| [low.min(y), high.max(y)]);
    if top <= bottom {
        return Vec::new();
    }
    let step = (top - bottom) / f64::from(SHADE_LINES);
    let rows = (0..SHADE_LINES).map(|row| bottom + (f64::from(row) + 0.5) * step);
    rows.flat_map(|y| inside_at(outline, y)).collect()
}

/// The parts of the horizontal line at `y` that are in the outline.
fn inside_at(outline: &[Segment], y: f64) -> Vec<Segment> {
    let crossed = outline.iter().filter(|[a, b]| (a[1] > y) != (b[1] > y));
    let at = |[a, b]: &Segment| a[0] + (y - a[1]) * (b[0] - a[0]) / (b[1] - a[1]);
    let mut places: Vec<f64> = crossed.map(at).collect();
    places.sort_by(f64::total_cmp);
    let (pairs, _) = places.as_chunks::<2>();
    pairs.iter().map(|[a, b]| [[*a, y], [*b, y]]).collect()
}

#[cfg(test)]
#[path = "region_totals_tests.rs"]
mod tests;
