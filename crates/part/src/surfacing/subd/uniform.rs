// SPDX-License-Identifier: GPL-2.0-only
//! Equal intervals between the edges of a cage (#4405).
//!
//! The edges of a cage make lines, which go straight on through each vertex with four edges. A line
//! that is a border, has a crease, or goes to an irregular vertex gives the form its shape, and it
//! stays. All other lines move between these to equal intervals.
use super::{SubdCage, SubdError, borders::face_edges, canonical_edge};
use crate::{tolerances::GEOMETRIC_COINCIDENCE_TOL, vec3};
use std::collections::{BTreeMap, BTreeSet};

type Edge = (usize, usize);
/// The faces of each edge.
type EdgeFaces = BTreeMap<Edge, Vec<usize>>;

/// The lines through the edges of a cage.
struct Lines {
    /// The edge that goes on from an edge at a vertex.
    next: BTreeMap<(Edge, usize), Edge>,
    /// The number of the line of each edge.
    line: BTreeMap<Edge, usize>,
    /// The lines that keep their place.
    fixed: BTreeSet<usize>,
    /// The edges at each vertex.
    around: Vec<Vec<Edge>>,
}

impl SubdCage {
    /// The cage with equal intervals between its lines.
    ///
    /// Example: `let even = cage.with_equal_intervals()?;`
    pub(crate) fn with_equal_intervals(&self) -> Result<SubdCage, SubdError> {
        let lines = Lines::new(self);
        let steps = self.steps_to_equal(&lines.runs());
        if steps
            .iter()
            .all(|step| vec3::norm(*step) <= GEOMETRIC_COINCIDENCE_TOL)
        {
            return Err(SubdError::InvalidCage(
                "all intervals are equal, expected an edge at a different distance".into(),
            ));
        }
        let moved = self.vertices.iter().zip(steps);
        let vertices = moved.map(|(at, step)| vec3::add(*at, step)).collect();
        let made = SubdCage {
            vertices,
            ..self.clone()
        };
        made.validate().map(|()| made)
    }

    /// The movement of all vertices. A vertex where two lines cross moves along both.
    fn steps_to_equal(&self, runs: &[Vec<usize>]) -> Vec<[f64; 3]> {
        let mut steps = vec![[0.0; 3]; self.vertices.len()];
        for (vertex, step) in runs.iter().flat_map(|run| self.steps_along(run)) {
            steps[vertex] = vec3::add(steps[vertex], step);
        }
        steps
    }

    /// The movement of each vertex between the ends of a run to equal distances along the run.
    fn steps_along(&self, run: &[usize]) -> Vec<(usize, [f64; 3])> {
        let places: Vec<_> = run.iter().map(|vertex| self.vertices[*vertex]).collect();
        let total: f64 = places
            .windows(2)
            .map(|ends| vec3::dist(ends[0], ends[1]))
            .sum();
        let parts = (run.len() - 1) as f64;
        let inner = 1..run.len() - 1;
        let step = |at: usize| {
            let to = point_along(&places, total * at as f64 / parts);
            (run[at], vec3::sub(to, places[at]))
        };
        inner.map(step).collect()
    }
}

/// The point at a distance from the start of a chain of points.
fn point_along(places: &[[f64; 3]], mut distance: f64) -> [f64; 3] {
    for ends in places.windows(2) {
        let length = vec3::dist(ends[0], ends[1]);
        if distance < length {
            return vec3::lerp(ends[0], ends[1], distance / length);
        }
        distance -= length;
    }
    places[places.len() - 1]
}

fn edge_faces(cage: &SubdCage) -> EdgeFaces {
    let mut faces = EdgeFaces::new();
    for (number, face) in cage.faces.iter().enumerate() {
        for [a, b] in face_edges(face) {
            faces.entry(canonical_edge(a, b)).or_default().push(number);
        }
    }
    faces
}

/// Each edge at a regular vertex with the edge that goes on from it. Inside a cage these have no
/// common face, and at a border they are the two edges of the border.
fn straight_pairs(edges: &[Edge], faces: &EdgeFaces) -> Vec<(Edge, Edge)> {
    let borders = edges.iter().filter(|edge| faces[*edge].len() == 1);
    let borders: Vec<_> = borders.copied().collect();
    let opposite = |edge: &Edge| {
        let has_common = |other: &Edge| faces[other].iter().any(|face| faces[edge].contains(face));
        let other = edges.iter().find(|other| !has_common(other));
        other.map(|other| (*edge, *other))
    };
    match (edges.len(), borders.as_slice()) {
        (4, []) => edges.iter().filter_map(opposite).collect(),
        (3, &[a, b]) => vec![(a, b), (b, a)],
        _ => Vec::new(),
    }
}

impl Lines {
    fn new(cage: &SubdCage) -> Self {
        let faces = edge_faces(cage);
        let mut around = vec![Vec::new(); cage.vertices.len()];
        for edge in faces.keys() {
            around[edge.0].push(*edge);
            around[edge.1].push(*edge);
        }
        let mut lines = Self {
            next: BTreeMap::new(),
            line: BTreeMap::new(),
            fixed: BTreeSet::new(),
            around,
        };
        let irregular = lines.connect(&faces);
        lines.number(&faces);
        lines.fix(cage, &faces, &irregular);
        lines
    }

    /// Find the lines that give the form its shape.
    fn fix(&mut self, cage: &SubdCage, faces: &EdgeFaces, irregular: &BTreeSet<usize>) {
        let is_kept = |edge: &&Edge| {
            let is_border = faces[*edge].len() == 1;
            let has_end = irregular.contains(&edge.0) || irregular.contains(&edge.1);
            is_border || has_end || cage.edge_sharpness(edge.0, edge.1) > 0.0
        };
        let kept = faces.keys().filter(is_kept);
        self.fixed = kept.map(|edge| self.line[edge]).collect();
    }

    /// Find the edge that goes on from each edge. The result is the vertices where no line goes on:
    /// the line at a border ends there, and it is not an irregular vertex.
    fn connect(&mut self, faces: &EdgeFaces) -> BTreeSet<usize> {
        let mut irregular = BTreeSet::new();
        for (vertex, edges) in self.around.iter().enumerate() {
            let pairs = straight_pairs(edges, faces);
            if pairs.is_empty() {
                irregular.insert(vertex);
            }
            let pairs = pairs.into_iter();
            self.next
                .extend(pairs.map(|(edge, next)| ((edge, vertex), next)));
        }
        irregular
    }

    /// Give one number to all edges of a line.
    fn number(&mut self, faces: &EdgeFaces) {
        for (number, edge) in faces.keys().enumerate() {
            let mut open = vec![*edge];
            while let Some(edge) = open.pop() {
                if self.line.contains_key(&edge) {
                    continue;
                }
                self.line.insert(edge, number);
                let ends = [edge.0, edge.1].into_iter();
                open.extend(ends.filter_map(|end| self.next.get(&(edge, end))));
            }
        }
    }

    /// Whether a vertex stays when the lines along `edge` get equal intervals: the line across
    /// it stays, or no line goes on there.
    fn is_kept(&self, edge: Edge, vertex: usize) -> bool {
        let Some(next) = self.next.get(&(edge, vertex)) else {
            return true;
        };
        let mut across = self.around[vertex]
            .iter()
            .filter(|other| **other != edge && *other != next);
        across.any(|other| self.fixed.contains(&self.line[other]))
    }

    /// The chains of vertices between two that stay. A closed line without one starts at its
    /// lowest edge.
    fn runs(&self) -> Vec<Vec<usize>> {
        let mut done = BTreeSet::new();
        let edges = || {
            self.line
                .keys()
                .flat_map(|edge| [(*edge, edge.0), (*edge, edge.1)])
        };
        let from_kept = edges().filter(|(edge, start)| self.is_kept(*edge, *start));
        let mut runs = Vec::new();
        for (edge, start) in from_kept.chain(edges()) {
            if !done.contains(&edge) {
                runs.push(self.run_from(edge, start, &mut done));
            }
        }
        runs
    }

    fn run_from(&self, mut edge: Edge, start: usize, done: &mut BTreeSet<Edge>) -> Vec<usize> {
        let mut run = vec![start];
        let mut at = start;
        while done.insert(edge) {
            at = if edge.0 == at { edge.1 } else { edge.0 };
            run.push(at);
            match self.next.get(&(edge, at)) {
                Some(next) if at != start && !self.is_kept(edge, at) => edge = *next,
                _ => break,
            }
        }
        run
    }
}

#[cfg(test)]
#[path = "uniform_tests.rs"]
mod tests;
