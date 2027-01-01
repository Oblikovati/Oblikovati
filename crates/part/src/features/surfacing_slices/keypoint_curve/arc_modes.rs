// SPDX-License-Identifier: GPL-2.0-only
//! Arcs that are not through three places: two points and a radius, or the continuation of a curve
//! (#4405). Each one gives the middle of the arc, thus the part keeps one definition of an arc.
use super::{
    ARC_MODES, KIND_KEYPOINT_CURVE,
    drag::{Arrival, tangent_arc_middle},
};
use crate::{
    features::{
        panel_input::{PanelInput, PanelRequest},
        wire_helpers::wire_err,
    },
    tolerances::CONFUSION_TOL,
    vec3::{add, cross, dist, dot, normalize, scale, sub},
};
use oblikovati_foundation::DomainError;
use serde_json::json;

pub(super) const ARC_MODE: &str = "arc_mode";
pub(super) const SIDE: &str = "side";

/// Two points and a radius belong to four arcs: one or the other side, and minor or major.
struct RadiusArc {
    start: [f64; 3],
    end: [f64; 3],
    /// In cm.
    radius: f64,
    normal: [f64; 3],
    /// A place on the side of the line between the points where the arc is.
    side: Option<[f64; 3]>,
    is_major: bool,
}

impl RadiusArc {
    fn middle(&self) -> Result<[f64; 3], String> {
        let chord = sub(self.end, self.start);
        let half = dist(self.start, self.end) / 2.0;
        if self.radius < half - CONFUSION_TOL {
            let radius = self.radius;
            return Err(format!("radius {radius} cm: expected {half} cm or more"));
        }
        let beside = self.beside(chord)?;
        let to_center = (self.radius.powi(2) - half.powi(2)).max(0.0).sqrt();
        let height = match self.is_major {
            true => self.radius + to_center,
            false => self.radius - to_center,
        };
        let middle = add(self.start, scale(chord, 0.5));
        Ok(add(middle, scale(beside, height)))
    }

    fn beside(&self, chord: [f64; 3]) -> Result<[f64; 3], String> {
        let (start, end) = (self.start, self.end);
        let left = normalize(cross(self.normal, chord), CONFUSION_TOL).ok_or_else(|| {
            format!("points {start:?} and {end:?} cm: expected two places on a plane of the axis")
        })?;
        let is_right = self
            .side
            .is_some_and(|side| dot(sub(side, start), left) < 0.0);
        Ok(scale(left, if is_right { -1.0 } else { 1.0 }))
    }
}

pub(super) fn arc_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let points = input.points("points")?;
    let points = match (input.choice_as(ARC_MODE, &ARC_MODES)?, points.as_slice()) {
        ("threePoint", _) => points,
        (mode, &[start, end]) => {
            let middle = match mode {
                "twoPoint" => radius_arc(input, start, end)?.middle(),
                _ => tangent_arc(input, start, end),
            };
            let middle = middle.map_err(|cause| wire_err("Arc", cause))?;
            vec![start, middle, end]
        }
        _ => return Err(input.refuse("points", "two points")),
    };
    let args = json!({ "shape": "arc", "points": points });
    Ok(PanelRequest::feature(KIND_KEYPOINT_CURVE, args))
}

fn radius_arc(
    input: &mut PanelInput<'_>,
    start: [f64; 3],
    end: [f64; 3],
) -> Result<RadiusArc, DomainError> {
    Ok(RadiusArc {
        start,
        end,
        radius: input.length_cm("radius")?,
        normal: input.axis_or("axis", "origin/axis/z")?.direction,
        side: input.points(SIDE)?.first().copied(),
        is_major: input.toggle("major")?,
    })
}

fn tangent_arc(input: &PanelInput<'_>, start: [f64; 3], end: [f64; 3]) -> Result<[f64; 3], String> {
    let tangent: Option<Arrival> = input.doc.direction_at_end(start);
    let tangent = tangent.ok_or_else(|| {
        format!("start {start:?} cm: expected the end of a keypoint line or of a keypoint arc")
    })?;
    tangent_arc_middle(start, tangent, end)
}

#[cfg(test)]
#[path = "arc_modes_tests.rs"]
mod tests;
