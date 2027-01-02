// SPDX-License-Identifier: GPL-2.0-only
//! New edges through the faces of a cage, along a way of places on its edges (#4405).
use super::{
    SubdCage, SubdError, borders::face_edges, cage::polygon_area_vector, canonical_edge,
    chains::Edge, chains::refused,
};
use crate::{
    surfacing::curve_tools::GEOM_EPS,
    tolerances::{GEOMETRIC_COINCIDENCE_TOL, SQUARED_LENGTH_TOL},
    vec3,
};
use std::collections::{BTreeMap, BTreeSet};

/// A place on an edge: `at` is 0 at the first vertex and 1 at the second vertex.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct EdgePlace {
    pub(crate) edge: Edge,
    pub(crate) at: f64,
}

impl SubdCage {
    /// Divide the faces along the way through `path`. A part of the way between two faces without
    /// a common vertex goes straight through the faces between them, and a crease goes to both
    /// parts of its edge.
    ///
    /// Example: `let made = cage.cut_along(&[left_middle, right_middle])?;`
    pub(crate) fn cut_along(&self, path: &[EdgePlace]) -> Result<SubdCage, SubdError> {
        if path.len() < 2 {
            let count = path.len();
            return Err(refused(format!("{count} cut points, expected 2 or more")));
        }
        let mut cut = Cut::new(self);
        let stops = path.iter().map(|place| cut.vertex_at(*place));
        let stops = stops.collect::<Result<Vec<_>, _>>()?;
        cut.reached.insert(stops[0]);
        for (number, ends) in stops.windows(2).enumerate() {
            let closes = number + 2 == stops.len() && ends[1] == stops[0];
            cut.connect([ends[0], ends[1]], closes)?;
        }
        let faces = cut.cage.faces.clone();
        cut.cage.with_faces(faces)
    }
}

/// The cage during the cut.
struct Cut {
    cage: SubdCage,
    /// The places on each edge of the source cage that have a vertex, in the order along it.
    places: BTreeMap<(usize, usize), Vec<(f64, usize)>>,
    /// The vertices and the new edges of the cut. The cut must not meet them again.
    reached: BTreeSet<usize>,
    made: BTreeSet<(usize, usize)>,
}

/// The upright plane through two stops, and the direction from the first to the second one.
struct Way {
    start: [f64; 3],
    normal: [f64; 3],
    chord: [f64; 3],
}

/// A place where the way leaves a face: at a vertex, or at a part of an edge.
enum Exit {
    Vertex(usize),
    Edge(Edge, f64),
}

impl Cut {
    fn new(cage: &SubdCage) -> Self {
        Self {
            cage: cage.clone(),
            places: BTreeMap::new(),
            reached: BTreeSet::new(),
            made: BTreeSet::new(),
        }
    }

    /// The vertex at a place. An edge gets a new vertex when it has none there.
    fn vertex_at(&mut self, place: EdgePlace) -> Result<usize, SubdError> {
        let ((low, high), at) = canonical_place(place)?;
        let length = vec3::dist(self.cage.vertices[low], self.cage.vertices[high]);
        let known = self.places.entry((low, high));
        let known = known.or_insert_with(|| vec![(0.0, low), (1.0, high)]);
        let is_same =
            |(share, _): &&(f64, usize)| (share - at).abs() * length <= GEOMETRIC_COINCIDENCE_TOL;
        if let Some((_, vertex)) = known.iter().find(is_same) {
            return Ok(*vertex);
        }
        let next = known.partition_point(|(share, _)| *share < at);
        let [before, after] = [known[next - 1], known[next]];
        let share = (at - before.0) / (after.0 - before.0);
        let made = self.cage.split_edge([before.1, after.1], share);
        known.insert(next, (at, made));
        Ok(made)
    }

    /// Divide the faces from one stop to the next one.
    fn connect(&mut self, [from, to]: Edge, closes: bool) -> Result<(), SubdError> {
        if from == to {
            return Err(refused(format!(
                "two cut points at vertex {from}, expected a length between them"
            )));
        }
        let way = self.way([from, to])?;
        let mut at = from;
        for _ in 0..=self.cage.faces.len() {
            if self.are_beside([at, to]) {
                return self.divide([at, to], closes);
            }
            let next = self.next_stop(at, &way)?;
            self.divide([at, next], false)?;
            at = next;
        }
        Err(refused(format!(
            "no straight way from vertex {from} to vertex {to}, expected one through the faces"
        )))
    }

    fn way(&self, [from, to]: Edge) -> Result<Way, SubdError> {
        let [start, end] = [from, to].map(|vertex| self.cage.vertices[vertex]);
        let chord = vec3::sub(end, start);
        let up = vec3::add(self.cage.area_around(from), self.cage.area_around(to));
        let normal = vec3::normalize(vec3::cross(chord, up), SQUARED_LENGTH_TOL);
        let reason = || {
            refused(format!(
                "the way {from}-{to} goes through the body, expected along its faces"
            ))
        };
        Ok(Way {
            start,
            normal: normal.ok_or_else(reason)?,
            chord,
        })
    }

    fn are_beside(&self, ends: Edge) -> bool {
        self.common_face(ends).is_some()
    }

    fn common_face(&self, ends: Edge) -> Option<usize> {
        let mut faces = self.cage.faces.iter();
        faces.position(|face| ends.iter().all(|end| face.contains(end)))
    }

    fn is_edge(&self, [a, b]: Edge) -> bool {
        let mut edges = self.cage.faces.iter().flat_map(|face| face_edges(face));
        edges.any(|edge| edge == [a, b] || edge == [b, a])
    }

    /// Make the edge between two vertices of one face.
    fn divide(&mut self, [from, to]: Edge, closes: bool) -> Result<(), SubdError> {
        if !self.reached.insert(to) && !closes {
            return Err(refused(format!(
                "the cut comes to vertex {to} again, expected a cut that does not cross itself"
            )));
        }
        self.made.insert(canonical_edge(from, to));
        if self.is_edge([from, to]) {
            return Ok(());
        }
        let Some(face) = self.common_face([from, to]) else {
            return Err(refused(format!(
                "vertices {from} and {to}, expected a common face"
            )));
        };
        self.cage.divide_face(face, [from, to])
    }

    /// The vertex where the way leaves the faces around `at`. It gets a new vertex on an edge.
    fn next_stop(&mut self, at: usize, way: &Way) -> Result<usize, SubdError> {
        let around = self.cage.faces.iter().filter(|face| face.contains(&at));
        let exits = around.flat_map(|face| self.exits(face, at, way));
        let nearest = exits.min_by(|a, b| a.0.total_cmp(&b.0));
        match nearest.map(|(_, exit)| exit) {
            Some(Exit::Vertex(vertex)) => Ok(vertex),
            Some(Exit::Edge([a, b], _)) if self.made.contains(&canonical_edge(a, b)) => {
                Err(refused(format!(
                    "the cut goes through its own edge {a}-{b}, expected a cut that does not cross itself"
                )))
            }
            Some(Exit::Edge(edge, share)) => Ok(self.cage.split_edge(edge, share)),
            None => Err(refused(format!(
                "the cut leaves the body at vertex {at}, expected faces up to the next cut point"
            ))),
        }
    }

    /// The places where the way leaves a face, with their distance along it from `at`.
    fn exits(&self, face: &[usize], at: usize, way: &Way) -> Vec<(f64, Exit)> {
        let place = |vertex: usize| self.cage.vertices[vertex];
        let side = |vertex: usize| vec3::dot(vec3::sub(place(vertex), way.start), way.normal);
        let is_on = |vertex: usize| side(vertex).abs() <= GEOMETRIC_COINCIDENCE_TOL;
        let ahead = |to: [f64; 3]| vec3::dot(vec3::sub(to, place(at)), way.chord);
        let vertices = face
            .iter()
            .filter(|vertex| **vertex != at && is_on(**vertex));
        let vertices = vertices.map(|vertex| (ahead(place(*vertex)), Exit::Vertex(*vertex)));
        let crossed = |[a, b]: &Edge| {
            ![*a, *b].iter().any(|end| *end == at || is_on(*end)) && side(*a) * side(*b) < 0.0
        };
        let edges = face_edges(face).filter(crossed).map(|[a, b]| {
            let share = side(a) / (side(a) - side(b));
            let to = vec3::lerp(place(a), place(b), share);
            (ahead(to), Exit::Edge([a, b], share))
        });
        let all = vertices.chain(edges);
        all.filter(|(ahead, _)| *ahead > GEOM_EPS).collect()
    }
}

impl SubdCage {
    /// The sum of the area vectors of the faces at a vertex. It looks out of the surface there.
    pub(super) fn area_around(&self, vertex: usize) -> [f64; 3] {
        let faces = self.faces.iter().filter(|face| face.contains(&vertex));
        let areas = faces.map(|face| polygon_area_vector(face, &self.vertices));
        areas.fold([0.0; 3], vec3::add)
    }
}

/// The edge from its lower vertex, and the share of the place from there.
fn canonical_place(place: EdgePlace) -> Result<((usize, usize), f64), SubdError> {
    let EdgePlace {
        edge: [from, to],
        at,
    } = place;
    if !(0.0..=1.0).contains(&at) {
        let reason = format!("cut point {at} on edge {from}-{to}, expected 0 to 1");
        return Err(refused(reason));
    }
    let edge = canonical_edge(from, to);
    Ok((edge, if from == edge.0 { at } else { 1.0 - at }))
}

#[cfg(test)]
#[path = "cut_tests.rs"]
mod tests;
