// SPDX-License-Identifier: GPL-2.0-only
//! Plain three-dimensional vectors of the positioning solver.

use crate::tolerances::ZERO_NORM_TOL;

pub(crate) type Vec3 = [f64; 3];

pub(crate) fn plus(a: Vec3, b: Vec3) -> Vec3 {
    std::array::from_fn(|i| a[i] + b[i])
}

pub(crate) fn minus(a: Vec3, b: Vec3) -> Vec3 {
    std::array::from_fn(|i| a[i] - b[i])
}

pub(crate) fn scaled(a: Vec3, factor: f64) -> Vec3 {
    a.map(|part| part * factor)
}

pub(crate) fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(crate) fn length(a: Vec3) -> f64 {
    a[0].hypot(a[1]).hypot(a[2])
}

/// The unit vector along `a`; `None` when `a` has no direction.
pub(crate) fn unit(a: Vec3) -> Option<Vec3> {
    let size = length(a);
    (size > ZERO_NORM_TOL).then(|| scaled(a, 1.0 / size))
}

/// The unit part of `a` that is square to the unit vector `axis`.
pub(crate) fn unit_beside(a: Vec3, axis: Vec3) -> Option<Vec3> {
    unit(minus(a, scaled(axis, dot(a, axis))))
}

/// A unit vector square to `axis`, which is the same for the same axis on each run.
pub(crate) fn any_across(axis: Vec3) -> Vec3 {
    let least = (0..3).fold(0, |best, i| match axis[i].abs() < axis[best].abs() {
        true => i,
        false => best,
    });
    let mut world = [0.0; 3];
    world[least] = 1.0;
    // The smallest part of a unit vector is less than 0.58, thus the difference has a length.
    unit_beside(world, axis).unwrap_or(world)
}

/// Turn `a` about the unit vector `axis` by `angle` radians (formula of Rodrigues).
pub(crate) fn turned(a: Vec3, axis: Vec3, angle: f64) -> Vec3 {
    let (sine, cosine) = angle.sin_cos();
    let along = scaled(axis, dot(a, axis) * (1.0 - cosine));
    plus(plus(scaled(a, cosine), scaled(cross(axis, a), sine)), along)
}

/// The angle from `a` to `b` about `axis`, in (-pi, pi].
pub(crate) fn signed_angle(a: Vec3, b: Vec3, axis: Vec3) -> f64 {
    dot(cross(a, b), axis).atan2(dot(a, b))
}
