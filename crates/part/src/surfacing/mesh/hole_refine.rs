// SPDX-License-Identifier: GPL-2.0-only
//! Divides the flat triangles of a hole patch until they have the size of the triangles around the
//! hole. A patch with only the border points has no point to give it a curved shape (#4405).

use crate::{surfacing::mesh::canonical_edge, tolerances::INTEGER_ROUND_TOL};
use std::collections::{BTreeMap, BTreeSet};

/// An edge that is longer than the wanted length by this factor gets a point in its middle. The
/// diagonal of a square (1.41) stays, because the two triangles of a square cell are good.
const LONGEST_EDGE: f64 = 1.5;
/// Each pass divides the long edges in two, thus 24 passes divide an edge by 16 million.
const MAX_PASSES: usize = 24;

/// The points and the triangles of a flat patch.
pub(super) struct FlatPatch {
    pub(super) points: Vec<[f64; 2]>,
    pub(super) triangles: Vec<[usize; 3]>,
    /// The wanted length of the edges at each point. A long border edge needs large triangles
    /// beside it, because the border keeps its points.
    lengths: Vec<f64>,
}

type EdgeSides = BTreeMap<(usize, usize), Vec<usize>>;

impl FlatPatch {
    /// A patch with only the points of its border, in their order.
    ///
    /// Example: `let patch = FlatPatch::new(vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]], vec![[0, 1, 2]]);`
    pub(super) fn new(border: Vec<[f64; 2]>, triangles: Vec<[usize; 3]>) -> Self {
        let mut patch = Self {
            points: border,
            triangles,
            lengths: Vec::new(),
        };
        let count = patch.points.len();
        let side = |at: usize| patch.length((at % count, (at + 1) % count));
        patch.lengths = (0..count)
            .map(|at| (side(at + count - 1) + side(at)) / 2.0)
            .collect();
        patch
    }

    /// Refine the patch with edges that are also not much longer than `longest`.
    ///
    /// Example: `patch.refine_to(0.5);`
    pub(super) fn refine_to(&mut self, longest: f64) {
        for length in &mut self.lengths {
            *length = length.min(longest);
        }
        self.refine();
    }

    /// Add points until the edges inside the patch have about the length of the border edges near
    /// them. The border stays.
    ///
    /// Example: `patch.refine();`
    pub(super) fn refine(&mut self) {
        for _ in 0..MAX_PASSES {
            self.make_delaunay();
            if !self.divide_long_edges() {
                return;
            }
        }
        self.make_delaunay();
    }

    /// The triangles on the two sides of each edge that is not on the border.
    fn inner_edges(&self) -> EdgeSides {
        let mut sides = EdgeSides::new();
        for (at, &[a, b, c]) in self.triangles.iter().enumerate() {
            for (u, v) in [(a, b), (b, c), (c, a)] {
                sides.entry(canonical_edge(u, v)).or_default().push(at);
            }
        }
        sides.retain(|_, triangles| triangles.len() == 2);
        sides
    }

    fn length(&self, (u, v): (usize, usize)) -> f64 {
        let [a, b] = [self.points[u], self.points[v]];
        (a[0] - b[0]).hypot(a[1] - b[1])
    }

    fn wanted(&self, (u, v): (usize, usize)) -> f64 {
        (self.lengths[u] + self.lengths[v]) / 2.0
    }

    /// Divide each long edge, the longest one first. A triangle changes one time in a pass.
    fn divide_long_edges(&mut self) -> bool {
        let sides = self.inner_edges().into_iter();
        let mut long: Vec<_> = sides
            .map(|(edge, triangles)| (self.length(edge), edge, triangles))
            .filter(|(length, edge, _)| *length > self.wanted(*edge) * LONGEST_EDGE)
            .collect();
        long.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        let mut changed = BTreeSet::new();
        for (_, edge, triangles) in long {
            if triangles.iter().any(|at| changed.contains(at)) {
                continue;
            }
            self.divide(edge, &triangles);
            changed.extend(triangles);
        }
        !changed.is_empty()
    }

    fn divide(&mut self, (u, v): (usize, usize), triangles: &[usize]) {
        let [a, b] = [self.points[u], self.points[v]];
        let middle = self.points.len();
        self.points.push([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]);
        self.lengths.push(self.wanted((u, v)));
        for &at in triangles {
            let [from, to, tip] = with_edge_first(self.triangles[at], (u, v));
            self.triangles[at] = [from, middle, tip];
            self.triangles.push([middle, to, tip]);
        }
    }

    /// Turn edges until no point is in the circle of a triangle beside it (C. L. Lawson, 1977).
    fn make_delaunay(&mut self) {
        // Each turn makes the smallest angles larger, thus the passes end. The number of points
        // limits them when rounding prevents this.
        for _ in 0..self.points.len() {
            let mut changed = BTreeSet::new();
            for (edge, triangles) in self.inner_edges() {
                let is_new = triangles.iter().any(|at| changed.contains(at));
                if !is_new && self.turn_edge(edge, &triangles) {
                    changed.extend(triangles);
                }
            }
            if changed.is_empty() {
                return;
            }
        }
    }

    fn turn_edge(&mut self, edge: (usize, usize), triangles: &[usize]) -> bool {
        let [from, to, tip] = with_edge_first(self.triangles[triangles[0]], edge);
        let [_, _, other] = with_edge_first(self.triangles[triangles[1]], edge);
        if !self.is_edge_bad([from, to], [tip, other]) {
            return false;
        }
        self.triangles[triangles[0]] = [from, other, tip];
        self.triangles[triangles[1]] = [other, to, tip];
        true
    }

    /// The angles at the two tips are together more than 180 degrees. The tips and the edge then
    /// have a convex outline, thus the turned edge stays in it.
    fn is_edge_bad(&self, [from, to]: [usize; 2], tips: [usize; 2]) -> bool {
        let angle_at = |tip: usize| {
            let [a, b] = [from, to].map(|end| {
                let (end, tip) = (self.points[end], self.points[tip]);
                [end[0] - tip[0], end[1] - tip[1]]
            });
            let sine = (a[0] * b[1] - a[1] * b[0]).abs();
            [sine, a[0] * b[0] + a[1] * b[1]]
        };
        let [[sine_a, cosine_a], [sine_b, cosine_b]] = tips.map(angle_at);
        let sine_of_sum = sine_a * cosine_b + cosine_a * sine_b;
        let size = sine_a.hypot(cosine_a) * sine_b.hypot(cosine_b);
        sine_of_sum < -INTEGER_ROUND_TOL * size
    }
}

/// The corners of the triangle in their order, with the edge between the first two.
fn with_edge_first([a, b, c]: [usize; 3], edge: (usize, usize)) -> [usize; 3] {
    let turns = [[a, b, c], [b, c, a], [c, a, b]];
    let is_first = |turn: &[usize; 3]| canonical_edge(turn[0], turn[1]) == edge;
    turns.into_iter().find(is_first).unwrap_or([a, b, c])
}

#[cfg(test)]
#[path = "hole_refine_tests.rs"]
mod tests;
