// SPDX-License-Identifier: GPL-2.0-only

//! The continuity that two items have, as a request reads it (#4405).

use super::curve_continuity::Joint;
use crate::{
    features::wire_continuity::shared::{EdgeStation, SharedEdge},
    surfacing::tool_contract::ClassAContinuityTolerances,
};

const LEVELS: usize = 3;

/// The result of a check of two items.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ContinuityVerdict {
    /// The highest continuity that the items have; `None` when they do not meet.
    pub(crate) reached: Option<usize>,
    /// The first difference that is too large for the wanted continuity.
    pub(crate) miss: Option<String>,
    /// The place of the largest difference, in cm.
    pub(crate) at: [f64; 3],
}

fn reached(passes: impl Fn(usize) -> bool) -> Option<usize> {
    (0..LEVELS).take_while(|level| passes(*level)).last()
}

/// Two surfaces along one edge, which must have the continuity `level`.
pub(super) fn edge_verdict(
    edge: &SharedEdge,
    level: usize,
    limits: ClassAContinuityTolerances,
) -> ContinuityVerdict {
    let worst = edge.worst();
    let reached = reached(|level| worst.miss_with(level, limits).is_none());
    let first_missed = reached.map_or(0, |reached| reached + 1);
    ContinuityVerdict {
        reached,
        miss: worst.miss_with(level, limits),
        at: place_of_largest(edge, first_missed.min(level)),
    }
}

/// The first one of equal differences counts.
fn place_of_largest(edge: &SharedEdge, level: usize) -> [f64; 3] {
    let size = |it: &EdgeStation| [it.gap_mm, it.angle_deg, it.curvature_ratio][level];
    let stations = edge.stations.iter().rev();
    let largest = stations.max_by(|a, b| size(a).total_cmp(&size(b)));
    largest.map_or(edge.worst().at, |station| station.at)
}

/// Two curves at their joint, which must have the continuity `level`.
pub(super) fn joint_verdict(
    joint: &Joint,
    level: usize,
    limits: ClassAContinuityTolerances,
) -> ContinuityVerdict {
    let misses = joint.misses(limits);
    ContinuityVerdict {
        reached: reached(|level| misses[level].is_none()),
        miss: misses[..=level].iter().flatten().next().cloned(),
        at: joint.0[0].at,
    }
}
