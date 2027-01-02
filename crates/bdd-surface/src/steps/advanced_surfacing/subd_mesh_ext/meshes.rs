// SPDX-License-Identifier: GPL-2.0-only
//! Triangle meshes: how a step makes them, and what it reads from them. A step puts the triangles
//! in the part as an STL text, thus the mesh has exactly the holes and the seams that the scenario
//! names (review of #4453).

use crate::{
    steps::advanced_surfacing::{
        geometry_probe::{Point3, distance, dot, minus},
        shared::add_named_feature,
        visible_region::drawn_triangles,
    },
    world::BddWorld,
};
use serde_json::json;
use std::{collections::BTreeMap, fmt::Write};

pub(crate) type Triangle = [Point3; 3];
/// A corner of a mesh, in steps of 1e-5 cm: corners in the same place are the same corner.
type Corner = [i64; 3];

const CORNER_STEPS_PER_CM: f64 = 1e5;

/// The triangles of a grid from `low` to `high` in cm with `cells` cells along each side.
/// `height` gives Z, and only the cells for which `has_cell` is true at their middle are made.
///
/// # Example
/// `let flat = grid([0.0; 2], [10.0; 2], 20, |_, _| 0.0, |_, _| true);`
pub(crate) fn grid(
    low: [f64; 2],
    high: [f64; 2],
    cells: usize,
    height: impl Fn(f64, f64) -> f64,
    has_cell: impl Fn(f64, f64) -> bool,
) -> Vec<Triangle> {
    let at = |axis: usize, step: f64| low[axis] + (high[axis] - low[axis]) * step / cells as f64;
    let corner = |i: usize, j: usize| {
        let [x, y] = [at(0, i as f64), at(1, j as f64)];
        [x, y, height(x, y)]
    };
    let all = (0..cells).flat_map(|i| (0..cells).map(move |j| (i, j)));
    let kept = all.filter(|(i, j)| has_cell(at(0, *i as f64 + 0.5), at(1, *j as f64 + 0.5)));
    kept.flat_map(|(i, j)| {
        let [a, b] = [corner(i, j), corner(i + 1, j)];
        let [c, d] = [corner(i + 1, j + 1), corner(i, j + 1)];
        [[a, b, c], [a, c, d]]
    })
    .collect()
}

/// The text of an ASCII STL file with these triangles.
fn stl(triangles: &[Triangle]) -> String {
    let mut text = String::from("solid mesh\n");
    for corners in triangles {
        text.push_str("facet normal 0 0 0\nouter loop\n");
        for [x, y, z] in corners {
            writeln!(text, "vertex {x:.9} {y:.9} {z:.9}").expect("write to a string");
        }
        text.push_str("endloop\nendfacet\n");
    }
    text + "endsolid mesh\n"
}

/// Put a mesh with these triangles in the part.
///
/// # Example
/// `add_mesh(world, "Scan", &grid([0.0; 2], [10.0; 2], 8, |_, _| 0.0, |_, _| true));`
pub(crate) fn add_mesh(world: &mut BddWorld, name: &str, triangles: &[Triangle]) {
    let args = json!({ "path": stl(triangles), "solid": false });
    add_named_feature(world, "mesh", args, name);
}

/// The triangles of the mesh that the feature `name` made.
///
/// # Example
/// `assert_eq!(triangles_of(world, "Scan").len(), 128);`
pub(crate) fn triangles_of(world: &BddWorld, name: &str) -> Vec<Triangle> {
    drawn_triangles(world, name).concat()
}

fn corner(at: Point3) -> Corner {
    at.map(|part| (part * CORNER_STEPS_PER_CM).round() as i64)
}

/// The closed borders of a mesh, each one as its corners in their order.
///
/// # Example
/// `assert_eq!(borders(&triangles_of(world, "Scan")).len(), 1);`
pub(crate) fn borders(triangles: &[Triangle]) -> Vec<Vec<Point3>> {
    let mut open: BTreeMap<Corner, (Corner, Point3)> = BTreeMap::new();
    let mut sides: BTreeMap<[Corner; 2], Point3> = BTreeMap::new();
    for triangle in triangles {
        for index in 0..3 {
            let [start, end] = [triangle[index], triangle[(index + 1) % 3]];
            // The next triangle goes along a common side in the opposite direction.
            if sides.remove(&[corner(end), corner(start)]).is_none() {
                sides.insert([corner(start), corner(end)], start);
            }
        }
    }
    for ([start, end], at) in sides {
        open.insert(start, (end, at));
    }
    std::iter::from_fn(|| take_border(&mut open)).collect()
}

fn take_border(open: &mut BTreeMap<Corner, (Corner, Point3)>) -> Option<Vec<Point3>> {
    let mut next = *open.keys().next()?;
    let mut border = Vec::new();
    while let Some((end, at)) = open.remove(&next) {
        border.push(at);
        next = end;
    }
    Some(border)
}

/// Distance in cm from `at` to the nearest triangle.
///
/// # Example
/// `let gap = distance_to(&triangles_of(world, "Scan"), [5.0, 5.0, 1.0]);`
pub(crate) fn distance_to(triangles: &[Triangle], at: Point3) -> f64 {
    let gaps = triangles
        .iter()
        .map(|triangle| distance_to_one(triangle, at));
    gaps.fold(f64::MAX, f64::min)
}

/// The largest distance in cm from one of `points` to the mesh. A step compares thousands of points
/// with a fine mesh: with `distance_to` for each point, one step needed seven minutes (#4405).
///
/// # Example
/// `let worst = largest_distance(&triangles_of(world, "BaseSubD"), corners);`
pub(crate) fn largest_distance(
    triangles: &[Triangle],
    points: impl IntoIterator<Item = Point3>,
) -> f64 {
    let mut sorted: Vec<(f64, &Triangle)> = triangles.iter().map(|it| (low_x(it), it)).collect();
    sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
    let width = triangles.iter().map(|it| high_x(it) - low_x(it));
    let width = width.fold(0.0, f64::max);
    let gaps = points
        .into_iter()
        .map(|at| distance_to_sorted(&sorted, width, at));
    gaps.fold(0.0, f64::max)
}

/// The same value as `distance_to`, for triangles in the order of their lowest X. It goes from the
/// X of the point to both sides, and stops where all other triangles are farther.
fn distance_to_sorted(sorted: &[(f64, &Triangle)], width: f64, at: Point3) -> f64 {
    let (before, after) = sorted.split_at(sorted.partition_point(|it| it.0 < at[0]));
    let mut nearest = f64::MAX;
    for (low, triangle) in before.iter().rev() {
        if at[0] - (low + width) > nearest {
            break;
        }
        nearest = nearest.min(distance_to_one(triangle, at));
    }
    for (low, triangle) in after {
        if low - at[0] > nearest {
            break;
        }
        nearest = nearest.min(distance_to_one(triangle, at));
    }
    nearest
}

fn low_x(triangle: &Triangle) -> f64 {
    triangle.iter().map(|it| it[0]).fold(f64::MAX, f64::min)
}

fn high_x(triangle: &Triangle) -> f64 {
    triangle.iter().map(|it| it[0]).fold(f64::MIN, f64::max)
}

/// Distance to the plane of the triangle when `at` is over its inner part, or to its sides.
fn distance_to_one(triangle: &Triangle, at: Point3) -> f64 {
    let [a, b, c] = *triangle;
    let normal = cross(minus(b, a), minus(c, a));
    let length = dot(normal, normal).sqrt();
    let is_inside =
        |from: Point3, to: Point3| dot(cross(minus(to, from), minus(at, from)), normal) >= 0.0;
    if length > 0.0 && is_inside(a, b) && is_inside(b, c) && is_inside(c, a) {
        return (dot(minus(at, a), normal) / length).abs();
    }
    let sides = [[a, b], [b, c], [c, a]].map(|side| distance_to_side(side, at));
    sides.into_iter().fold(f64::MAX, f64::min)
}

fn distance_to_side([start, end]: [Point3; 2], at: Point3) -> f64 {
    let along = minus(end, start);
    let share = dot(minus(at, start), along) / dot(along, along).max(f64::MIN_POSITIVE);
    let share = share.clamp(0.0, 1.0);
    distance(
        at,
        std::array::from_fn(|axis| start[axis] + along[axis] * share),
    )
}

/// Largest angle in degrees between two triangles that are not more than `radius` cm from `at`. It is
/// small on a smooth surface, and it is large at a sharp edge.
///
/// # Example
/// `let fold = fold_near(&triangles_of(world, "BaseSubD"), [5.0, 0.0, 10.0], 0.2);`
pub(crate) fn fold_near(triangles: &[Triangle], at: Point3, radius: f64) -> f64 {
    let near = triangles
        .iter()
        .filter(|triangle| distance_to_one(triangle, at) <= radius);
    let normals: Vec<Point3> = near.filter_map(unit_normal).collect();
    let pairs = normals
        .iter()
        .flat_map(|a| normals.iter().map(move |b| dot(*a, *b)));
    pairs.fold(1.0, f64::min).acos().to_degrees()
}

fn unit_normal([a, b, c]: &Triangle) -> Option<Point3> {
    let normal = cross(minus(*b, *a), minus(*c, *a));
    let length = dot(normal, normal).sqrt();
    (length > 0.0).then(|| normal.map(|part| part / length))
}

/// The corner of the triangles that is nearest to `at`.
///
/// # Example
/// `let on_limit = nearest_corner(&triangles_of(world, "BaseSubD"), [5.0, 0.0, 10.0]);`
pub(crate) fn nearest_corner(triangles: &[Triangle], at: Point3) -> Point3 {
    let closest = |a: &Point3, b: &Point3| distance(*a, at).total_cmp(&distance(*b, at));
    let nearest = triangles.iter().flatten().copied().min_by(closest);
    nearest.unwrap_or_else(|| panic!("expected triangles near {at:?} cm, got none"))
}

/// Cross product of two vectors.
///
/// # Example
/// `let normal = cross([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);`
pub(crate) fn cross(a: Point3, b: Point3) -> Point3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(has_cell: impl Fn(f64, f64) -> bool) -> Vec<Triangle> {
        grid([0.0; 2], [10.0; 2], 10, |_, _| 0.0, has_cell)
    }

    #[test]
    fn a_hole_is_a_second_border() {
        assert_eq!(borders(&flat(|_, _| true)).len(), 1);
        let with_hole = flat(|x, y| (x - 5.0).abs() > 1.0 || (y - 5.0).abs() > 1.0);
        let mut lengths: Vec<usize> = borders(&with_hole).iter().map(Vec::len).collect();
        lengths.sort_unstable();
        assert_eq!(lengths, [8, 40]);
    }

    #[test]
    fn the_distance_goes_to_the_inner_part_and_to_the_side() {
        let triangles = flat(|_, _| true);
        assert!((distance_to(&triangles, [3.3, 4.1, 2.0]) - 2.0).abs() < 1e-12);
        assert!((distance_to(&triangles, [13.0, 5.0, 4.0]) - 5.0).abs() < 1e-12);
    }

    #[test]
    fn the_largest_distance_is_the_same_as_that_of_all_triangles() {
        let hills = |x: f64, y: f64| (x * 1.3).sin() + (y * 0.7).cos();
        let triangles = grid([0.0; 2], [10.0; 2], 10, hills, |_, _| true);
        for index in 0..60 {
            let part = f64::from(index);
            let at = [part * 0.21 - 1.0, 11.0 - part * 0.19, part * 0.07 - 2.0];
            let gap = largest_distance(&triangles, [at]);
            assert_eq!(gap, distance_to(&triangles, at), "at {at:?}");
        }
    }

    #[test]
    fn a_fold_is_the_angle_between_the_sides() {
        let roof = grid(
            [0.0; 2],
            [10.0; 2],
            10,
            |x, _| -(x - 5.0).abs(),
            |_, _| true,
        );
        assert!((fold_near(&roof, [5.0, 5.0, 0.0], 0.1) - 90.0).abs() < 1e-6);
        assert!(fold_near(&roof, [2.0, 5.0, -3.0], 0.1) < 1e-4);
        assert_eq!(nearest_corner(&roof, [5.1, 5.1, 9.0]), [5.0, 5.0, 0.0]);
    }

    #[test]
    fn the_text_has_one_facet_for_each_triangle() {
        let text = stl(&flat(|_, _| true)[..3]);
        assert!(text.starts_with("solid "));
        assert_eq!(text.matches("facet normal").count(), 3);
        assert_eq!(text.matches("vertex").count(), 9);
    }
}
