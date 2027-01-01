// SPDX-License-Identifier: GPL-2.0-only
//! Where two triangles go through each other (#4405).
use super::{TriangleMesh, defects::corners};
use crate::vec3;

type Vec3 = [f64; 3];

/// The two triangles of each pair that can touch: their boxes have common places. The pairs have the
/// order of the smallest X.
///
/// Example: `let near = close_pairs(&boxes_a, &boxes_b);`
pub(super) fn close_pairs(one: &TriangleMesh, other: &TriangleMesh) -> Vec<[usize; 2]> {
    let (ones, others) = (boxes(one), boxes(other));
    let (mut pairs, mut start) = (Vec::new(), 0);
    let widest = others.iter().map(|(_, [low, high])| high[0] - low[0]);
    let widest = widest.fold(0.0, f64::max);
    for (index, [low, high]) in &ones {
        let is_before = |(_, [at, _]): &&(usize, [Vec3; 2])| at[0] < low[0] - widest;
        start += others[start..].iter().take_while(is_before).count();
        let near = others[start..]
            .iter()
            .take_while(|(_, [at, _])| at[0] <= high[0]);
        let near = near.filter(|(_, [from, to])| {
            (0..3).all(|axis| from[axis] <= high[axis] && to[axis] >= low[axis])
        });
        pairs.extend(near.map(|(found, _)| [*index, *found]));
    }
    pairs
}

fn boxes(mesh: &TriangleMesh) -> Vec<(usize, [Vec3; 2])> {
    let limits = |triangle: &[usize; 3]| {
        let [a, b, c] = corners(mesh, *triangle);
        let limit = |pick: fn(f64, f64) -> f64| -> Vec3 {
            std::array::from_fn(|axis| pick(pick(a[axis], b[axis]), c[axis]))
        };
        [limit(f64::min), limit(f64::max)]
    };
    let mut boxes: Vec<_> = mesh.triangles.iter().map(limits).enumerate().collect();
    boxes.sort_by(|a, b| a.1[0][0].total_cmp(&b.1[0][0]).then(a.0.cmp(&b.0)));
    boxes
}

/// The line in which two triangles cross. Triangles in one plane, and triangles that only touch,
/// have no line.
///
/// Example: `let line = crossing_line(first, second); // Some([start, end])`
pub(super) fn crossing_line(one: [Vec3; 3], other: [Vec3; 3]) -> Option<[Vec3; 2]> {
    let [first, second] = [cut(one, other)?, cut(other, one)?];
    let along = vec3::sub(first[1], first[0]);
    let size = vec3::dot(along, along);
    if size == 0.0 {
        return None;
    }
    let share = |at: Vec3| vec3::dot(vec3::sub(at, first[0]), along) / size;
    let [a, b] = second.map(share);
    let [start, end] = [a.min(b).max(0.0), a.max(b).min(1.0)];
    let place = |share: f64| vec3::add(first[0], vec3::scale(along, share));
    (end > start).then(|| [place(start), place(end)])
}

/// The line in which the plane of `by` cuts `triangle`. A vertex in the plane belongs to the side of
/// the normal, thus a triangle has no crossed side or two.
fn cut(triangle: [Vec3; 3], by: [Vec3; 3]) -> Option<[Vec3; 2]> {
    let normal = vec3::cross(vec3::sub(by[1], by[0]), vec3::sub(by[2], by[0]));
    let heights = triangle.map(|at| vec3::dot(vec3::sub(at, by[0]), normal));
    let sides = [(0, 1), (1, 2), (2, 0)].into_iter();
    let mut crossed = sides.filter(|(a, b)| (heights[*a] < 0.0) != (heights[*b] < 0.0));
    let place = |(a, b): (usize, usize)| {
        // The same vertex comes first in both triangles of a side, thus both give the same place.
        let (a, b) = if triangle[a] <= triangle[b] {
            (a, b)
        } else {
            (b, a)
        };
        let share = heights[a] / (heights[a] - heights[b]);
        let way = vec3::sub(triangle[b], triangle[a]);
        vec3::add(triangle[a], vec3::scale(way, share))
    };
    Some([place(crossed.next()?), place(crossed.next()?)])
}

/// One place for each pair of triangles that cross each other and have no common vertex.
///
/// Example: `assert!(crossing_places(&sheet).is_empty());`
pub(super) fn crossing_places(mesh: &TriangleMesh) -> Vec<Vec3> {
    let is_apart = |[a, b]: &[usize; 2]| {
        let other = mesh.triangles[*b];
        a < b && !mesh.triangles[*a].iter().any(|at| other.contains(at))
    };
    let middle = |pair: [usize; 2]| {
        let [one, other] = pair.map(|at| corners(mesh, mesh.triangles[at]));
        let [start, end] = crossing_line(one, other)?;
        Some(vec3::scale(vec3::add(start, end), 0.5))
    };
    let pairs = close_pairs(mesh, mesh).into_iter();
    pairs.filter(is_apart).filter_map(middle).collect()
}

#[cfg(test)]
#[path = "crossings_tests.rs"]
mod tests;
