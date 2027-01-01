// SPDX-License-Identifier: GPL-2.0-only
//! The places where a deviation or a continuity locator measured, for the table (#4405).

use super::{LocatorOptions, continuity::MM_PER_CM, curve_continuity::Joint};
use crate::{
    features::wire_continuity::shared::{EdgeStation, SharedEdge},
    kernel::body_queries::deviation_range::{Deviation, DeviationRange},
    surfacing::tool_contract::ClassAContinuityTolerances,
};

/// One measured place. `None` is a difference that the locator does not check.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DeviationSample {
    /// The place on the first object and the one on the second object, in cm.
    pub(super) ends: [[f64; 3]; 2],
    /// The gap in cm, the angle in radians, and the difference of the curvature as a part.
    pub(super) differences: [Option<f64>; 3],
}

impl DeviationSample {
    fn of_needle(needle: &Deviation) -> Self {
        Self {
            ends: [needle.at, needle.foot],
            differences: [Some(needle.distance), None, None],
        }
    }

    /// The differences up to the continuity `level` that the locator checks.
    fn of_station(station: &EdgeStation, level: usize) -> Self {
        let found = [
            station.gap_mm / MM_PER_CM,
            station.angle_deg.to_radians(),
            station.curvature_ratio,
        ];
        Self {
            ends: [station.at, station.other],
            differences: [0, 1, 2].map(|at| (at <= level).then_some(found[at])),
        }
    }

    /// Whether the difference of the continuity `level` is too large.
    pub(super) fn fails(&self, level: usize, limits: ClassAContinuityTolerances) -> bool {
        self.differences[level].is_some_and(|found| match level {
            // A plane has a side, thus its deviation can be negative.
            0 => !limits.passes_g0(found.abs() * MM_PER_CM),
            1 => !limits.passes_g1(found.to_degrees()),
            _ => !limits.passes_g2(found),
        })
    }
}

/// The places of the two limits, and then the needles.
pub(super) fn range_samples(found: &DeviationRange) -> Vec<DeviationSample> {
    let limits = [found.least, found.most];
    let places = limits.iter().chain(&found.comb);
    places.map(DeviationSample::of_needle).collect()
}

pub(super) fn needle_samples(needles: &[&Deviation]) -> Vec<DeviationSample> {
    let needles = needles.iter().copied();
    needles.map(DeviationSample::of_needle).collect()
}

pub(super) fn edge_samples(edges: &[SharedEdge], level: usize) -> Vec<DeviationSample> {
    let stations = edges.iter().flat_map(|edge| &edge.stations);
    let samples = stations.map(|it| DeviationSample::of_station(it, level));
    samples.collect()
}

/// A check of an angle does not check the gap.
pub(super) fn angle_samples(stations: &[&EdgeStation]) -> Vec<DeviationSample> {
    let sample = |it: &&EdgeStation| {
        let mut sample = DeviationSample::of_station(it, 1);
        sample.differences[0] = None;
        sample
    };
    stations.iter().map(sample).collect()
}

pub(super) fn joint_sample(joint: &Joint, level: usize) -> DeviationSample {
    DeviationSample {
        ends: joint.0.map(|end| end.at),
        differences: [0, 1, 2].map(|at| (at <= level).then(|| joint.difference(at))),
    }
}

/// The continuities with a place that is not in the tolerances of the locator, such as "G0 fail".
/// `None` when each place passes.
pub(super) fn failed_levels(
    samples: &[DeviationSample],
    options: &LocatorOptions,
) -> Option<String> {
    let limits = options.limits();
    let fails = |level: &usize| samples.iter().any(|it| it.fails(*level, limits));
    let failed = (0..3).filter(fails).map(|level| format!("G{level} fail"));
    let failed: Vec<_> = failed.collect();
    (!failed.is_empty()).then(|| failed.join(", "))
}
