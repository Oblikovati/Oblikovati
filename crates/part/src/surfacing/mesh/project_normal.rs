// SPDX-License-Identifier: GPL-2.0-only
//! A curve of degree 1 on a mesh through the places that are nearest to a source curve (#4405).
use super::{
    MeshError, TriangleMesh,
    defects::corners,
    nearest::{TriangleTree, distance_to_side, foot_on_triangle, is_over},
    project::{Rays, projected_along},
    repair_helpers::compact_mesh,
    shells::{Sides, sides},
};
use crate::{tolerances::GEOMETRIC_COINCIDENCE_TOL, vec3};

type Vec3 = [f64; 3];

/// The search for the end of a curve at the border divides its step in two as many times.
const END_SEARCH_STEPS: usize = 40;

/// The curves through the places of `mesh` that are nearest to the points of `path`. A part of the
/// path whose nearest place is only the border has no curve, and a jump to another part of the mesh
/// starts a new one.
///
/// Example: `let curves = projected_normal(&mesh, &path)?;`
pub(crate) fn projected_normal(
    mesh: &TriangleMesh,
    path: &[Vec3],
) -> Result<Vec<Vec<Vec3>>, MeshError> {
    let Some(tree) = TriangleTree::new(mesh).filter(|_| !mesh.triangles.is_empty()) else {
        return Err(MeshError::InvalidMesh("Empty mesh".into()));
    };
    let trace = Trace::new(mesh, tree);
    let curves = trace.curves(&trace.stops(path));
    match curves.is_empty() {
        false => Ok(curves),
        true => Err(MeshError::InvalidParameter(
            "Curve projects onto the mesh border only".into(),
        )),
    }
}

/// The nearest place of the mesh, and its triangle.
#[derive(Clone, Copy)]
struct Foot {
    triangle: usize,
    place: Vec3,
}

struct Trace<'a> {
    mesh: &'a TriangleMesh,
    tree: TriangleTree<'a>,
    sides: Sides,
    /// The largest distance between two points on the source: half of the mean length of the sides.
    step: f64,
}

impl<'a> Trace<'a> {
    fn new(mesh: &'a TriangleMesh, tree: TriangleTree<'a>) -> Self {
        let sides = sides(&mesh.triangles);
        let lengths = sides.keys();
        let lengths = lengths.map(|(a, b)| vec3::dist(mesh.vertices[*a], mesh.vertices[*b]));
        let step = lengths.sum::<f64>() / sides.len().max(1) as f64 / 2.0;
        Self {
            mesh,
            tree,
            sides,
            step,
        }
    }

    /// Points on the path at not more than half of the mean length of the sides of the mesh.
    fn stops(&self, path: &[Vec3]) -> Vec<Vec3> {
        let mut stops: Vec<Vec3> = path.first().copied().into_iter().collect();
        for ends in path.windows(2) {
            let count = (vec3::dist(ends[0], ends[1]) / self.step).ceil().max(1.0) as usize;
            let part = |at: usize| vec3::lerp(ends[0], ends[1], at as f64 / count as f64);
            stops.extend((1..=count).map(part));
        }
        stops
    }

    /// `None` when the mesh ends before the place below `at`.
    fn foot(&self, at: Vec3) -> Option<Foot> {
        let triangle = self.tree.nearest(at)?;
        let places = corners(self.mesh, self.mesh.triangles[triangle]);
        let place = foot_on_triangle(places, at);
        let is_inside = is_over(places, at) || !self.is_at_border(triangle, place);
        is_inside.then_some(Foot { triangle, place })
    }

    fn is_at_border(&self, triangle: usize, place: Vec3) -> bool {
        let [a, b, c] = self.mesh.triangles[triangle];
        [(a, b), (b, c), (c, a)].into_iter().any(|(from, to)| {
            let own = &self.sides[&super::canonical_edge(from, to)];
            let ends = [from, to].map(|vertex| self.mesh.vertices[vertex]);
            own.len() == 1 && distance_to_side(ends, place) <= GEOMETRIC_COINCIDENCE_TOL
        })
    }

    fn curves(&self, stops: &[Vec3]) -> Vec<Vec<Vec3>> {
        let mut curves = vec![Vec::new()];
        let mut last = self.foot(stops[0]);
        extend(&mut curves, last);
        for step in stops.windows(2) {
            let next = self.foot(step[1]);
            self.extend_over([step[0], step[1]], [last, next], &mut curves);
            last = next;
        }
        curves.retain(|curve| curve.len() > 1);
        curves
    }

    /// Continue the curves below one step on the source between two points with these feet.
    fn extend_over(&self, step: [Vec3; 2], feet: [Option<Foot>; 2], curves: &mut Vec<Vec<Vec3>>) {
        match feet {
            [Some(from), Some(to)] => self.join(curves, [from, to]),
            [Some(from), None] => self.join(curves, [from, self.end(step[0], step[1])]),
            [None, Some(to)] => {
                let start = self.end(step[1], step[0]);
                curves.push(vec![start.place]);
                self.join(curves, [start, to]);
            }
            [None, None] => {}
        }
    }

    /// The last place on the mesh between a point over the mesh and one that is not.
    fn end(&self, mut over: Vec3, mut off: Vec3) -> Foot {
        for _ in 0..END_SEARCH_STEPS {
            let middle = vec3::lerp(over, off, 0.5);
            match self.foot(middle) {
                Some(_) => over = middle,
                None => off = middle,
            }
        }
        let triangle = self.tree.nearest(over).unwrap_or_default();
        let places = corners(self.mesh, self.mesh.triangles[triangle]);
        Foot {
            triangle,
            place: foot_on_triangle(places, over),
        }
    }

    /// Continue the last curve to the next place, or start a new one there after a jump.
    fn join(&self, curves: &mut Vec<Vec<Vec3>>, [from, to]: [Foot; 2]) {
        if vec3::dist(from.place, to.place) <= GEOMETRIC_COINCIDENCE_TOL {
            return;
        }
        let way = self
            .is_near([from.place, to.place])
            .then(|| self.way(from, to));
        match way.flatten() {
            Some(way) => curves
                .last_mut()
                .into_iter()
                .for_each(|last| last.extend(&way[1..])),
            None => curves.push(vec![to.place]),
        }
    }

    /// The line between two places stays near the mesh. Else there is a gap or a deep valley
    /// between them, and one curve over it is not a curve on the mesh.
    fn is_near(&self, [from, to]: [Vec3; 2]) -> bool {
        let count = (vec3::dist(from, to) / self.step).ceil().max(1.0) as usize;
        let mut inner = (1..count).map(|at| vec3::lerp(from, to, at as f64 / count as f64));
        inner.all(|at| self.tree.distance(at) <= 2.0 * self.step)
    }

    /// The line on the mesh between two near places, in the plane with the mean normal there.
    fn way(&self, from: Foot, to: Foot) -> Option<Vec<Vec3>> {
        let ends = [from.place, to.place];
        if from.triangle == to.triangle {
            return Some(ends.to_vec());
        }
        let own = self
            .tree
            .around(&ends, vec3::dist(ends[0], ends[1]))
            .into_iter();
        let own: Vec<_> = own.map(|at| Some(self.mesh.triangles[at])).collect();
        let near = compact_mesh(&self.mesh.vertices, &own);
        let mean = vec3::add(self.normal(from.triangle), self.normal(to.triangle));
        let found = projected_along(&near, &ends, Rays::Along(mean)).into_iter();
        found.filter_map(|way| from_to(way, ends)).next()
    }

    fn normal(&self, triangle: usize) -> Vec3 {
        let [a, b, c] = corners(self.mesh, self.mesh.triangles[triangle]);
        let normal = vec3::cross(vec3::sub(b, a), vec3::sub(c, a));
        vec3::normalize(normal, f64::MIN_POSITIVE).unwrap_or_default()
    }
}

fn extend(curves: &mut [Vec<Vec3>], foot: Option<Foot>) {
    let last = curves.last_mut().into_iter();
    last.for_each(|last| last.extend(foot.map(|foot| foot.place)));
}

/// The way in the direction of the two ends, when it goes from one to the other.
fn from_to(mut way: Vec<Vec3>, [start, end]: [Vec3; 2]) -> Option<Vec<Vec3>> {
    let is_at = |place: Option<&Vec3>, at| {
        place.is_some_and(|it| vec3::dist(*it, at) <= 2.0 * GEOMETRIC_COINCIDENCE_TOL)
    };
    if is_at(way.first(), end) {
        way.reverse();
    }
    (is_at(way.first(), start) && is_at(way.last(), end)).then_some(way)
}

#[cfg(test)]
#[path = "project_normal_tests.rs"]
mod tests;
