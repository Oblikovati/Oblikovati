// SPDX-License-Identifier: GPL-2.0-only
//! The Bezier control points of each quad of a subdivision cage.
//!
//! The four middle points of a patch come from the corners of its quad. Each edge point is the mean
//! of the middle points at its two sides, and each corner is the mean of all middle points around
//! it. On a regular face this is the limit surface of Catmull-Clark. Around an irregular point it is
//! the approximation of Loop and Schaefer ("Approximating Catmull-Clark subdivision surfaces with
//! bicubic patches", 2008): the corners are on the limit surface, and the patches join without a
//! gap, but with a small change of the tangent plane.
use super::{SubdCage, SubdError, canonical_edge};
use crate::vec3;
use std::collections::BTreeMap;

type Point = [f64; 3];

/// Points in the order `[u][v]`: u goes from corner 0 to 1 of the quad, v from corner 0 to 3.
pub(super) type BezierNet = [[Point; 4]; 4];

/// Position of each corner of the quad, with the steps to the inside along its two edges.
const CORNERS: [([usize; 2], [isize; 2], [isize; 2]); 4] = [
    ([0, 0], [1, 0], [0, 1]),
    ([3, 0], [0, 1], [-1, 0]),
    ([3, 3], [-1, 0], [0, -1]),
    ([0, 3], [0, -1], [1, 0]),
];

pub(super) struct PatchPoints<'a> {
    cage: &'a SubdCage,
    quads: Vec<[usize; 4]>,
    edge_faces: BTreeMap<(usize, usize), Vec<usize>>,
    vertex_faces: Vec<Vec<usize>>,
    /// For each face, the middle point that belongs to each of its corners.
    middles: Vec<[Point; 4]>,
}

impl<'a> PatchPoints<'a> {
    /// Refuses a face that is not a quad; one level of subdivision makes quads of all faces.
    pub(super) fn new(cage: &'a SubdCage) -> Result<Self, SubdError> {
        let quads: Vec<_> = cage
            .faces
            .iter()
            .enumerate()
            .map(quad)
            .collect::<Result<_, _>>()?;
        let (edge_faces, vertex_faces) = build_quad_adjacency(&quads, cage.vertices.len());
        let mut points = Self {
            cage,
            quads,
            edge_faces,
            vertex_faces,
            middles: Vec::new(),
        };
        points.middles = (0..points.quads.len())
            .map(|f| points.middle_points(f))
            .collect();
        Ok(points)
    }
}

type QuadAdjacency = (BTreeMap<(usize, usize), Vec<usize>>, Vec<Vec<usize>>);

fn build_quad_adjacency(quads: &[[usize; 4]], v_count: usize) -> QuadAdjacency {
    let mut edge_faces = BTreeMap::<_, Vec<usize>>::new();
    let mut vertex_faces = vec![Vec::new(); v_count];
    for (face, q) in quads.iter().enumerate() {
        for at in 0..4 {
            edge_faces
                .entry(canonical_edge(q[at], q[(at + 1) % 4]))
                .or_default()
                .push(face);
            vertex_faces[q[at]].push(face);
        }
    }
    (edge_faces, vertex_faces)
}

impl<'a> PatchPoints<'a> {
    /// The nets of all faces, in the order of the cage.
    pub(super) fn nets(&self) -> impl Iterator<Item = BezierNet> + '_ {
        (0..self.quads.len()).map(|face| self.net(face))
    }

    fn net(&self, face: usize) -> BezierNet {
        let quad = self.quads[face];
        let mut net = [[[0.0; 3]; 4]; 4];
        for (at, (corner, next, previous)) in CORNERS.into_iter().enumerate() {
            let step =
                |by: [isize; 2]| [0, 1].map(|axis| corner[axis].saturating_add_signed(by[axis]));
            let mut set = |[u, v]: [usize; 2], point| net[u][v] = point;
            set(corner, self.corner(quad[at]));
            set(step(next), self.edge(quad[at], quad[(at + 1) % 4]));
            set(step(previous), self.edge(quad[at], quad[(at + 3) % 4]));
            set(
                step([next[0] + previous[0], next[1] + previous[1]]),
                self.middles[face][at],
            );
        }
        net
    }

    fn middle_points(&self, face: usize) -> [Point; 4] {
        let quad = self.quads[face];
        std::array::from_fn(|at| {
            let weight = self.weight(quad[at]);
            let [own, next, far, previous] =
                [0, 1, 2, 3].map(|step| self.cage.vertices[quad[(at + step) % 4]]);
            let sum = weighted(&[(weight, own), (2.0, next), (2.0, previous), (1.0, far)]);
            vec3::scale(sum, 1.0 / (weight + 5.0))
        })
    }

    /// The number of faces around a point. The faces at a border count for the open side too.
    fn weight(&self, vertex: usize) -> f64 {
        let faces = self.vertex_faces[vertex].len();
        if self.border_neighbors(vertex).is_empty() {
            faces as f64
        } else {
            (2 * faces.max(2)) as f64
        }
    }

    /// The control point beside `vertex` on its edge to `to`.
    fn edge(&self, vertex: usize, to: usize) -> Point {
        let faces = &self.edge_faces[&canonical_edge(vertex, to)];
        if faces.len() != 2 {
            let [own, to] = [vertex, to].map(|id| self.cage.vertices[id]);
            return vec3::scale(weighted(&[(2.0, own), (1.0, to)]), 1.0 / 3.0);
        }
        self.mean_middle(vertex, faces)
    }

    fn corner(&self, vertex: usize) -> Point {
        let own = self.cage.vertices[vertex];
        match self.border_neighbors(vertex).as_slice() {
            [] => self.mean_middle(vertex, &self.vertex_faces[vertex]),
            // A corner of the border with only one face stays at its place.
            &[a, b] if self.vertex_faces[vertex].len() > 1 => {
                let [a, b] = [a, b].map(|id| self.cage.vertices[id]);
                vec3::scale(weighted(&[(1.0, a), (4.0, own), (1.0, b)]), 1.0 / 6.0)
            }
            _ => own,
        }
    }

    fn mean_middle(&self, vertex: usize, faces: &[usize]) -> Point {
        let middles = faces.iter().filter_map(|&face| {
            let at = self.quads[face].iter().position(|&id| id == vertex)?;
            Some((1.0, self.middles[face][at]))
        });
        let middles: Vec<_> = middles.collect();
        vec3::scale(weighted(&middles), 1.0 / middles.len() as f64)
    }

    /// The other ends of the border edges at a point, in the order of their numbers.
    fn border_neighbors(&self, vertex: usize) -> Vec<usize> {
        let mut ends = Vec::new();
        for &face in &self.vertex_faces[vertex] {
            let quad = self.quads[face];
            let Some(at) = quad.iter().position(|&id| id == vertex) else {
                continue;
            };
            let sides = [quad[(at + 1) % 4], quad[(at + 3) % 4]];
            ends.extend(
                sides
                    .into_iter()
                    .filter(|&end| self.edge_faces[&canonical_edge(vertex, end)].len() != 2),
            );
        }
        ends.sort_unstable();
        ends.dedup();
        ends
    }
}

fn quad((face, corners): (usize, &Vec<usize>)) -> Result<[usize; 4], SubdError> {
    corners
        .as_slice()
        .try_into()
        .map_err(|_| SubdError::NotAQuad {
            face,
            corners: corners.len(),
        })
}

fn weighted(points: &[(f64, Point)]) -> Point {
    let add = |sum, &(weight, point): &(f64, Point)| vec3::add(sum, vec3::scale(point, weight));
    points.iter().fold([0.0; 3], add)
}
