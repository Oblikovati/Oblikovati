// SPDX-License-Identifier: GPL-2.0-only
//! The full curves of an offset and the places where they cross (#4430).

use crate::tolerances::{DIRECTION_TOL, GEOMETRIC_COINCIDENCE_TOL};

/// The full line or circle that an offset curve is a part of.
#[derive(Clone, Copy, Debug)]
pub(super) enum Track {
    Line {
        /// The way from the old line to this one.
        step: [f64; 2],
        at: [f64; 2],
        along: [f64; 2],
    },
    Round {
        center: [f64; 2],
        /// The radius before and after the offset.
        radii: [f64; 2],
    },
}

pub(super) fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

/// The turn from the first place to the second one around `center`, from 0 to a full turn.
pub(super) fn swept(center: [f64; 2], [from, to]: [[f64; 2]; 2], ccw: bool) -> f64 {
    let angle = |at: [f64; 2]| (at[1] - center[1]).atan2(at[0] - center[0]);
    let turn = angle(to) - angle(from);
    (if ccw { turn } else { -turn }).rem_euclid(std::f64::consts::TAU)
}

impl Track {
    /// The line at `left` from the line through `ends`, positive on its left side.
    pub(super) fn beside(ends: [[f64; 2]; 2], left: f64) -> Self {
        let [a, b] = ends;
        let length = distance(a, b);
        let along = [(b[0] - a[0]) / length, (b[1] - a[1]) / length];
        let step = [-along[1] * left, along[0] * left];
        Self::Line {
            step,
            at: [a[0] + step[0], a[1] + step[1]],
            along,
        }
    }

    /// A circle with its old and its new radius; `None` when no circle is left.
    pub(super) fn round(center: [f64; 2], radii: [f64; 2]) -> Option<Self> {
        (radii[1] > GEOMETRIC_COINCIDENCE_TOL).then_some(Self::Round { center, radii })
    }

    /// How much larger the radius is now.
    pub(super) fn growth(&self) -> f64 {
        match self {
            Self::Line { .. } => 0.0,
            Self::Round { radii, .. } => radii[1] - radii[0],
        }
    }

    /// The place on this track that is directly beside `at` on the old curve.
    pub(super) fn moved(&self, at: [f64; 2]) -> [f64; 2] {
        match self {
            Self::Line { step, .. } => [at[0] + step[0], at[1] + step[1]],
            Self::Round { center, radii } => {
                let share = radii[1] / radii[0];
                [0, 1].map(|i| center[i] + (at[i] - center[i]) * share)
            }
        }
    }
}

/// The place where two tracks cross, the nearest one to the two moved ends of the old corner.
pub(super) fn crossing_near(tracks: [&Track; 2], moved: [[f64; 2]; 2]) -> Option<[f64; 2]> {
    if distance(moved[0], moved[1]) <= GEOMETRIC_COINCIDENCE_TOL {
        return Some(moved[0]);
    }
    let middle = [0, 1].map(|i| (moved[0][i] + moved[1][i]) / 2.0);
    let near = |a: &[f64; 2], b: &[f64; 2]| distance(*a, middle).total_cmp(&distance(*b, middle));
    crossings(tracks).into_iter().min_by(near)
}

type Ray = ([f64; 2], [f64; 2]);
type Round = ([f64; 2], f64);

/// A track without its old curve.
enum Path {
    Ray(Ray),
    Round(Round),
}

fn path(track: &Track) -> Path {
    match *track {
        Track::Line { at, along, .. } => Path::Ray((at, along)),
        Track::Round { center, radii } => Path::Round((center, radii[1])),
    }
}

fn crossings(tracks: [&Track; 2]) -> Vec<[f64; 2]> {
    match tracks.map(path) {
        [Path::Ray(first), Path::Ray(second)] => lines_cross(first, second).into_iter().collect(),
        [Path::Ray(line), Path::Round(circle)] | [Path::Round(circle), Path::Ray(line)] => {
            line_and_circle(line, circle)
        }
        [Path::Round(first), Path::Round(second)] => circles_cross(first, second),
    }
}

fn lines_cross((at, along): Ray, (other, way): Ray) -> Option<[f64; 2]> {
    let cross = along[0] * way[1] - along[1] * way[0];
    if cross.abs() <= DIRECTION_TOL {
        return None;
    }
    let between = [other[0] - at[0], other[1] - at[1]];
    let reach = (between[0] * way[1] - between[1] * way[0]) / cross;
    Some([at[0] + along[0] * reach, at[1] + along[1] * reach])
}

fn line_and_circle((at, along): Ray, (center, radius): Round) -> Vec<[f64; 2]> {
    let from = [center[0] - at[0], center[1] - at[1]];
    let foot = from[0] * along[0] + from[1] * along[1];
    let height = along[0] * from[1] - along[1] * from[0];
    let half = half_chord(radius, height);
    let places = half.map(|half| [foot - half, foot + half]);
    let place = |reach: f64| [at[0] + along[0] * reach, at[1] + along[1] * reach];
    places.into_iter().flatten().map(place).collect()
}

fn circles_cross((center, radius): Round, (other, size): Round) -> Vec<[f64; 2]> {
    let apart = distance(center, other);
    if apart <= GEOMETRIC_COINCIDENCE_TOL {
        return Vec::new();
    }
    let way = [
        (other[0] - center[0]) / apart,
        (other[1] - center[1]) / apart,
    ];
    let foot = (apart * apart + radius * radius - size * size) / (2.0 * apart);
    let middle = [center[0] + way[0] * foot, center[1] + way[1] * foot];
    line_and_circle((middle, [-way[1], way[0]]), (center, radius))
}

/// Half of the chord at `height` from the center. A line that touches the circle has a chord of
/// zero length.
fn half_chord(radius: f64, height: f64) -> Option<f64> {
    let room = radius - height.abs();
    if room < -GEOMETRIC_COINCIDENCE_TOL {
        return None;
    }
    Some((room.max(0.0) * (radius + height.abs())).sqrt())
}
