// SPDX-License-Identifier: GPL-2.0-only
//! Loops of a region: their direction, their nesting, and the bridges that join holes to them.

use super::{orientation::orientation, refusal};
use crate::DomainError;
use std::cmp::Ordering::{Equal, Greater, Less};

type Points = [[f64; 2]];

/// Positive for a counterclockwise loop. The first point is the origin, thus a small loop far from
/// zero keeps its digits.
pub(super) fn signed_area(points: &Points) -> f64 {
    let Some(first) = points.first() else {
        return 0.0;
    };
    let local = |p: &[f64; 2]| [p[0] - first[0], p[1] - first[1]];
    let twice: f64 = points
        .windows(2)
        .map(|pair| (local(&pair[0]), local(&pair[1])))
        .map(|(a, b)| a[0] * b[1] - b[0] * a[1])
        .sum();
    twice / 2.0
}

/// The point numbers of a loop, counterclockwise, without points that repeat their neighbour.
pub(super) fn oriented(points: &Points, first: usize) -> Vec<usize> {
    let count = points.len();
    let mut ring: Vec<usize> = (0..count)
        .filter(|at| points[*at] != points[(at + 1) % count])
        .map(|at| first + at)
        .collect();
    if signed_area(points) < 0.0 {
        ring.reverse();
    }
    ring
}

/// True when `inner` is in the closed area of `outer` and is not only a copy of its border.
pub(super) fn encloses(outer: &Points, inner: &Points) -> bool {
    let sides: Vec<_> = inner.iter().map(|point| side_of(outer, *point)).collect();
    !sides.contains(&Less) && sides.contains(&Greater)
}

/// `Greater` inside the loop, `Equal` on its border, `Less` outside.
fn side_of(ring: &Points, point: [f64; 2]) -> std::cmp::Ordering {
    let mut side = Less;
    for (at, a) in ring.iter().enumerate() {
        let b = ring[(at + 1) % ring.len()];
        let turn = orientation(*a, b, point);
        if turn == Equal && in_box(*a, b, point) {
            return Equal;
        }
        let spans = (a[1] > point[1]) != (b[1] > point[1]);
        if spans && (turn == Greater) == (b[1] > a[1]) {
            side = side.reverse();
        }
    }
    side
}

fn in_box(a: [f64; 2], b: [f64; 2], p: [f64; 2]) -> bool {
    (0..2).all(|k| a[k].min(b[k]) <= p[k] && p[k] <= a[k].max(b[k]))
}

fn sides(ring: &[usize]) -> impl Iterator<Item = [usize; 2]> + '_ {
    let next = ring.iter().cycle().skip(1);
    ring.iter().zip(next).map(|(a, b)| [*a, *b])
}

/// Two sides that cross make the inside of the region ambiguous.
pub(super) fn refuse_crossings(
    points: &Points,
    outer: &[usize],
    holes: &[Vec<usize>],
) -> Result<(), DomainError> {
    let mut all = sorted_sides(points, outer, holes);
    all.sort_by(|a, b| low_x(a).total_cmp(&low_x(b)));
    for (at, side) in all.iter().enumerate() {
        let high = side[0][0].max(side[1][0]);
        let mut near = all[at + 1..]
            .iter()
            .take_while(|other| low_x(other) <= high);
        if let Some(other) = near.find(|other| cross(side, other)) {
            let detail = format!("the sides {side:?} and {other:?} cross");
            return Err(refusal(&detail, "loops that do not cross"));
        }
    }
    Ok(())
}

fn sorted_sides(points: &Points, outer: &[usize], holes: &[Vec<usize>]) -> Vec<[[f64; 2]; 2]> {
    sides(outer)
        .chain(holes.iter().flat_map(|hole| sides(hole)))
        .map(|side| side.map(|at| points[at]))
        .collect()
}

fn low_x(side: &[[f64; 2]; 2]) -> f64 {
    side[0][0].min(side[1][0])
}

fn cross([a, b]: &[[f64; 2]; 2], [c, d]: &[[f64; 2]; 2]) -> bool {
    let apart = |a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]| {
        let turns = [orientation(a, b, c), orientation(a, b, d)];
        turns == [Greater, Less] || turns == [Less, Greater]
    };
    apart(*a, *b, *c, *d) && apart(*c, *d, *a, *b)
}

/// Join each hole to the outer loop with a bridge that goes there and back. The hole that reaches
/// farthest is first, thus no other hole is between it and the loop (D. Eberly, "Triangulation by
/// Ear Clipping").
pub(super) fn bridge_holes(
    points: &Points,
    mut ring: Vec<usize>,
    mut holes: Vec<Vec<usize>>,
) -> Result<Vec<usize>, DomainError> {
    order_holes(points, &mut holes);
    for at in 0..holes.len() {
        let bridge = visible_corner(points, &ring, &holes[at..]).ok_or_else(|| {
            let found = format!("the hole at {:?}", points[holes[at][0]]);
            refusal(&found, "a hole inside the outer loop")
        })?;
        let hole = &holes[at];
        let detour = [&hole[..], &hole[..1], &ring[bridge..=bridge]].concat();
        ring.splice(bridge + 1..bridge + 1, detour);
    }
    Ok(ring)
}

fn order_holes(points: &Points, holes: &mut [Vec<usize>]) {
    let order = |a: &usize, b: &usize| {
        let [a, b] = [points[*a], points[*b]];
        a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1]))
    };
    for hole in holes.iter_mut() {
        let far = (0..hole.len()).max_by(|a, b| order(&hole[*a], &hole[*b]));
        hole.rotate_left(far.unwrap_or(0));
    }
    holes.sort_by(|a, b| order(&b[0], &a[0]));
}

/// The nearest corner of `ring` that the first point of the first hole can see.
fn visible_corner(points: &Points, ring: &[usize], holes: &[Vec<usize>]) -> Option<usize> {
    let hole = holes.first()?;
    let from = points[hole[0]];
    let mut corners = corners_by_distance(points, ring, from);
    corners.retain(|at| {
        let corner = points[ring[*at]];
        // A hole that touches the corner goes away from it along its own first side.
        let toward = if corner == from {
            points[hole[1]]
        } else {
            from
        };
        in_corner(points, ring, *at, toward) && is_clear(points, ring, holes, [from, corner])
    });
    corners.into_iter().next()
}

fn corners_by_distance(points: &Points, ring: &[usize], from: [f64; 2]) -> Vec<usize> {
    let gap = |at: &usize| {
        let to = points[ring[*at]];
        (to[0] - from[0]).hypot(to[1] - from[1])
    };
    let mut corners: Vec<usize> = (0..ring.len()).collect();
    corners.sort_by(|a, b| gap(a).total_cmp(&gap(b)));
    corners
}

/// True when the direction from the corner to `toward` goes into the region.
fn in_corner(points: &Points, ring: &[usize], at: usize, toward: [f64; 2]) -> bool {
    let corner = points[ring[at]];
    let before = points[ring[(at + ring.len() - 1) % ring.len()]];
    let after = points[ring[(at + 1) % ring.len()]];
    let left_of_after = orientation(corner, after, toward) == Greater;
    let left_of_before = orientation(before, corner, toward) == Greater;
    match orientation(before, corner, after) {
        Less => left_of_after || left_of_before,
        _ => left_of_after && left_of_before,
    }
}

fn is_clear(
    points: &Points,
    ring: &[usize],
    holes: &[Vec<usize>],
    [from, to]: [[f64; 2]; 2],
) -> bool {
    let all = sides(ring).chain(holes.iter().flat_map(|hole| sides(hole)));
    all.map(|side| side.map(|at| points[at])).all(|side| {
        let on_end = side.iter().any(|end| *end == from || *end == to);
        let touches = |p: [f64; 2]| orientation(from, to, p) == Equal && in_box(from, to, p);
        on_end || !(cross(&[from, to], &side) || side.into_iter().any(touches))
    })
}
