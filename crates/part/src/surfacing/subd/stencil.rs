// SPDX-License-Identifier: GPL-2.0-only
//! The 4 x 4 control points of a regular face of a subdivision cage, also at an open border.
use super::{SubdCage, canonical_edge};
use std::collections::{BTreeMap, BTreeSet};

type Point = [f64; 3];
pub(super) type Stencil = [[Point; 4]; 4];

/// The other side of an edge of a face: nothing, or the two far vertices of a quad.
#[derive(Clone, Copy)]
enum Side {
    Border,
    Quad([usize; 2]),
}

pub(super) struct HalfEdgeTopology {
    half_edge_to_face: BTreeMap<(usize, usize), usize>,
    edge_face_count: BTreeMap<(usize, usize), usize>,
    vertex_face_count: Vec<usize>,
    vertex_neighbors: Vec<BTreeSet<usize>>,
}

impl HalfEdgeTopology {
    pub(super) fn build(cage: &SubdCage) -> Self {
        let v_count = cage.vertices.len();
        let mut half_edge_to_face = BTreeMap::new();
        let mut edge_face_count = BTreeMap::new();
        let mut vertex_face_count = vec![0usize; v_count];
        let mut vertex_neighbors = vec![BTreeSet::new(); v_count];

        for (fi, face) in cage.faces.iter().enumerate() {
            let k = face.len();
            for i in 0..k {
                let u = face[i];
                let v = face[(i + 1) % k];
                half_edge_to_face.insert((u, v), fi);
                *edge_face_count.entry(canonical_edge(u, v)).or_insert(0) += 1;
                vertex_face_count[u] += 1;
                vertex_neighbors[u].insert(v);
                vertex_neighbors[v].insert(u);
            }
        }
        Self {
            half_edge_to_face,
            edge_face_count,
            vertex_face_count,
            vertex_neighbors,
        }
    }

    /// An interior vertex with four faces, or a border vertex with two faces or one.
    fn is_regular_vertex(&self, v: usize) -> bool {
        let neighbors = &self.vertex_neighbors[v];
        let faces_at = |nb: &usize| self.edge_face_count.get(&canonical_edge(v, *nb));
        let border = neighbors
            .iter()
            .filter(|nb| faces_at(nb) == Some(&1))
            .count();
        let shared = neighbors
            .iter()
            .filter(|nb| faces_at(nb) == Some(&2))
            .count();
        matches!(
            (self.vertex_face_count[v], shared, border),
            (4, 4, 0) | (2, 1, 2) | (1, 0, 2)
        ) && shared + border == neighbors.len()
    }

    fn quad_after_edge(&self, cage: &SubdCage, u: usize, v: usize) -> Option<(usize, usize)> {
        let fi = *self.half_edge_to_face.get(&(u, v))?;
        let face = &cage.faces[fi];
        if face.len() != 4 {
            return None;
        }
        let pos = face.iter().position(|&x| x == u)?;
        if face[(pos + 1) % 4] != v {
            return None;
        }
        Some((face[(pos + 2) % 4], face[(pos + 3) % 4]))
    }

    /// The 4 x 4 control points of a regular face, or `None` for an irregular face.
    ///
    /// Example: `let points = HalfEdgeTopology::build(&cage).regular_stencil(&cage, 0);`
    pub(super) fn regular_stencil(&self, cage: &SubdCage, face: usize) -> Option<Stencil> {
        let quad: [usize; 4] = cage.faces[face].as_slice().try_into().ok()?;
        if !quad.iter().all(|&v| self.is_regular_vertex(v)) {
            return None;
        }
        let mut sides = [Side::Border; 4];
        for (at, side) in sides.iter_mut().enumerate() {
            *side = self.side(cage, quad[at], quad[(at + 1) % 4])?;
        }
        self.stencil_points(cage, quad, sides)
    }

    fn stencil_points(
        &self,
        cage: &SubdCage,
        quad: [usize; 4],
        sides: [Side; 4],
    ) -> Option<Stencil> {
        let q = quad.map(|v| cage.vertices[v]);
        let s = side_points(cage, q, sides);
        let mut c = [[0.0; 3]; 4];
        for (at, corner) in c.iter_mut().enumerate() {
            let before = (at + 3) % 4;
            *corner = match (sides[before], sides[at]) {
                (Side::Quad([_, from]), Side::Quad([to, _])) => {
                    self.corner(cage, [quad[at], from, to])?
                }
                (_, Side::Border) => mirrored(s[before][1], s[before][0]),
                (Side::Border, _) => mirrored(s[at][0], s[at][1]),
            };
        }
        Some([
            [c[0], s[3][1], s[3][0], c[3]],
            [s[0][0], q[0], q[3], s[2][1]],
            [s[0][1], q[1], q[2], s[2][0]],
            [c[1], s[1][0], s[1][1], c[2]],
        ])
    }

    /// The far point of the quad that touches the face only at a corner.
    fn corner(&self, cage: &SubdCage, [at, from, to]: [usize; 3]) -> Option<Point> {
        let (far, closing) = self.quad_after_edge(cage, at, from)?;
        (closing == to).then(|| cage.vertices[far])
    }

    /// What is on the other side of the edge `from`-`to`; `None` when it is not a quad.
    fn side(&self, cage: &SubdCage, from: usize, to: usize) -> Option<Side> {
        if self.edge_face_count.get(&canonical_edge(from, to)) == Some(&1) {
            return Some(Side::Border);
        }
        let (near_from, near_to) = self.quad_after_edge(cage, to, from)?;
        Some(Side::Quad([near_from, near_to]))
    }
}

/// The point outside the border that makes the border rule of Catmull-Clark (a cubic curve
/// through fixed corners) equal to the rule of an interior face.
fn mirrored(border: Point, inside: Point) -> Point {
    std::array::from_fn(|axis| 2.0 * border[axis] - inside[axis])
}

/// The two points outside each side of the face `q`.
fn side_points(cage: &SubdCage, q: [Point; 4], sides: [Side; 4]) -> [[Point; 2]; 4] {
    std::array::from_fn(|at| match sides[at] {
        Side::Quad(near) => near.map(|v| cage.vertices[v]),
        Side::Border => [
            mirrored(q[at], q[(at + 3) % 4]),
            mirrored(q[(at + 1) % 4], q[(at + 2) % 4]),
        ],
    })
}
