// SPDX-License-Identifier: GPL-2.0-only
//! Where a control vertex (CV) goes: the directions, the pivot and the falloff (#4405). All lengths
//! have one unit, which is the unit of the places.

use oblikovati_foundation::Vec3;

pub(super) type Place = [f64; 3];
/// The directions of the three typed numbers.
pub(super) type Axes = [[f64; 3]; 3];

pub(super) const WORLD: Axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
/// tol:angular - a shorter cross product of two unit directions has no direction.
const LEAST_CROSS: f64 = 1e-10;

/// What the three numbers do with a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Motion {
    /// Lengths along the axes.
    Step,
    /// Angles in degrees about the axes through the pivot, in the sequence of the axes.
    Turn,
    /// Factors along the axes from the pivot.
    Stretch,
}

impl Motion {
    /// The place to which `at` goes.
    pub(super) fn apply(self, at: Place, axes: Axes, pivot: Place, values: [f64; 3]) -> Place {
        let arm = Vec3::sub(at, pivot);
        match self {
            Self::Step => Vec3::add(at, along(axes, values)),
            Self::Turn => {
                let pairs = square(axes).into_iter().zip(values);
                let turned = pairs.fold(arm, |arm, (axis, angle)| turn(arm, axis, angle));
                Vec3::add(pivot, turned)
            }
            Self::Stretch => {
                let axes = square(axes);
                // Only the change is added, thus a factor of 1 keeps the exact place.
                let change = |i: usize| (values[i] - 1.0) * Vec3::dot(arm, axes[i]);
                Vec3::add(at, along(axes, std::array::from_fn(change)))
            }
        }
    }
}

fn along(axes: Axes, values: [f64; 3]) -> Place {
    let steps = axes.into_iter().zip(values);
    let steps = steps.map(|(axis, value)| Vec3::scale(axis, value));
    steps.fold([0.0; 3], Vec3::add)
}

/// The same first axis, with the two others at right angles to it. The U and V directions of a
/// surface are not always at a right angle.
fn square(axes: Axes) -> Axes {
    let third = Vec3::cross(axes[0], axes[1]);
    match Vec3::normalize(third, LEAST_CROSS) {
        Some(third) => [axes[0], Vec3::cross(third, axes[0]), third],
        None => axes,
    }
}

fn turn(arm: Place, axis: Place, degrees: f64) -> Place {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let on_axis = Vec3::scale(axis, Vec3::dot(arm, axis) * (1.0 - cos));
    let side = Vec3::scale(Vec3::cross(axis, arm), sin);
    Vec3::add(Vec3::add(Vec3::scale(arm, cos), side), on_axis)
}

/// Right, up, and toward the eye.
pub(super) fn view_axes(eye: Place, target: Place, up: Place) -> Option<Axes> {
    let toward = Vec3::normalize(Vec3::sub(eye, target), f64::MIN_POSITIVE)?;
    let up = Vec3::normalize(up, f64::MIN_POSITIVE)?;
    let right = Vec3::normalize(Vec3::cross(up, toward), LEAST_CROSS)?;
    Some([right, Vec3::cross(toward, right), toward])
}

/// How much a CV follows a picked one at this distance: all of it at the picked CV, and nothing at
/// the radius.
pub(super) fn share(distance: f64, radius: f64) -> f64 {
    let t = distance / radius;
    if t < 1.0 { (1.0 - t).powi(2) } else { 0.0 }
}

pub(super) fn centroid(places: &[Place]) -> Place {
    let sum = places.iter().copied().fold([0.0; 3], Vec3::add);
    Vec3::scale(sum, 1.0 / places.len().max(1) as f64)
}

/// The place that is nearest to `at`.
pub(super) fn nearest(at: Place, places: impl Iterator<Item = Place>) -> Option<Place> {
    places.min_by(|a, b| Vec3::dist_sq(at, *a).total_cmp(&Vec3::dist_sq(at, *b)))
}

#[cfg(test)]
#[path = "motion_tests.rs"]
mod tests;
