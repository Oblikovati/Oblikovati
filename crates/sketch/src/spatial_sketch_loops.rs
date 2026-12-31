// SPDX-License-Identifier: GPL-2.0-only
//! The closed loops of a 3D sketch, in the order of the index of `sketch3d.profiles` (#4430).

use super::SpatialSketch;
use crate::{sketch::SketchEntityId, tolerances::DIRECTION_TOL};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) type PointLinks = BTreeMap<SketchEntityId, Vec<SketchEntityId>>;

/// One closed loop of straight lines, or one circle.
#[derive(Clone, Debug, PartialEq)]
pub struct SpatialSketchLoop {
    /// The curves in the order of the boundary; `true` when the boundary goes from end to start.
    pub boundary: Vec<(SketchEntityId, bool)>,
    pub area: f64,
    pub normal: [f64; 3],
    pub vertices: usize,
}

impl SpatialSketch {
    /// The closed loops of this sketch: first the loops of straight lines, and then the circles.
    /// Construction curves do not make a loop. The position of a loop is its `profileIndex` in the
    /// API.
    ///
    /// # Example
    /// ```ignore
    /// let first = sketch.closed_loops().into_iter().next();
    /// ```
    pub fn closed_loops(&self) -> Vec<SpatialSketchLoop> {
        let links = line_adjacency(self);
        let lines = self.lines().iter().filter(|line| !line.construction);
        let lines = lines.map(|line| (line.endpoints, line.id)).collect();
        let mut visited = BTreeSet::new();
        let mut loops = Vec::new();
        for &start in links.keys() {
            if !visited.contains(&start) {
                loops.extend(self.line_loop(start, (&links, &lines), &mut visited));
            }
        }
        let circles = self.circles().iter().filter(|circle| !circle.construction);
        loops.extend(circles.map(|circle| SpatialSketchLoop {
            boundary: vec![(circle.id, false)],
            area: std::f64::consts::PI * circle.radius * circle.radius,
            normal: circle.normal,
            vertices: 1,
        }));
        loops
    }

    fn line_loop(
        &self,
        start: SketchEntityId,
        (links, lines): (&PointLinks, &BTreeMap<[SketchEntityId; 2], SketchEntityId>),
        visited: &mut BTreeSet<SketchEntityId>,
    ) -> Option<SpatialSketchLoop> {
        let order = walk_closed_cycle(start, links, visited)?;
        let corners = order.iter().map(|id| Some(self.point(*id)?.position));
        let corners: Vec<[f64; 3]> = corners.collect::<Option<_>>()?;
        let double = polygon_area_vector(&corners);
        let size = double.iter().map(|it| it * it).sum::<f64>().sqrt();
        let sides = (0..order.len()).map(|i| [order[i], order[(i + 1) % order.len()]]);
        let sides = sides.map(|side| directed_line(lines, side));
        (size > DIRECTION_TOL).then_some(SpatialSketchLoop {
            boundary: sides.collect::<Option<_>>()?,
            area: size * 0.5,
            normal: double.map(|it| it / size),
            vertices: corners.len(),
        })
    }
}

fn directed_line(
    lines: &BTreeMap<[SketchEntityId; 2], SketchEntityId>,
    [from, to]: [SketchEntityId; 2],
) -> Option<(SketchEntityId, bool)> {
    let forward = lines.get(&[from, to]).map(|id| (*id, false));
    forward.or_else(|| lines.get(&[to, from]).map(|id| (*id, true)))
}

pub(crate) fn line_adjacency(sketch: &SpatialSketch) -> PointLinks {
    let mut links = PointLinks::new();
    for line in sketch.lines().iter().filter(|line| !line.construction) {
        let [start, end] = line.endpoints;
        links.entry(start).or_default().push(end);
        links.entry(end).or_default().push(start);
    }
    links
}

/// The points of the closed loop through `start`, or none when a point has not two lines.
pub(crate) fn walk_closed_cycle(
    start: SketchEntityId,
    links: &PointLinks,
    visited: &mut BTreeSet<SketchEntityId>,
) -> Option<Vec<SketchEntityId>> {
    let (mut order, mut at, mut before) = (Vec::new(), start, None);
    while visited.insert(at) {
        order.push(at);
        let near = links.get(&at).filter(|near| near.len() == 2)?;
        let next = near[usize::from(Some(near[0]) == before)];
        (before, at) = (Some(at), next);
        if at == start {
            return (order.len() >= 3).then_some(order);
        }
    }
    None
}

/// The normal of a polygon; its length is two times the area.
pub(crate) fn polygon_area_vector(corners: &[[f64; 3]]) -> [f64; 3] {
    let from_first = |at: [f64; 3]| crate::vec3::sub(at, corners[0]);
    corners.windows(2).skip(1).fold([0.0; 3], |sum, side| {
        let part = crate::vec3::cross(from_first(side[0]), from_first(side[1]));
        std::array::from_fn(|axis| sum[axis] + part[axis])
    })
}

#[cfg(test)]
#[path = "spatial_sketch_loops_tests.rs"]
mod tests;
