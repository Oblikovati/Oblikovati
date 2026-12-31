// SPDX-License-Identifier: GPL-2.0-only
//! Loops of edges and of faces on a body whose faces have four sides (#4405).

use std::collections::{BTreeMap, BTreeSet};

/// The number of edges at a vertex through which an edge loop continues.
const REGULAR_VERTEX: usize = 4;
/// The number of sides of a face through which a face loop continues.
const REGULAR_FACE: usize = 4;

/// The edges of each face and the two vertices of each edge.
#[derive(Debug, Default)]
pub(super) struct Boundary {
    pub(super) faces: BTreeMap<String, Vec<String>>,
    pub(super) ends: BTreeMap<String, [usize; 2]>,
}

impl Boundary {
    fn faces_at(&self, edge: &str) -> BTreeSet<&String> {
        let own = |edges: &Vec<String>| edges.iter().any(|it| it == edge);
        let faces = self.faces.iter().filter(|(_, edges)| own(edges));
        faces.map(|(face, _)| face).collect()
    }

    fn edges_at(&self, vertex: usize) -> impl Iterator<Item = &String> {
        let ends = self.ends.iter();
        ends.filter(move |(_, ends)| ends.contains(&vertex))
            .map(|(edge, _)| edge)
    }

    /// The edge on the other side of `vertex`: it has no common face with `edge`. A vertex that is
    /// not regular has no such edge, thus a loop ends there.
    fn opposite_at_vertex(&self, edge: &str, vertex: usize) -> Option<&String> {
        if self.edges_at(vertex).count() != REGULAR_VERTEX {
            return None;
        }
        let own = self.faces_at(edge);
        let mut others = self.edges_at(vertex).filter(|other| *other != edge);
        others.find(|other| self.faces_at(other).is_disjoint(&own))
    }

    /// `start` and the edges that continue it over regular vertices, in the two directions.
    pub(super) fn edge_loop(&self, start: &str) -> BTreeSet<String> {
        let mut found = BTreeSet::from([start.to_owned()]);
        for first in self.ends.get(start).copied().unwrap_or_default() {
            let (mut edge, mut vertex) = (start, first);
            while let Some(next) = self.opposite_at_vertex(edge, vertex) {
                if !found.insert(next.clone()) {
                    break;
                }
                let [a, b] = self.ends[next];
                (edge, vertex) = (next, if a == vertex { b } else { a });
            }
        }
        found
    }

    /// The side of a face with four sides that has no common vertex with `edge`.
    fn opposite_in_face(&self, face: &str, edge: &str) -> Option<&String> {
        let sides = self.faces.get(face)?;
        if sides.len() != REGULAR_FACE {
            return None;
        }
        let own = self.ends.get(edge)?;
        sides.iter().find(|side| {
            let ends = self.ends.get(*side);
            ends.is_some_and(|ends| ends.iter().all(|end| !own.contains(end)))
        })
    }

    /// The faces that follow `face` over its side `edge`, and over the opposite side. A face that
    /// has not four sides ends the loop, and it is not a part of it.
    pub(super) fn face_loop(&self, face: &str, edge: &str) -> BTreeSet<String> {
        let mut found = BTreeSet::from([face.to_owned()]);
        let sides = [
            Some(edge),
            self.opposite_in_face(face, edge).map(String::as_str),
        ];
        for side in sides.into_iter().flatten() {
            let (mut from, mut over) = (face, side);
            while let Some((next, out)) = self.next_face(from, over) {
                if !found.insert(next.clone()) {
                    break;
                }
                (from, over) = (next, out);
            }
        }
        found
    }

    /// The face behind `edge`, and its side where the loop leaves it.
    fn next_face(&self, face: &str, edge: &str) -> Option<(&String, &String)> {
        let next = self.faces_at(edge).into_iter().find(|it| *it != face)?;
        Some((next, self.opposite_in_face(next, edge)?))
    }
}

#[cfg(test)]
#[path = "loops_tests.rs"]
mod tests;
