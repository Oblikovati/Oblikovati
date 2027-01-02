// SPDX-License-Identifier: GPL-2.0-only
//! Ear clipping of one counterclockwise loop. The loop can touch itself along the bridges to holes.

use super::{orientation::orientation, refusal};
use crate::DomainError;
use std::cmp::Ordering::{Equal, Greater};

/// The corners that are left, as a ring of links.
struct Corners<'a> {
    points: &'a [[f64; 2]],
    ring: &'a [usize],
    before: Vec<usize>,
    after: Vec<usize>,
    left: usize,
    /// The corners that are not convex. Only these can be the first point in a triangle.
    inner: Vec<usize>,
}

pub(super) fn clip_ears(
    points: &[[f64; 2]],
    ring: &[usize],
) -> Result<Vec<[usize; 3]>, DomainError> {
    let mut triangles = Vec::with_capacity(ring.len().saturating_sub(2));
    let mut corners = Corners::of_ring(points, ring);
    let mut at = 0;
    while corners.left > 2 {
        at = corners.clip_one(at, &mut triangles)?;
    }
    Ok(triangles)
}

impl<'a> Corners<'a> {
    fn of_ring(points: &'a [[f64; 2]], ring: &'a [usize]) -> Self {
        let count = ring.len();
        Self {
            points,
            ring,
            before: (0..count).map(|at| (at + count - 1) % count).collect(),
            after: (0..count).map(|at| (at + 1) % count).collect(),
            left: count,
            inner: (0..count).collect(),
        }
    }

    fn clip_one(
        &mut self,
        at: usize,
        triangles: &mut Vec<[usize; 3]>,
    ) -> Result<usize, DomainError> {
        let Some(ear) = self.next_ear(at) else {
            return self.drop_flat_corner(at).ok_or_else(|| {
                let found = format!("{} corners at {:?}", self.left, self.point(at));
                refusal(&found, "a simple loop")
            });
        };
        triangles.push(self.triangle(ear).map(|corner| self.ring[corner]));
        // The step past the neighbour spreads the ears, thus fewer triangles are thin.
        let next = self.remove(ear);
        Ok(self.after[next])
    }

    fn point(&self, corner: usize) -> [f64; 2] {
        self.points[self.ring[corner]]
    }

    fn triangle(&self, at: usize) -> [usize; 3] {
        [self.before[at], at, self.after[at]]
    }

    fn walk(&self, from: usize) -> impl Iterator<Item = usize> + '_ {
        std::iter::successors(Some(from), |at| Some(self.after[*at])).take(self.left)
    }

    fn turn(&self, at: usize) -> std::cmp::Ordering {
        let [a, b, c] = self.triangle(at).map(|corner| self.point(corner));
        orientation(a, b, c)
    }

    fn next_ear(&mut self, from: usize) -> Option<usize> {
        // A corner that is convex stays convex when its neighbour goes.
        let mut inner = std::mem::take(&mut self.inner);
        inner.retain(|at| self.is_left(*at) && self.turn(*at) != Greater);
        self.inner = inner;
        self.walk(from)
            .find(|at| self.turn(*at) == Greater && self.is_empty(*at))
    }

    /// True until the corner is cut: a cut corner has no link to itself.
    fn is_left(&self, at: usize) -> bool {
        self.after[self.before[at]] == at
    }

    fn is_empty(&self, at: usize) -> bool {
        let triangle = self.triangle(at).map(|corner| self.point(corner));
        let [a, b, c] = triangle;
        let inside = |p: [f64; 2]| {
            [[a, b], [b, c], [c, a]]
                .iter()
                .all(|[from, to]| orientation(*from, *to, p).is_ge())
        };
        let mut inner = self.inner.iter().map(|corner| self.point(*corner));
        !inner.any(|p| !triangle.contains(&p) && inside(p))
    }

    /// A corner on the line of its neighbours has no area, thus the region stays covered.
    fn drop_flat_corner(&mut self, from: usize) -> Option<usize> {
        let flat = self.walk(from).find(|at| self.turn(*at) == Equal)?;
        Some(self.remove(flat))
    }

    /// Take a corner out and give the corner after it.
    fn remove(&mut self, at: usize) -> usize {
        let [before, _, after] = self.triangle(at);
        self.after[before] = after;
        self.before[after] = before;
        self.left -= 1;
        after
    }
}
