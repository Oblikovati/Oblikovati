// SPDX-License-Identifier: GPL-2.0-only
//! The Bezier control points of each quad of a subdivision cage.
//!
//! The four middle points of a patch come from the corners of its quad. Each edge point is the mean
//! of the middle points at its two sides, and each corner is the mean of all middle points around
//! it. On a regular face this is the limit surface of Catmull-Clark. Around an irregular point it is
//! the approximation of Loop and Schaefer ("Approximating Catmull-Clark subdivision surfaces with
//! bicubic patches", 2008): the corners are on the limit surface, and the patches join without a
//! gap, but with a small change of the tangent plane. The surface at each side of a full crease has
//! the points of a border, thus both sides meet in a sharp edge.
use super::{SubdCage, SubdError, cage::FULL_CREASE, canonical_edge};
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

/// The border of the patches along an edge, and the directions from there across the edge.
pub(super) struct Rim {
    pub(super) places: [Point; 4],
    pub(super) across: [Point; 4],
}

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

    /// The control points along the border of the patches between two vertices, or nothing when no
    /// edge connects them.
    pub(super) fn rim(&self, from: usize, to: usize) -> Option<Rim> {
        let edge = canonical_edge(from, to);
        let faces = self.edge_faces.get(&edge)?;
        let places = [
            self.corner(from),
            self.edge(from, to),
            self.edge(to, from),
            self.corner(to),
        ];
        let first = self.inner_row(*faces.first()?, from, to);
        // The two sides of a smooth edge have one tangent plane; a sharp edge has one for each.
        let other = match faces.as_slice() {
            &[_, second] if !self.is_crease(edge) => self.inner_row(second, from, to),
            _ => places,
        };
        let across = std::array::from_fn(|at| vec3::sub(first[at], other[at]));
        Some(Rim { places, across })
    }

    /// The control points of a patch beside its border between two corners.
    fn inner_row(&self, face: usize, from: usize, to: usize) -> [Point; 4] {
        let quad = self.quads[face];
        let middle = |vertex: usize| {
            let at = quad.iter().position(|&id| id == vertex).unwrap_or(0);
            self.middles[face][at]
        };
        let side = |vertex: usize, end: usize| {
            let [a, b] = self.ends(face, vertex);
            self.edge(vertex, if a == end { b } else { a })
        };
        [side(from, to), middle(from), middle(to), side(to, from)]
    }

    fn middle_points(&self, face: usize) -> [Point; 4] {
        let quad = self.quads[face];
        std::array::from_fn(|at| {
            let weight = self.weight(face, quad[at]);
            let [own, next, far, previous] =
                [0, 1, 2, 3].map(|step| self.cage.vertices[quad[(at + step) % 4]]);
            let sum = weighted(&[(weight, own), (2.0, next), (2.0, previous), (1.0, far)]);
            vec3::scale(sum, 1.0 / (weight + 5.0))
        })
    }

    /// The number of faces around a point. The faces at a border count for the open side too, and a
    /// crease is a border for the faces at its two sides.
    fn weight(&self, face: usize, vertex: usize) -> f64 {
        let faces = self.sector(face, vertex).len();
        if self.has_border(vertex) {
            (2 * faces.max(2)) as f64
        } else {
            faces as f64
        }
    }

    /// Whether the surface at the point has more than one side. One crease ends in the smooth
    /// surface.
    fn has_border(&self, vertex: usize) -> bool {
        !self.neighbors(vertex, Self::is_open).is_empty()
            || self.neighbors(vertex, Self::is_crease).len() > 1
    }

    /// The faces around a point that connect to `face` without a crease between them.
    fn sector(&self, face: usize, vertex: usize) -> Vec<usize> {
        if !self.has_border(vertex) {
            return self.vertex_faces[vertex].clone();
        }
        let mut found = vec![face];
        let mut next = 0;
        while let Some(&face) = found.get(next) {
            for end in self.ends(face, vertex) {
                let edge = canonical_edge(vertex, end);
                if !self.is_crease(edge) {
                    let beside = self.edge_faces[&edge].iter().copied();
                    let new: Vec<_> = beside.filter(|other| !found.contains(other)).collect();
                    found.extend(new);
                }
            }
            next += 1;
        }
        found
    }

    fn is_open(&self, edge: (usize, usize)) -> bool {
        self.edge_faces[&edge].len() != 2
    }

    fn is_crease(&self, (a, b): (usize, usize)) -> bool {
        self.cage.edge_sharpness(a, b) >= FULL_CREASE
    }

    /// The control point beside `vertex` on its edge to `to`.
    fn edge(&self, vertex: usize, to: usize) -> Point {
        let edge = canonical_edge(vertex, to);
        if self.is_open(edge) || self.is_crease(edge) {
            let [own, to] = [vertex, to].map(|id| self.cage.vertices[id]);
            return vec3::scale(weighted(&[(2.0, own), (1.0, to)]), 1.0 / 3.0);
        }
        self.mean_middle(vertex, &self.edge_faces[&edge])
    }

    /// The point of the surface at a vertex.
    pub(super) fn corner(&self, vertex: usize) -> Point {
        let own = self.cage.vertices[vertex];
        if self.cage.vertex_sharpness(vertex) >= FULL_CREASE {
            return own;
        }
        let mut sides = self.neighbors(vertex, Self::is_open);
        if sides.is_empty() {
            sides = self.neighbors(vertex, Self::is_crease);
        }
        match sides.as_slice() {
            [] | [_] => self.mean_middle(vertex, &self.vertex_faces[vertex]),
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

    /// The other ends of the edges of one type at a point, in the order of their numbers.
    fn neighbors(&self, vertex: usize, is_kind: fn(&Self, (usize, usize)) -> bool) -> Vec<usize> {
        let faces = self.vertex_faces[vertex].iter();
        let ends = faces.flat_map(|&face| self.ends(face, vertex));
        let mut ends: Vec<_> = ends
            .filter(|&end| is_kind(self, canonical_edge(vertex, end)))
            .collect();
        ends.sort_unstable();
        ends.dedup();
        ends
    }

    /// The two neighbors of a point in a face around it.
    fn ends(&self, face: usize, vertex: usize) -> [usize; 2] {
        let quad = self.quads[face];
        let at = quad.iter().position(|&id| id == vertex).unwrap_or(0);
        [quad[(at + 1) % 4], quad[(at + 3) % 4]]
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
