// SPDX-License-Identifier: GPL-2.0-only
//! The triad of 3D Transform: its axes, its handles, and the value that a drag of a handle gives
//! (#4430).

use crate::runtime::sketch3d_picks::point_on_triad;
use oblikovati_foundation::Vec3;
use oblikovati_gui::Sketch3DTriadAxis;
use oblikovati_viewport::ViewRay;
use std::f64::consts::{FRAC_PI_4, FRAC_PI_8, PI, TAU};

/// The square of a plane handle, as parts of the length of an arm.
const SQUARE: [f64; 2] = [0.28, 0.44];
/// The arc of a rotation handle is inside the tips of the arms.
const ARC_RADIUS: f64 = 0.82;
const ARC_PARTS: u32 = 8;
/// tol:angular the view shows a plane below this sine as a line, and an axis as a point.
const EDGE_ON: f64 = 0.2;
/// tol:angular two directions with a smaller sine are parallel.
const PARALLEL: f64 = 1e-6;

pub(in crate::runtime) type Line = [[f64; 3]; 2];

/// The place and the axes of the triad. The axes have the length 1 and are square to each other.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::runtime) struct TriadFrame {
    pub(in crate::runtime) origin: [f64; 3],
    pub(in crate::runtime) axes: [[f64; 3]; 3],
}

pub(in crate::runtime) const WORLD_AXES: [[f64; 3]; 3] =
    [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

impl Default for TriadFrame {
    fn default() -> Self {
        Self {
            origin: [0.0; 3],
            axes: WORLD_AXES,
        }
    }
}

impl TriadFrame {
    fn vector_to_local(&self, vector: [f64; 3]) -> [f64; 3] {
        self.axes.map(|axis| Vec3::dot(axis, vector))
    }

    fn to_local(self, point: [f64; 3]) -> [f64; 3] {
        self.vector_to_local(Vec3::sub(point, self.origin))
    }

    pub(in crate::runtime) fn vector_to_model(&self, local: [f64; 3]) -> [f64; 3] {
        let parts = [0, 1, 2].map(|axis| Vec3::scale(self.axes[axis], local[axis]));
        parts.into_iter().fold([0.0; 3], Vec3::add)
    }

    pub(in crate::runtime) fn to_model(self, local: [f64; 3]) -> [f64; 3] {
        Vec3::add(self.origin, self.vector_to_model(local))
    }
}

/// Axes whose X points along `direction`; `None` when it has no length.
pub(in crate::runtime) fn axes_along(direction: [f64; 3]) -> Option<[[f64; 3]; 3]> {
    let x = Vec3::normalize(direction, PARALLEL)?;
    let beside = if x[2].abs() < FRAC_PI_4.sin() {
        [0.0, 0.0, 1.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let y = Vec3::normalize(Vec3::cross(beside, x), PARALLEL)?;
    Some([x, y, Vec3::cross(x, y)])
}

/// The movement along the axes in centimeters, and the rotation about them in radians. The
/// rotations come first, about X, Y, and then Z.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(in crate::runtime) struct TriadMotion {
    pub(in crate::runtime) shift: [f64; 3],
    pub(in crate::runtime) turn: [f64; 3],
}

impl TriadMotion {
    pub(in crate::runtime) fn is_zero(&self) -> bool {
        self.shift
            .iter()
            .chain(&self.turn)
            .all(|value| *value == 0.0)
    }

    /// Where `point` goes.
    pub(in crate::runtime) fn apply(&self, frame: &TriadFrame, point: [f64; 3]) -> [f64; 3] {
        let mut local = frame.to_local(point);
        for (axis, angle) in self.turn.into_iter().enumerate() {
            let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
            let (sin, cos) = angle.sin_cos();
            let (u, v) = (local[a], local[b]);
            local[a] = u * cos - v * sin;
            local[b] = u * sin + v * cos;
        }
        frame.to_model(Vec3::add(local, self.shift))
    }

    /// The value `index`: 0 to 2 are the distances, and 3 to 5 are the angles.
    pub(in crate::runtime) fn value(&self, index: usize) -> f64 {
        match index.checked_sub(3) {
            Some(axis) => self.turn[axis],
            None => self.shift[index],
        }
    }

    pub(in crate::runtime) fn set_value(&mut self, index: usize, value: f64) {
        match index.checked_sub(3) {
            Some(axis) => self.turn[axis] = value,
            None => self.shift[index] = value,
        }
    }
}

/// A part of the triad; the number is that of its axis or of the axis normal to its plane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::runtime) enum TriadHandle {
    Axis(usize),
    Plane(usize),
    Turn(usize),
}

impl TriadHandle {
    pub(in crate::runtime) const ALL: [Self; 9] = [
        Self::Axis(0),
        Self::Axis(1),
        Self::Axis(2),
        Self::Plane(0),
        Self::Plane(1),
        Self::Plane(2),
        Self::Turn(0),
        Self::Turn(1),
        Self::Turn(2),
    ];

    pub(in crate::runtime) const fn turns(self) -> bool {
        matches!(self, Self::Turn(_))
    }

    pub(in crate::runtime) const fn tip(self) -> &'static str {
        if self.turns() {
            "Drag to rotate"
        } else {
            "Drag to move"
        }
    }

    /// How much a drag from `held` to `now` changes the value `index`.
    pub(in crate::runtime) fn change(
        self,
        index: usize,
        held: &TriadMotion,
        now: &TriadMotion,
    ) -> f64 {
        let (from, to) = (held.value(index), now.value(index));
        if self.turns() {
            turn_between(from, to)
        } else {
            to - from
        }
    }

    /// The number of the axis that gives the color.
    pub(in crate::runtime) const fn axis(self) -> usize {
        match self {
            Self::Axis(axis) | Self::Plane(axis) | Self::Turn(axis) => axis,
        }
    }

    pub(in crate::runtime) const fn name(self) -> &'static str {
        let [axes, planes, turns] = [
            ["Move X", "Move Y", "Move Z"],
            ["Move YZ", "Move XZ", "Move XY"],
            ["Rotate X", "Rotate Y", "Rotate Z"],
        ];
        match self {
            Self::Axis(axis) => axes[axis],
            Self::Plane(axis) => planes[axis],
            Self::Turn(axis) => turns[axis],
        }
    }

    /// The numbers of the values that a drag changes, as in [`TriadMotion::value`].
    pub(in crate::runtime) fn values(self) -> Vec<usize> {
        match self {
            Self::Axis(axis) => vec![axis],
            Self::Plane(normal) => (0..3).filter(|axis| *axis != normal).collect(),
            Self::Turn(axis) => vec![axis + 3],
        }
    }

    /// The line of the handle for arms of the length 1, along the axes of the triad.
    pub(in crate::runtime) fn path(self) -> Vec<[f64; 3]> {
        match self {
            Self::Axis(_) => vec![[0.0; 3], self.grip()],
            Self::Plane(normal) => {
                let [near, far] = SQUARE;
                let corners = [
                    [near, near],
                    [far, near],
                    [far, far],
                    [near, far],
                    [near, near],
                ];
                corners.map(|at| in_plane(normal, at)).to_vec()
            }
            Self::Turn(normal) => arc_path(normal),
        }
    }

    /// The place on the line that has the grip.
    pub(in crate::runtime) fn grip(self) -> [f64; 3] {
        match self {
            Self::Axis(axis) => WORLD_AXES[axis],
            Self::Plane(normal) => in_plane(normal, [f64::midpoint(SQUARE[0], SQUARE[1]); 2]),
            Self::Turn(normal) => on_arc(normal, FRAC_PI_4),
        }
    }

    /// Whether the view shows the handle as a line or an area that the user can drag.
    pub(in crate::runtime) fn is_open_to(self, frame: &TriadFrame, view: [f64; 3]) -> bool {
        let along = Vec3::normalize(view, PARALLEL)
            .map_or(1.0, |view| Vec3::dot(frame.axes[self.axis()], view).abs());
        match self {
            Self::Axis(_) => (1.0 - along * along).max(0.0).sqrt() > EDGE_ON,
            Self::Plane(_) | Self::Turn(_) => along > EDGE_ON,
        }
    }

    /// Where the view line `ray` holds the handle: distances along the axes, or the angle. A view
    /// line beside the plane of the handle gives no value.
    pub(in crate::runtime) fn held_at(
        self,
        ray: &ViewRay,
        frame: &TriadFrame,
    ) -> Option<TriadMotion> {
        let local = ViewRay {
            origin: frame.to_local(ray.origin),
            direction: frame.vector_to_local(ray.direction),
        };
        let at = point_on_triad(&local, self.constraint(), [0.0; 3])?;
        let mut held = TriadMotion::default();
        match self {
            Self::Axis(_) | Self::Plane(_) => held.shift = at,
            Self::Turn(axis) => {
                held.turn[axis] = at[(axis + 2) % 3].atan2(at[(axis + 1) % 3]);
            }
        }
        Some(held)
    }

    const fn constraint(self) -> Sketch3DTriadAxis {
        use Sketch3DTriadAxis as T;
        match self {
            Self::Axis(0) => T::X,
            Self::Axis(1) => T::Y,
            Self::Axis(_) => T::Z,
            Self::Plane(0) | Self::Turn(0) => T::Yz,
            Self::Plane(1) | Self::Turn(1) => T::Xz,
            Self::Plane(_) | Self::Turn(_) => T::Xy,
        }
    }
}

/// The shortest way between two angles.
fn turn_between(start: f64, end: f64) -> f64 {
    (end - start + PI).rem_euclid(TAU) - PI
}

fn in_plane(normal: usize, [u, v]: [f64; 2]) -> [f64; 3] {
    let mut at = [0.0; 3];
    at[(normal + 1) % 3] = u;
    at[(normal + 2) % 3] = v;
    at
}

/// The middle part of a quarter turn, thus the arc does not touch the arms.
fn arc_path(normal: usize) -> Vec<[f64; 3]> {
    let part = FRAC_PI_8 * 3.0 / f64::from(ARC_PARTS);
    let angles = (0..=ARC_PARTS).map(|step| part.mul_add(f64::from(step), FRAC_PI_8 / 2.0));
    angles.map(|angle| on_arc(normal, angle)).collect()
}

fn on_arc(normal: usize, angle: f64) -> [f64; 3] {
    let (sin, cos) = angle.sin_cos();
    in_plane(normal, [ARC_RADIUS * cos, ARC_RADIUS * sin])
}

/// The direction of a reference from its outline: to a point, along a straight line, or normal to
/// a plane. A curve or a face that is not planar has no direction.
pub(in crate::runtime) fn direction_of(outline: &[Line], origin: [f64; 3]) -> Option<[f64; 3]> {
    let [first, _] = *outline.first()?;
    let chords = outline.iter().map(|[start, end]| Vec3::sub(*end, *start));
    let chords: Vec<_> = chords
        .filter_map(|it| Vec3::normalize(it, PARALLEL))
        .collect();
    let Some(along) = chords.first().copied() else {
        return Vec3::normalize(Vec3::sub(first, origin), PARALLEL);
    };
    let turns = chords.iter().map(|chord| Vec3::cross(along, *chord));
    let widest = turns.max_by(|a, b| Vec3::norm_sq(*a).total_cmp(&Vec3::norm_sq(*b)))?;
    let Some(normal) = Vec3::normalize(widest, PARALLEL) else {
        return Some(along);
    };
    let is_planar = chords
        .iter()
        .all(|it| Vec3::dot(*it, normal).abs() < PARALLEL);
    is_planar.then_some(normal)
}

/// The middle of the box around the geometry.
pub(in crate::runtime) fn middle_of(outline: &[Line]) -> Option<[f64; 3]> {
    let points = || outline.iter().flatten();
    points().next()?;
    Some([0, 1, 2].map(|axis| {
        let low = points().map(|at| at[axis]).fold(f64::INFINITY, f64::min);
        let high = points()
            .map(|at| at[axis])
            .fold(f64::NEG_INFINITY, f64::max);
        f64::midpoint(low, high)
    }))
}

/// The distance from a pixel to a line of pixels.
pub(in crate::runtime) fn pixels_to_path(at: [i32; 2], path: &[[i32; 2]]) -> f64 {
    let at = at.map(f64::from);
    let distance = |ends: &[[i32; 2]]| {
        let [start, end] = [ends[0], ends[1]].map(|it| it.map(f64::from));
        let along = [end[0] - start[0], end[1] - start[1]];
        let from = [at[0] - start[0], at[1] - start[1]];
        let square = along[0].mul_add(along[0], along[1] * along[1]).max(1.0);
        let part = (from[0].mul_add(along[0], from[1] * along[1]) / square).clamp(0.0, 1.0);
        (from[0] - part * along[0]).hypot(from[1] - part * along[1])
    };
    path.windows(2).map(distance).fold(f64::INFINITY, f64::min)
}

#[cfg(test)]
#[path = "tests/sketch3d_transform_triad_tests.rs"]
mod tests;
