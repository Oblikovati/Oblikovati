// SPDX-License-Identifier: GPL-2.0-only
//! The distance from a place to a triangle of a mesh (#4405).
use crate::vec3;

type Vec3 = [f64; 3];

/// The distance from `at` to the nearest place of a triangle.
///
/// Example: `let gap = distance_to_triangle([a, b, c], [0.0, 0.0, 1.0]);`
pub(super) fn distance_to_triangle([a, b, c]: [Vec3; 3], at: Vec3) -> f64 {
    let normal = vec3::cross(vec3::sub(b, a), vec3::sub(c, a));
    let length = vec3::dot(normal, normal).sqrt();
    let is_inside = |from: Vec3, to: Vec3| {
        vec3::dot(
            vec3::cross(vec3::sub(to, from), vec3::sub(at, from)),
            normal,
        ) >= 0.0
    };
    if length > 0.0 && is_inside(a, b) && is_inside(b, c) && is_inside(c, a) {
        return (vec3::dot(vec3::sub(at, a), normal) / length).abs();
    }
    let sides = [[a, b], [b, c], [c, a]].map(|side| distance_to_side(side, at));
    sides.into_iter().fold(f64::INFINITY, f64::min)
}

fn distance_to_side([start, end]: [Vec3; 2], at: Vec3) -> f64 {
    let along = vec3::sub(end, start);
    let share = vec3::dot(vec3::sub(at, start), along);
    let share = share / vec3::dot(along, along).max(f64::MIN_POSITIVE);
    let foot = vec3::add(start, vec3::scale(along, share.clamp(0.0, 1.0)));
    vec3::dist(at, foot)
}

#[cfg(test)]
#[path = "nearest_tests.rs"]
mod tests;
