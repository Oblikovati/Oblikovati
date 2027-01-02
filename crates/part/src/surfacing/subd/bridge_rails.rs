// SPDX-License-Identifier: GPL-2.0-only
//! The curves on which the vertices of a bridge go from one side to the other (#4405).
use super::{SubdError, chains::refused};
use crate::{
    surfacing::{NurbsCurve3D, align_rebuild::curve_math::sample_curve_params_at_arc_fractions},
    tolerances::{SINGULARITY_TOL, SQUARED_LENGTH_TOL},
    vec3,
};

type Vector = [f64; 3];

/// The form of a bridge between its two sides.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum BridgeShape<'a> {
    Straight,
    /// Tangent to the faces beside the two sides.
    Blend,
    /// The sections follow this curve, and do not turn about it.
    Along(&'a NurbsCurve3D),
}

/// A curve with a start and an end vertex, and their places.
pub(super) struct Rail {
    pub(super) ends: [usize; 2],
    pub(super) places: [Vector; 2],
}

/// How each rail goes between its ends.
pub(super) enum RailForm {
    Straight,
    /// The unit directions of the rails at their starts and ends.
    Blend(Vec<[Vector; 2]>),
    Along(PathFrames),
}

impl RailForm {
    /// The place on the rail with the number `at`; `along` is 0 at its start and 1 at its end.
    pub(super) fn point(&self, (at, rail): (usize, &Rail), along: f64) -> Vector {
        match self {
            Self::Straight => vec3::lerp(rail.places[0], rail.places[1], along),
            Self::Blend(tangents) => rail.blended(tangents[at], along),
            Self::Along(path) => path.point(rail.places, along),
        }
    }
}

impl Rail {
    /// A cubic curve through both ends. Its speed is the speed of a circular arc with the same
    /// chord and turn, thus parallel sides get straight rails and sides in one plane an arch.
    fn blended(&self, [from, to]: [Vector; 2], along: f64) -> Vector {
        let [start, end] = self.places;
        let half_turn = ((1.0 + vec3::dot(from, to)) / 2.0).clamp(0.0, 1.0).sqrt();
        let speed = vec3::dist(start, end) * 2.0 / (1.0 + half_turn);
        let (t, rest) = (along, 1.0 - along);
        let ends = vec3::add(
            vec3::scale(start, rest * rest * (1.0 + 2.0 * t)),
            vec3::scale(end, t * t * (1.0 + 2.0 * rest)),
        );
        let bend = vec3::sub(
            vec3::scale(from, rest * rest * t),
            vec3::scale(to, t * t * rest),
        );
        vec3::add(ends, vec3::scale(bend, speed))
    }
}

/// A place on the path with axes that do not turn about it.
#[derive(Clone, Copy)]
struct PathFrame {
    origin: Vector,
    axes: [Vector; 3],
}

/// The frames at the start, at each row, and at the end of a path.
pub(super) struct PathFrames(Vec<PathFrame>);

/// Frames between two rows. The error of a transported frame goes down with the fourth power.
const STEPS: usize = 16;

impl PathFrames {
    /// The frames for `rows` rows on a path, which starts at the end that is nearest to the first
    /// of the two `centers`.
    pub(super) fn new(
        path: &NurbsCurve3D,
        rows: usize,
        centers: [Vector; 2],
    ) -> Result<Self, SubdError> {
        let count = rows * STEPS;
        let share = |step: usize| step as f64 / count as f64;
        let shares: Vec<f64> = (0..=count).map(share).collect();
        let params = sample_curve_params_at_arc_fractions(path, &shares).into_iter();
        let ends = |param: f64| (path.eval(param), path.derivatives(param, 1)[1]);
        let mut stations: Vec<(Vector, Vector)> = params.map(ends).collect();
        let apart = |at: usize, side: usize| vec3::dist(stations[at].0, centers[side]);
        if apart(count, 0) + apart(0, 1) < apart(0, 0) + apart(count, 1) {
            let back = stations.into_iter().rev();
            let turned = back.map(|(at, along)| (at, vec3::scale(along, -1.0)));
            stations = turned.collect();
        }
        let frames = transported(&stations)?;
        Ok(Self(frames.into_iter().step_by(STEPS).collect()))
    }

    /// Both ends keep their places in the frames at the ends of the path, and a place between them
    /// mixes the two.
    fn point(&self, [start, end]: [Vector; 2], along: f64) -> Vector {
        let last = self.0.len() - 1;
        let frame = self.0[(along * last as f64).round() as usize];
        let own = |from: &PathFrame, at: Vector| {
            let arm = vec3::sub(at, from.origin);
            from.axes.map(|axis| vec3::dot(arm, axis))
        };
        let parts = vec3::lerp(own(&self.0[0], start), own(&self.0[last], end), along);
        let arms = frame.axes.iter().zip(parts);
        arms.fold(frame.origin, |sum, (axis, part)| {
            vec3::add(sum, vec3::scale(*axis, part))
        })
    }
}

/// The frames that do not turn about the path (Wang and others, "Computation of rotation
/// minimizing frames", 2008: two reflections for each step).
fn transported(stations: &[(Vector, Vector)]) -> Result<Vec<PathFrame>, SubdError> {
    let unit = |along: Vector| {
        let reason = || refused("the path has no direction at one of its points".into());
        vec3::normalize(along, SINGULARITY_TOL).ok_or_else(reason)
    };
    let first = unit(stations[0].1)?;
    let mut side = crate::surfacing::primary_surfaces::orthogonal_unit(first);
    let mut frames = vec![frame_at(stations[0].0, first, side)];
    for pair in stations.windows(2) {
        let [before, now] = [unit(pair[0].1)?, unit(pair[1].1)?];
        let chord = vec3::sub(pair[1].0, pair[0].0);
        let turn = vec3::sub(now, mirrored(before, chord));
        side = mirrored(mirrored(side, chord), turn);
        frames.push(frame_at(pair[1].0, now, side));
    }
    Ok(frames)
}

fn frame_at(origin: Vector, along: Vector, side: Vector) -> PathFrame {
    PathFrame {
        origin,
        axes: [side, vec3::cross(along, side), along],
    }
}

/// The image of `v` in the plane with this normal. A normal without length changes nothing.
fn mirrored(v: Vector, normal: Vector) -> Vector {
    let size = vec3::norm_sq(normal);
    if size <= SQUARED_LENGTH_TOL {
        return v;
    }
    vec3::sub(v, vec3::scale(normal, 2.0 * vec3::dot(v, normal) / size))
}

#[cfg(test)]
#[path = "bridge_rails_tests.rs"]
mod tests;
