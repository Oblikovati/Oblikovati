// SPDX-License-Identifier: GPL-2.0-only
//! Vertices of a cage that become one vertex (#4405).
use super::{SubdCage, SubdError, borders::face_edges, canonical_edge};
use crate::vec3;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Which of the selected vertices become one, and where it is.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum VertexWeld {
    /// All vertices go to the last one.
    ToLast,
    /// All vertices go to the point in the middle of them.
    ToMiddle,
    /// Each group of vertices with steps of at most this distance goes to its middle.
    Within { tolerance_cm: f64 },
}

impl SubdCage {
    /// The cage with one vertex in place of each group of welded vertices. A face that keeps less
    /// than three corners goes away.
    ///
    /// Example: `let made = cage.welded_at(&[0, 1], VertexWeld::ToMiddle)?;`
    pub(crate) fn welded_at(
        &self,
        vertices: &[usize],
        weld: VertexWeld,
    ) -> Result<SubdCage, SubdError> {
        self.check_selection(vertices)?;
        let mut made = self.clone();
        let mut places: Vec<usize> = (0..self.vertices.len()).collect();
        for group in self.groups(vertices, weld)? {
            made.vertices[group[0]] = self.place_of(&group, weld);
            for vertex in &group {
                places[*vertex] = group[0];
            }
        }
        made.move_creases(&places);
        let corners = |face: &Vec<usize>| face.iter().map(|id| places[*id]).collect();
        let faces = self.faces.iter().flat_map(|face| loops_of(corners(face)));
        let made = made.with_faces(without_folds(faces.collect()))?;
        made.check_fans().map(|()| made)
    }

    fn check_selection(&self, vertices: &[usize]) -> Result<(), SubdError> {
        let known: BTreeSet<_> = vertices.iter().collect();
        let missing = vertices.iter().find(|id| **id >= self.vertices.len());
        match (missing, known.len()) {
            (Some(id), _) => Err(SubdError::InvalidCage(format!(
                "vertex {id}, expected less than {}",
                self.vertices.len()
            ))),
            (None, 0 | 1) => Err(SubdError::InvalidCage(format!(
                "vertices {vertices:?}, expected two or more different ones"
            ))),
            _ => Ok(()),
        }
    }

    fn groups(&self, vertices: &[usize], weld: VertexWeld) -> Result<Vec<Vec<usize>>, SubdError> {
        let VertexWeld::Within { tolerance_cm } = weld else {
            return Ok(vec![vertices.to_vec()]);
        };
        let mut groups = self.near_groups(vertices, tolerance_cm);
        groups.retain(|group| group.len() > 1);
        match groups.is_empty() {
            true => Err(SubdError::InvalidCage(format!(
                "tolerance {tolerance_cm} cm, expected the distance of two selected vertices or more"
            ))),
            false => Ok(groups),
        }
    }

    fn near_groups(&self, vertices: &[usize], tolerance_cm: f64) -> Vec<Vec<usize>> {
        let mut groups = Vec::<Vec<usize>>::new();
        for vertex in vertices {
            let place = self.vertices[*vertex];
            let is_near = |other: &usize| vec3::dist(place, self.vertices[*other]) <= tolerance_cm;
            let has_near = |group: &Vec<usize>| group.iter().any(is_near);
            let (near, apart): (Vec<_>, Vec<_>) = groups.into_iter().partition(has_near);
            groups = apart;
            groups.push([near.concat(), vec![*vertex]].concat());
        }
        groups
    }

    fn place_of(&self, group: &[usize], weld: VertexWeld) -> [f64; 3] {
        if weld == VertexWeld::ToLast {
            return self.vertices[group[group.len() - 1]];
        }
        let sum = group.iter().map(|id| self.vertices[*id]);
        let sum = sum.fold([0.0; 3], vec3::add);
        vec3::scale(sum, 1.0 / group.len() as f64)
    }

    /// The sharpest of the creases that come to one place stays.
    fn move_creases(&mut self, places: &[usize]) {
        let mut edges = BTreeMap::new();
        for ((a, b), sharp) in std::mem::take(&mut self.edge_creases) {
            let kept = edges
                .entry(canonical_edge(places[a], places[b]))
                .or_insert(sharp);
            *kept = sharp.max(*kept);
        }
        let mut points = BTreeMap::new();
        for (at, sharp) in std::mem::take(&mut self.vertex_creases) {
            let kept = points.entry(places[at]).or_insert(sharp);
            *kept = sharp.max(*kept);
        }
        (self.edge_creases, self.vertex_creases) = (edges, points);
    }

    /// Two parts of a body that have only one vertex in common have no surface there.
    pub(super) fn check_fans(&self) -> Result<(), SubdError> {
        let mut around = vec![Vec::new(); self.vertices.len()];
        for face in &self.faces {
            for (at, vertex) in face.iter().enumerate() {
                let next = face[(at + 1) % face.len()];
                around[*vertex].push([next, face[(at + face.len() - 1) % face.len()]]);
            }
        }
        match around.iter().position(|ends| !is_one_fan(ends)) {
            None => Ok(()),
            Some(vertex) => Err(SubdError::InvalidCage(format!(
                "two parts of the body have only vertex {vertex} in common, expected a common edge"
            ))),
        }
    }
}

/// Whether the faces around a vertex connect. Each face has its two other ends of edges there.
fn is_one_fan(faces: &[[usize; 2]]) -> bool {
    let mut rest = faces.to_vec();
    let mut open: Vec<usize> = rest.pop().into_iter().flatten().collect();
    while let Some(end) = open.pop() {
        let (next, apart): (Vec<_>, Vec<_>) =
            rest.into_iter().partition(|ends| ends.contains(&end));
        open.extend(next.into_iter().flatten());
        rest = apart;
    }
    rest.is_empty()
}

/// The parts of a face after some of its corners became one. A part has three corners or more.
fn loops_of(face: Vec<usize>) -> Vec<Vec<usize>> {
    let again = |at: &usize| face[at + 1..].iter().position(|other| *other == face[*at]);
    let pinch = (0..face.len()).find_map(|at| Some((at, at + 1 + again(&at)?)));
    let Some((first, second)) = pinch else {
        return if face.len() < 3 {
            Vec::new()
        } else {
            vec![face]
        };
    };
    let inner = face[first..second].to_vec();
    let outer = [&face[..first], &face[second..]].concat();
    [loops_of(inner), loops_of(outer)].concat()
}

/// Two faces with the same corners in opposite directions are a fold without an inside.
fn without_folds(mut faces: Vec<Vec<usize>>) -> Vec<Vec<usize>> {
    let edges = |face: &Vec<usize>| face_edges(face).collect::<BTreeSet<_>>();
    let back = |face: &Vec<usize>| {
        face_edges(face)
            .map(|[a, b]| [b, a])
            .collect::<BTreeSet<_>>()
    };
    let known: BTreeSet<_> = faces.iter().map(edges).collect();
    faces.retain(|face| !known.contains(&back(face)));
    faces
}

#[cfg(test)]
#[path = "weld_tests.rs"]
mod tests;
