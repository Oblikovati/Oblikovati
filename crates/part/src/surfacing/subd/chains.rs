// SPDX-License-Identifier: GPL-2.0-only
//! Edges of a cage in the order of a way along them (#4405).
use super::{SubdCage, SubdError, borders::border_edges, canonical_edge};
use std::collections::{BTreeMap, BTreeSet};

/// The two vertices of an edge.
pub(super) type Edge = [usize; 2];

/// Vertices along connected edges. A closed chain has its first vertex one time only.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Chain {
    pub(super) vertices: Vec<usize>,
    pub(super) is_closed: bool,
}

pub(super) fn refused(reason: String) -> SubdError {
    SubdError::InvalidCage(reason)
}

/// The separate chains of some edges. At most two of the edges can be at one vertex.
///
/// Example: `assert_eq!(chains_of(&[[0, 1], [1, 2]])?.len(), 1);`
pub(super) fn chains_of(edges: &[Edge]) -> Result<Vec<Chain>, SubdError> {
    let mut beside = BTreeMap::<usize, BTreeSet<usize>>::new();
    for [a, b] in edges {
        beside.entry(*a).or_default().insert(*b);
        beside.entry(*b).or_default().insert(*a);
    }
    if let Some((vertex, others)) = beside.iter().find(|(_, others)| others.len() > 2) {
        return Err(refused(format!(
            "{} of the selected edges are at vertex {vertex}, expected at most 2",
            others.len()
        )));
    }
    let ends = beside.iter().filter(|(_, others)| others.len() == 1);
    let starts = ends.map(|(at, _)| at).chain(beside.keys());
    let mut used = BTreeSet::new();
    let mut new_chain =
        |start: &usize| (!used.contains(start)).then(|| walk(*start, &beside, &mut used));
    Ok(starts.filter_map(&mut new_chain).collect())
}

fn walk(
    start: usize,
    beside: &BTreeMap<usize, BTreeSet<usize>>,
    used: &mut BTreeSet<usize>,
) -> Chain {
    let mut vertices = vec![start];
    used.insert(start);
    let mut last = start;
    while let Some(next) = beside[&last].iter().find(|at| !used.contains(at)) {
        used.insert(*next);
        vertices.push(*next);
        last = *next;
    }
    Chain {
        is_closed: vertices.len() > 2 && beside[&last].contains(&start),
        vertices,
    }
}

impl SubdCage {
    /// The edges with one face, in the direction of that face.
    pub(super) fn border(&self) -> BTreeSet<Edge> {
        border_edges(self.faces.iter()).into_iter().collect()
    }

    /// One chain of border edges, in the direction of their faces.
    pub(super) fn border_chain(&self, edges: &[Edge]) -> Result<Chain, SubdError> {
        let border = self.border();
        let is_inside = |[a, b]: &&Edge| !border.contains(&[*a, *b]) && !border.contains(&[*b, *a]);
        if let Some(edge) = edges.iter().find(is_inside) {
            return Err(refused(format!(
                "edge {edge:?} is between two faces, expected an edge of the border"
            )));
        }
        let [mut chain] = <[Chain; 1]>::try_from(chains_of(edges)?).map_err(|chains| {
            let count = chains.len();
            refused(format!(
                "{count} separate chains of border edges on one side, expected 1"
            ))
        })?;
        if !border.contains(&[chain.vertices[0], chain.vertices[1]]) {
            chain.vertices.reverse();
        }
        Ok(chain)
    }

    /// The groups of some faces that common edges connect, in the order of their first face.
    pub(super) fn face_groups(&self, faces: &BTreeSet<usize>) -> Vec<Vec<usize>> {
        let mut rest = faces.clone();
        let mut groups = Vec::new();
        while let Some(first) = rest.pop_first() {
            let mut group = vec![first];
            let mut at = 0;
            while at < group.len() {
                let beside = self.faces_beside(group[at], &rest);
                rest.retain(|face| !beside.contains(face));
                group.extend(beside);
                at += 1;
            }
            group.sort_unstable();
            groups.push(group);
        }
        groups
    }

    /// The selected edges with all edges that go on from them in the same direction.
    ///
    /// Example: `let all = cage.with_edge_loops(&[[0, 1]]);`
    pub(crate) fn with_edge_loops(&self, edges: &[Edge]) -> Vec<Edge> {
        let (beside, border) = (self.vertices_beside(), self.border());
        let mut all = BTreeSet::new();
        for [a, b] in edges {
            all.insert(canonical_edge(*a, *b));
            for start in [[*a, *b], [*b, *a]] {
                let mut edge = start;
                while let Some(next) = self.edge_after(edge, &beside, &border) {
                    if !all.insert(canonical_edge(next[0], next[1])) {
                        break;
                    }
                    edge = next;
                }
            }
        }
        all.into_iter().map(|(a, b)| [a, b]).collect()
    }

    /// The edge opposite to the end of an edge. An irregular vertex has none.
    pub(super) fn edge_after(
        &self,
        [from, at]: Edge,
        beside: &[BTreeSet<usize>],
        border: &BTreeSet<Edge>,
    ) -> Option<Edge> {
        let is_border = |end: usize| border.contains(&[at, end]) || border.contains(&[end, at]);
        let mut others = beside.get(at)?.iter().copied().filter(|end| *end != from);
        if is_border(from) {
            return others.find(|end| is_border(*end)).map(|end| [at, end]);
        }
        let is_regular = beside[at].len() == 4 && !beside[at].iter().any(|end| is_border(*end));
        let faces = self.faces.iter();
        let faces = faces.filter(|face| face.contains(&at) && face.contains(&from));
        let near: Vec<usize> = faces.flatten().copied().collect();
        let next = others.find(|end| is_regular && !near.contains(end));
        next.map(|end| [at, end])
    }

    fn faces_beside(&self, face: usize, among: &BTreeSet<usize>) -> Vec<usize> {
        let edges = |face: usize| {
            let edges = super::borders::face_edges(&self.faces[face]);
            edges
                .map(|[a, b]| canonical_edge(a, b))
                .collect::<BTreeSet<_>>()
        };
        let own = edges(face);
        let found = among
            .iter()
            .filter(|other| !own.is_disjoint(&edges(**other)));
        found.copied().collect()
    }

    /// The selected faces as a set. A number without a face is refused, and also no face.
    pub(super) fn checked_faces(&self, faces: &[usize]) -> Result<BTreeSet<usize>, SubdError> {
        let count = self.faces.len();
        match faces.iter().find(|face| **face >= count) {
            Some(face) => Err(refused(format!("face {face}, expected less than {count}"))),
            None if faces.is_empty() => Err(refused("0 faces, expected 1 or more".into())),
            None => Ok(faces.iter().copied().collect()),
        }
    }
}

#[cfg(test)]
#[path = "chains_tests.rs"]
mod tests;
