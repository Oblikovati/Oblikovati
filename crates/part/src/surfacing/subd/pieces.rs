// SPDX-License-Identifier: GPL-2.0-only
//! Parts of a cage: some of its faces, its separate pieces, and a cut along edges (#4405).
use super::{
    SubdCage, SubdError,
    borders::face_edges,
    canonical_edge,
    chains::{Edge, refused},
};
use std::collections::BTreeSet;

type Edges = BTreeSet<(usize, usize)>;

impl SubdCage {
    /// One cage of several. The vertices and faces of each keep their order, one cage after the
    /// other.
    ///
    /// Example: `let both = SubdCage::joined(&[left, right]);`
    pub(crate) fn joined(cages: &[SubdCage]) -> SubdCage {
        let mut all = SubdCage {
            vertices: Vec::new(),
            faces: Vec::new(),
            edge_creases: Default::default(),
            vertex_creases: Default::default(),
        };
        cages.iter().for_each(|cage| all.append(cage));
        all
    }

    /// Add another cage, whose vertices get the next numbers.
    fn append(&mut self, cage: &SubdCage) {
        let first = self.vertices.len();
        self.vertices.extend(&cage.vertices);
        let faces = cage.faces.iter();
        let faces = faces.map(|face| face.iter().map(|at| at + first).collect());
        self.faces.extend(faces);
        let edges = cage.edge_creases.iter();
        let edges = edges.map(|((a, b), sharp)| ((a + first, b + first), *sharp));
        self.edge_creases.extend(edges);
        let points = cage.vertex_creases.iter();
        let points = points.map(|(at, sharp)| (at + first, *sharp));
        self.vertex_creases.extend(points);
    }

    /// A cage of the selected faces only. An edge that becomes a border loses its crease.
    ///
    /// Example: `let part = cage.only_faces(&[0, 1])?;`
    pub(crate) fn only_faces(&self, faces: &[usize]) -> Result<SubdCage, SubdError> {
        let kept = self.checked_faces(faces)?;
        self.with_kept_faces(&kept)
    }

    /// The cage without the selected faces.
    ///
    /// Example: `let open = cage.without_faces(&[4])?;`
    pub(crate) fn without_faces(&self, faces: &[usize]) -> Result<SubdCage, SubdError> {
        let removed = self.checked_faces(faces)?;
        let all: BTreeSet<usize> = (0..self.faces.len()).collect();
        let kept: BTreeSet<usize> = all.difference(&removed).copied().collect();
        if kept.is_empty() {
            let reason = format!("all {} faces are selected, expected less", all.len());
            return Err(refused(reason));
        }
        self.with_kept_faces(&kept)
    }

    fn with_kept_faces(&self, kept: &BTreeSet<usize>) -> Result<SubdCage, SubdError> {
        let before = self.border_keys();
        let faces = kept.iter().map(|face| self.faces[*face].clone());
        let mut made = self.clone();
        made.faces = faces.collect();
        let opened: Edges = made.border_keys().difference(&before).copied().collect();
        made.edge_creases.retain(|edge, _| !opened.contains(edge));
        let faces = made.faces.clone();
        let made = made.with_faces(faces)?;
        made.check_fans().map(|()| made)
    }

    /// Give the selected edges this sharpness, from 0 (smooth) to 1.
    ///
    /// Example: `let made = cage.creased(&[[0, 1]], 1.0)?;`
    pub(crate) fn creased(&self, edges: &[Edge], sharpness: f64) -> Result<SubdCage, SubdError> {
        let mut made = self.clone();
        for [a, b] in edges {
            made.edge_creases.insert(canonical_edge(*a, *b), sharpness);
        }
        made.edge_creases.retain(|_, sharp| *sharp != 0.0);
        made.validate().map(|()| made)
    }

    fn border_keys(&self) -> Edges {
        let border = self.border().into_iter();
        border.map(|[a, b]| canonical_edge(a, b)).collect()
    }

    /// The faces of each separate piece of the cage, in the order of their first face.
    pub(crate) fn pieces(&self) -> Vec<Vec<usize>> {
        self.face_groups(&(0..self.faces.len()).collect())
    }

    /// Cut the cage along the selected edges. Each cut edge becomes two edges of the border.
    ///
    /// Example: `let open = cage.unwelded(&[[0, 1], [1, 2]])?;`
    pub(crate) fn unwelded(&self, edges: &[Edge]) -> Result<SubdCage, SubdError> {
        let cut: Edges = edges.iter().map(|[a, b]| canonical_edge(*a, *b)).collect();
        let cut: Edges = cut.difference(&self.border_keys()).copied().collect();
        let mut made = self.clone();
        let vertices: BTreeSet<usize> = cut.iter().flat_map(|(a, b)| [*a, *b]).collect();
        for vertex in vertices {
            for fan in self.fans_at(vertex, &cut).into_iter().skip(1) {
                made.split_off(vertex, &fan);
            }
        }
        if made.vertices.len() == self.vertices.len() {
            return Err(refused(format!(
                "edges {edges:?} open nothing, expected a closed chain, a chain from the border, or two connected edges"
            )));
        }
        made.take_creases_of(self, &cut);
        let faces = made.faces.clone();
        made.with_faces(faces)
    }

    /// The faces around a vertex in groups that the cut edges separate.
    fn fans_at(&self, vertex: usize, cut: &Edges) -> Vec<Vec<usize>> {
        let all = self.faces.iter().enumerate();
        let around = all.filter(|(_, face)| face.contains(&vertex));
        let mut rest: Vec<usize> = around.map(|(at, _)| at).collect();
        let edges = |face: usize| self.whole_edges(face, vertex, cut);
        let mut fans = Vec::new();
        while !rest.is_empty() {
            let mut fan = vec![rest.remove(0)];
            let mut at = 0;
            while at < fan.len() {
                let own = edges(fan[at]);
                let is_beside = |face: &mut usize| edges(*face).iter().any(|it| own.contains(it));
                fan.extend(rest.extract_if(.., is_beside));
                at += 1;
            }
            fans.push(fan);
        }
        fans
    }

    /// The edges of a face at a vertex that are not cut.
    fn whole_edges(&self, face: usize, vertex: usize, cut: &Edges) -> Vec<(usize, usize)> {
        let edges = face_edges(&self.faces[face]).filter(|edge| edge.contains(&vertex));
        let edges = edges.map(|[a, b]| canonical_edge(a, b));
        edges.filter(|edge| !cut.contains(edge)).collect()
    }

    /// Give some faces their own copy of a vertex.
    fn split_off(&mut self, vertex: usize, faces: &[usize]) {
        let made = self.vertices.len();
        self.vertices.push(self.vertices[vertex]);
        if let Some(sharp) = self.vertex_creases.get(&vertex).copied() {
            self.vertex_creases.insert(made, sharp);
        }
        for face in faces {
            let corners = self.faces[*face].iter_mut();
            corners
                .filter(|corner| **corner == vertex)
                .for_each(|corner| *corner = made);
        }
    }

    /// The creases of `source`, whose faces have the same order, without the cut edges.
    fn take_creases_of(&mut self, source: &SubdCage, cut: &Edges) {
        let old = source.faces.iter().flat_map(|face| face_edges(face));
        let new = self.faces.iter().flat_map(|face| face_edges(face));
        let kept = old.zip(new).filter_map(|([a, b], [c, d])| {
            let edge = canonical_edge(a, b);
            let sharp = source.edge_creases.get(&edge)?;
            (!cut.contains(&edge)).then(|| (canonical_edge(c, d), *sharp))
        });
        self.edge_creases = kept.collect();
    }
}

#[cfg(test)]
#[path = "pieces_tests.rs"]
mod tests;
