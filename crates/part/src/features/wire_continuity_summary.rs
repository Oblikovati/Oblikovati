// SPDX-License-Identifier: GPL-2.0-only
//! The worst differences of the samples of `analysis.continuity`, and the continuity that they permit.

use super::RatedSample;
use crate::{surfacing::ClassAContinuityTolerances, tolerances::PICK_HIT_TOL_CM};
use oblikovati_api::wire::{AnalysisContinuityResult, ContinuityTolerances};

/// The names of the levels, the lowest one first.
const LEVELS: [&str; 5] = ["none", "G0", "G1", "G2", "G3"];
const DEFAULT_TANGENT_DEG: f64 = 0.5;
const DEFAULT_CURVATURE_RATIO: f64 = 0.05;

/// The result for `samples` with the tolerances of the request.
///
/// Example: `summarize_continuity(("surfaceEdge", "relative"), samples, None).achieved`.
pub(super) fn summarize_continuity(
    (mode, norm_name): (&'static str, &'static str),
    samples: Vec<RatedSample>,
    tolerances: Option<&ContinuityTolerances>,
) -> AnalysisContinuityResult {
    let level = level_of(&samples, tolerances);
    let mut result = largest_differences(&samples);
    result.mode = mode.to_owned();
    result.curvature_normalization = norm_name.to_owned();
    [result.pass_g0, result.pass_g1] = [level > 0, level > 1];
    [result.pass_g2, result.pass_g3] = [level > 2, level > 3];
    result.achieved = LEVELS[level].to_owned();
    let samples: Vec<_> = samples.into_iter().map(|it| it.sample).collect();
    result.samples = (!samples.is_empty()).then_some(samples);
    result
}

fn largest(samples: &[RatedSample], value: fn(&RatedSample) -> f64) -> f64 {
    samples.iter().map(value).fold(0.0, f64::max)
}

fn largest_differences(samples: &[RatedSample]) -> AnalysisContinuityResult {
    AnalysisContinuityResult {
        max_g0_gap: largest(samples, |it| it.sample.g0_gap),
        max_g1_angle_deg: largest(samples, |it| it.sample.g1_angle_deg),
        max_g2_curv_diff: largest(samples, |it| it.sample.g2_curv_diff),
        max_g3_rate_diff: largest(samples, |it| it.sample.g3_rate_diff),
        ..Default::default()
    }
}

/// The place in `LEVELS` of the highest continuity that each sample has.
fn level_of(samples: &[RatedSample], tolerances: Option<&ContinuityTolerances>) -> usize {
    let found = [
        largest(samples, |it| it.sample.g0_gap),
        largest(samples, |it| it.sample.g1_angle_deg),
        largest(samples, |it| it.sample.g2_curv_diff),
        largest(samples, |it| it.joint.rate_ratio),
    ];
    let met = found.iter().zip(limits(tolerances));
    met.take_while(|(value, limit)| *value <= limit).count()
}

/// The largest gap (cm), angle (degrees), and ratios of the curvature and of its rate. The contract
/// has no field for the last one, thus it is the limit of the surface tools.
fn limits(tolerances: Option<&ContinuityTolerances>) -> [f64; 4] {
    let given = |value: fn(&ContinuityTolerances) -> f64, default: f64| {
        let value = tolerances.map(value);
        value
            .filter(|v| v.is_finite() && *v > 0.0)
            .unwrap_or(default)
    };
    [
        given(|it| it.position, PICK_HIT_TOL_CM),
        given(|it| it.tangent_deg, DEFAULT_TANGENT_DEG),
        given(|it| it.curvature_rel, DEFAULT_CURVATURE_RATIO),
        ClassAContinuityTolerances::default().curvature_rate_ratio,
    ]
}

#[cfg(test)]
#[path = "wire_continuity_summary_tests.rs"]
mod tests;
