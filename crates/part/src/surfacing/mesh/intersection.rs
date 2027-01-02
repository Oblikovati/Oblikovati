// SPDX-License-Identifier: GPL-2.0-only
//! The curves in which two meshes cross (#4405).
use super::{
    TriangleMesh,
    crossings::{close_pairs, crossing_line},
    defects::corners,
    repair::welded_places,
};
use crate::tolerances::GEOMETRIC_COINCIDENCE_TOL;
use std::collections::{BTreeMap, BTreeSet};

type Vec3 = [f64; 3];

/// The points of each curve in which two meshes cross. A closed curve ends at its start. Triangles
/// in one plane have no curve.
///
/// Example: `let curves = mesh_intersection(&mesh, &other);`
pub(crate) fn mesh_intersection(one: &TriangleMesh, other: &TriangleMesh) -> Vec<Vec<Vec3>> {
    let pairs = close_pairs(one, other).into_iter();
    let ends = pairs.filter_map(|[a, b]| {
        let first = corners(one, one.triangles[a]);
        crossing_line(first, corners(other, other.triangles[b]))
    });
    joined_lines(&ends.flatten().collect::<Vec<Vec3>>())
}

/// The curves that lines make, which join where their ends are at one place. Each two items of
/// `ends` are one line, and a curve goes in the direction of most of its lines.
///
/// Example: `let curves = joined_lines(&[a, b, b, c]);`
pub(super) fn joined_lines(ends: &[Vec3]) -> Vec<Vec<Vec3>> {
    let (numbers, places) = welded_places(ends, GEOMETRIC_COINCIDENCE_TOL);
    // Two triangles with a common side can give the same line.
    let lines = numbers.as_chunks::<2>().0.iter();
    let drawn: BTreeSet<[usize; 2]> = lines.filter(|[a, b]| a != b).copied().collect();
    let lines = drawn.iter().map(|[a, b]| (*a.min(b), *a.max(b)));
    let paths = paths(lines.collect()).into_iter();
    let paths = paths.map(|path| in_direction(path, &drawn));
    let points = |path: Vec<usize>| path.into_iter().map(|at| places[at]).collect();
    paths.map(points).collect()
}

fn in_direction(mut path: Vec<usize>, drawn: &BTreeSet<[usize; 2]>) -> Vec<usize> {
    let has = |[a, b]: [usize; 2]| i64::from(drawn.contains(&[a, b]));
    let steps = path.windows(2);
    let balance = steps.map(|it| has([it[0], it[1]]) - has([it[1], it[0]]));
    if balance.sum::<i64>() < 0 {
        path.reverse();
    }
    path
}

/// Join the lines at their ends. A path ends where other than two lines meet, thus the open paths
/// come first.
fn paths(mut lines: BTreeSet<(usize, usize)>) -> Vec<Vec<usize>> {
    let mut next: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (a, b) in &lines {
        next.entry(*a).or_default().push(*b);
        next.entry(*b).or_default().push(*a);
    }
    let ends = next.iter().filter(|(_, others)| others.len() != 2);
    let starts = ends.flat_map(|(at, others)| others.iter().map(|to| [*at, *to]));
    let mut found: Vec<Vec<usize>> = Vec::new();
    for start in starts {
        found.extend(walk(start, &next, &mut lines));
    }
    while let Some((a, b)) = lines.first().copied() {
        found.extend(walk([a, b], &next, &mut lines));
    }
    found
}

/// Go from line to line until an end or the start; `None` when another path has the first line.
fn walk(
    [start, second]: [usize; 2],
    next: &BTreeMap<usize, Vec<usize>>,
    lines: &mut BTreeSet<(usize, usize)>,
) -> Option<Vec<usize>> {
    let mut path = vec![start];
    let (mut at, mut to) = (start, second);
    while lines.remove(&(at.min(to), at.max(to))) {
        path.push(to);
        let [a, b] = next[&to][..] else {
            break;
        };
        (at, to) = (to, if a == at { b } else { a });
    }
    (path.len() > 1).then_some(path)
}

#[cfg(test)]
#[path = "intersection_tests.rs"]
mod tests;
