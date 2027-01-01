// SPDX-License-Identifier: GPL-2.0-only
//! Drag Keypoints: a keypoint that several curves have moves in all of them, and an arc stays
//! tangent to the line that it continues (#4405).
use super::{KIND_KEYPOINT_CURVE, keypoint_shape, panel::shape_name_and_points};
use crate::{
    document::PartDocument,
    feature::{FeatureId, surfacing_feature::KeypointShape},
    features::wire_helpers::wire_err,
    tolerances::{CONFUSION_TOL, PART_POLICY_ANGULAR_TOL, PLANARITY_SEW_TOL},
    vec3::{add, dist, dot, normalize, scale, sub},
};
use oblikovati_foundation::DomainError;
use serde_json::{Value, json};
use std::{collections::BTreeSet, f64::consts::TAU};

/// A feature, and the position of the keypoint in its points.
pub type KeypointOwner = (u64, usize);

/// An edge of a chain at its keypoint: the direction in which a line arrives there.
pub(super) type Arrival = [f64; 3];

impl PartDocument {
    /// The place of each keypoint of the features `shown`, and the curves that have it.
    ///
    /// # Example
    /// `let keypoints = part.keypoints(&[7, 8].into());`
    pub fn keypoints(&self, shown: &BTreeSet<u64>) -> Vec<([f64; 3], Vec<KeypointOwner>)> {
        let mut found: Vec<([f64; 3], Vec<KeypointOwner>)> = Vec::new();
        for feature in shown {
            let points = self.keypoint_shape_of(*feature).map(points_of);
            for (index, at) in points.into_iter().flatten().enumerate() {
                let same = found
                    .iter_mut()
                    .find(|it| dist(it.0, at) <= PLANARITY_SEW_TOL);
                match same {
                    Some((_, owners)) => owners.push((*feature, index)),
                    None => found.push((at, vec![(*feature, index)])),
                }
            }
        }
        found
    }

    /// The arguments for each curve of `owners` that move their common keypoint to `to`.
    ///
    /// # Example
    /// `let edits = part.moved_keypoint(&[(7, 1), (8, 0)], [1.0, 2.0, 0.0])?;`
    pub fn moved_keypoint(
        &self,
        owners: &[KeypointOwner],
        to: [f64; 3],
    ) -> Result<Vec<(u64, Value)>, DomainError> {
        let shapes = owners.iter().filter_map(|owner| {
            let shape = self.keypoint_shape_of(owner.0)?;
            Some((owner, shape))
        });
        let shapes: Vec<_> = shapes.collect();
        let mut ends = shapes.iter().map(|(owner, shape)| far_end(shape, owner.1));
        let line = ends.find_map(|end| end);
        let moved = shapes.iter().map(|((feature, index), shape)| {
            let points = moved_points(shape, *index, to, line);
            let points = points.map_err(|cause| wire_err(KIND_KEYPOINT_CURVE, cause))?;
            Ok((*feature, json!({ "points": points })))
        });
        moved.collect()
    }

    /// The places of the curve `feature` that the user can select; none for another feature.
    pub(crate) fn curve_keypoints(&self, feature: FeatureId) -> Vec<[f64; 3]> {
        let shape = self.keypoint_shape_of(feature.0);
        let places = shape.and_then(|shape| shape.keypoints().ok());
        places.unwrap_or_default()
    }

    /// The direction in which a line or an arc leaves its end at the place `at`. The newest curve
    /// counts when several have an end there.
    pub(super) fn direction_at_end(&self, at: [f64; 3]) -> Option<Arrival> {
        let features = self.features().features().iter().rev();
        let mut shapes = features.filter_map(|feature| keypoint_shape(feature.definition()));
        shapes.find_map(|shape| {
            let curve = shape.curve().ok()?;
            let poles = &curve.control_points;
            let [first, second] = [poles[0], poles[1]];
            let [before, last] = [poles[poles.len() - 2], poles[poles.len() - 1]];
            let is_end = |end| dist(at, end) <= PLANARITY_SEW_TOL;
            match (is_end(last), is_end(first)) {
                // A circle has no end that an arc can continue.
                (true, true) => None,
                (true, _) => arrival(before, last).ok(),
                (_, true) => arrival(second, first).ok(),
                _ => None,
            }
        })
    }

    fn keypoint_shape_of(&self, feature: u64) -> Option<KeypointShape> {
        let feature = self.features().get(FeatureId(feature)).ok()?;
        keypoint_shape(feature.definition())
    }
}

fn points_of(shape: KeypointShape) -> Vec<[f64; 3]> {
    shape_name_and_points(&shape).1
}

/// The end of a line that is not the keypoint.
fn far_end(shape: &KeypointShape, index: usize) -> Option<[f64; 3]> {
    match *shape {
        KeypointShape::Line { start, end, .. } => Some([end, start][index]),
        _ => None,
    }
}

fn moved_points(
    shape: &KeypointShape,
    index: usize,
    to: [f64; 3],
    line: Option<[f64; 3]>,
) -> Result<Vec<[f64; 3]>, String> {
    let mut points = points_of(*shape);
    let far = line.filter(|far| continues(shape, index, points[index], *far));
    points[index] = to;
    if let Some(far) = far {
        let direction = arrival(far, to)?;
        points[1] = tangent_arc_middle(to, direction, points[2 - index])?;
    }
    Ok(points)
}

pub(super) fn arrival(far: [f64; 3], at: [f64; 3]) -> Result<Arrival, String> {
    let direction = normalize(sub(at, far), CONFUSION_TOL);
    direction.ok_or_else(|| format!("a line from {far:?} to {at:?} cm: expected two places"))
}

/// True for an end of an arc that leaves the keypoint in the direction of the line from `far`.
fn continues(shape: &KeypointShape, index: usize, at: [f64; 3], far: [f64; 3]) -> bool {
    if !matches!(shape, KeypointShape::Arc { .. }) || index == 1 {
        return false;
    }
    let Ok(curve) = shape.curve() else {
        return false;
    };
    let poles = &curve.control_points;
    let next = [1, poles.len() - 2][usize::from(index == 2)];
    let leaves = normalize(sub(poles[next], at), CONFUSION_TOL);
    let arrives = arrival(far, at).ok();
    let pair = leaves.zip(arrives);
    pair.is_some_and(|(leaves, arrives)| dist(leaves, arrives) <= PART_POLICY_ANGULAR_TOL)
}

/// The middle of the arc from `start` in the direction `tangent` to `end`. Only one circle has
/// this tangent and both points.
pub(super) fn tangent_arc_middle(
    start: [f64; 3],
    tangent: Arrival,
    end: [f64; 3],
) -> Result<[f64; 3], String> {
    let chord = sub(end, start);
    let normal = side_of(chord, tangent).ok_or_else(|| {
        format!(
            "an arc from {start:?} along {tangent:?} to {end:?} cm: expected an end beside the line"
        )
    })?;
    let radius = dot(chord, chord) / (2.0 * dot(chord, normal));
    let center = add(start, scale(normal, radius));
    let spoke = sub(end, center);
    let angle = dot(spoke, tangent).atan2(-dot(spoke, normal));
    let (sine, cosine) = (angle.rem_euclid(TAU) / 2.0).sin_cos();
    let along = scale(tangent, radius * sine);
    Ok(add(center, add(along, scale(normal, -radius * cosine))))
}

/// The direction from the line along `tangent` to the end of `chord`.
pub(super) fn side_of(chord: [f64; 3], tangent: Arrival) -> Option<[f64; 3]> {
    let beside = sub(chord, scale(tangent, dot(chord, tangent)));
    normalize(beside, CONFUSION_TOL)
}

#[cfg(test)]
#[path = "drag_tests.rs"]
mod tests;
