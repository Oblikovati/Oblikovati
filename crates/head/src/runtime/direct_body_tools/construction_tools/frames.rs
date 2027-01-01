// SPDX-License-Identifier: GPL-2.0-only
//! The origin and the axes of a construction plane for each creation type (#4405).

use oblikovati_foundation::Vec3;

pub(super) type Place = [f64; 3];
/// The origin in cm, and the unit directions of X and Y.
pub(super) type Frame = [Place; 3];

pub(super) const COLLINEAR: &str = "points are collinear";
pub(super) const NOT_PLANAR: &str = "Curve is not planar";
pub(super) const STRAIGHT: &str = "the curve is straight, thus it has no plane of its own";
/// A shorter vector in cm has no certain direction.
const SHORTEST_CM: f64 = 1e-6; // tol:weld
/// The largest distance in cm between a planar curve and its plane.
const PLANAR_CM: f64 = 1e-4; // tol:fit

fn unit(along: Place) -> Option<Place> {
    Vec3::normalize(along, SHORTEST_CM)
}

/// The plane contains the line and the direction of the view. A line without a length has the
/// direction to the right in the view. `None` when the line goes along the view.
pub(super) fn of_slice([start, end]: [Place; 2], right: Place, view: Place) -> Option<Frame> {
    let x = unit(Vec3::sub(end, start)).unwrap_or(right);
    let y = unit(Vec3::sub(view, Vec3::scale(x, Vec3::dot(view, x))))?;
    Some([start, x, y])
}

/// The origin, a point on X, and a point in the plane.
pub(super) fn of_three_points([origin, on_x, in_plane]: [Place; 3]) -> Option<Frame> {
    let x = unit(Vec3::sub(on_x, origin))?;
    let z = unit(Vec3::cross(x, Vec3::sub(in_plane, origin)))?;
    Some([origin, x, Vec3::cross(z, x)])
}

/// The tangent plane with X along U. `None` at a place without a tangent plane.
pub(super) fn of_surface(place: Place, normal: Place, along_u: Place) -> Option<Frame> {
    let z = unit(normal)?;
    let x = unit(Vec3::sub(along_u, Vec3::scale(z, Vec3::dot(along_u, z))))?;
    Some([place, x, Vec3::cross(z, x)])
}

/// The plane of a curve from its start toward its farthest point. A curve is in a plane only when
/// all its `poles` are, thus the samples do not decide this.
pub(super) fn of_curve(samples: &[Place], poles: &[Place]) -> Result<Frame, String> {
    let origin = *samples.first().ok_or("expected points on the curve")?;
    let far = farthest(samples, |at| Vec3::dist(at, origin));
    let x = unit(Vec3::sub(far, origin)).ok_or(STRAIGHT)?;
    let from_line = |at: Place| Vec3::cross(x, Vec3::sub(at, origin));
    let side = farthest(poles, |at| Vec3::norm(from_line(at)));
    if Vec3::norm(from_line(side)) <= PLANAR_CM {
        return Err(STRAIGHT.into());
    }
    let z = unit(from_line(side)).ok_or(STRAIGHT)?;
    let leaves = |at: &Place| Vec3::dot(Vec3::sub(*at, origin), z).abs() > PLANAR_CM;
    match poles.iter().any(leaves) {
        true => Err(NOT_PLANAR.into()),
        false => Ok([origin, x, Vec3::cross(z, x)]),
    }
}

fn farthest(places: &[Place], distance: impl Fn(Place) -> f64) -> Place {
    let places = places.iter().copied();
    let far = places.max_by(|a, b| distance(*a).total_cmp(&distance(*b)));
    far.unwrap_or_default()
}

#[cfg(test)]
#[path = "frames_tests.rs"]
mod tests;
