// SPDX-License-Identifier: GPL-2.0-only
use super::{
    Sketch2D, SketchEndpointInference, SketchInferencePolicy, SketchLinePlacementInference,
};
use crate::sketch::{SketchEntityId, SketchPoint2D};
pub(super) fn propose(
    sketch: &Sketch2D,
    excluded: &[SketchEntityId],
    report: &mut SketchLinePlacementInference,
    constrain: bool,
    policy: SketchInferencePolicy,
    candidates: &super::scope::ResolvedCandidates,
) {
    for endpoint in 0..2 {
        let pos = report.candidate_endpoints[endpoint];
        if let Some(target) = nearest_eligible(sketch, excluded, candidates, pos, policy) {
            record_snap(report, endpoint, target, constrain);
        }
    }
}

fn record_snap(
    report: &mut SketchLinePlacementInference,
    endpoint: usize,
    target: SketchPoint2D,
    constrain: bool,
) {
    report.points.push(SketchEndpointInference {
        endpoint,
        target: target.id,
    });
    if constrain {
        report.candidate_endpoints[endpoint] = target.position;
    }
}

fn nearest_eligible(
    sketch: &Sketch2D,
    excluded: &[SketchEntityId],
    candidates: &super::scope::ResolvedCandidates,
    position: [f64; 2],
    policy: SketchInferencePolicy,
) -> Option<SketchPoint2D> {
    let eligible = sketch
        .points()
        .iter()
        .filter(|pt| !excluded.contains(&pt.id) && candidates.contains(pt.id));
    nearest_point(eligible, position, policy.snap_distance_working)
}
pub(super) fn nearest_point<'a>(
    points: impl Iterator<Item = &'a SketchPoint2D>,
    position: [f64; 2],
    reach: f64,
) -> Option<SketchPoint2D> {
    let mut nearest = None;
    let mut distance = reach;
    for point in points {
        let separation = (position[0] - point.position[0]).hypot(position[1] - point.position[1]);
        // Go chooses the last authored point at equal distance; identity order does not replace it.
        if separation <= distance {
            nearest = Some(*point);
            distance = separation;
        }
    }
    nearest
}
