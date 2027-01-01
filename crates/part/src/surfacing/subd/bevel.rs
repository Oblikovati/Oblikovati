// SPDX-License-Identifier: GPL-2.0-only
//! Strips of faces in the place of edges of a cage (#4405).
//!
//! Each face beside a selected edge goes back from it, and a strip closes the gap. At a vertex, the
//! ends of the strips and the corners of the other faces make a closed line; a line around an area
//! gets a cap.
use super::{
    SubdCage, SubdError,
    bevel_corners::{CornerPoints, corner_points},
    canonical_edge,
    chains::{Edge, refused},
};
use crate::vec3;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// The distance from a selected edge to each side of its strip.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BevelWidth {
    DistanceCm(f64),
    /// A part of the shorter edge that starts at the selected edge in the same face.
    Relative(f64),
}

/// How a strip takes the place of an edge.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EdgeBevel {
    pub width: BevelWidth,
    /// The number of faces across the strip.
    pub divisions: usize,
    /// 0 is a flat strip, and 1 is a circular arc.
    pub crown: f64,
}

const MOST_DIVISIONS: usize = 10;
const MOST_CROWN: f64 = 2.0;

impl EdgeBevel {
    fn check(self) -> Result<(), SubdError> {
        let (BevelWidth::DistanceCm(width) | BevelWidth::Relative(width)) = self.width;
        let reason = if !(width > 0.0 && width.is_finite()) {
            format!("width {width}, expected more than 0")
        } else if !(1..=MOST_DIVISIONS).contains(&self.divisions) {
            format!(
                "{} divisions, expected 1 to {MOST_DIVISIONS}",
                self.divisions
            )
        } else if !(0.0..=MOST_CROWN).contains(&self.crown) {
            format!("crown {}, expected 0 to {MOST_CROWN}", self.crown)
        } else {
            return Ok(());
        };
        Err(refused(reason))
    }

    /// The point at `share` of the way between two sides of a strip around the corner.
    fn profile(self, [start, corner, end]: [[f64; 3]; 3], share: f64) -> [f64; 3] {
        let flat = vec3::lerp(start, end, share);
        let Some(arc) = arc_point([start, corner, end], share) else {
            return flat;
        };
        vec3::lerp(flat, arc, self.crown)
    }
}

/// A point of the arc that touches both legs of a corner, as a rational curve of degree 2.
fn arc_point([start, corner, end]: [[f64; 3]; 3], share: f64) -> Option<[f64; 3]> {
    let eps = crate::surfacing::curve_tools::GEOM_EPS;
    let leg = |at| vec3::normalize(vec3::sub(at, corner), eps);
    let cosine = vec3::dot(leg(start)?, leg(end)?);
    let weight = ((1.0 - cosine) / 2.0).max(0.0).sqrt();
    let rest = 1.0 - share;
    let parts = [rest * rest, 2.0 * weight * rest * share, share * share];
    let sum = [start, corner, end].into_iter().zip(parts);
    let sum = sum.fold([0.0; 3], |sum, (at, part)| {
        vec3::add(sum, vec3::scale(at, part))
    });
    Some(vec3::scale(sum, 1.0 / parts.iter().sum::<f64>()))
}

/// The lines between the two sides of the strips at the vertices of the source cage.
#[derive(Default)]
struct Ends {
    /// The vertices between two sides, from the side with the smaller number.
    between: BTreeMap<(usize, (usize, usize)), Vec<usize>>,
    /// The open lines around each vertex, in the direction of a cap.
    open: BTreeMap<usize, BTreeSet<Edge>>,
}

impl Ends {
    /// The vertices after `from` up to and with `to`.
    fn way(&self, vertex: usize, [from, to]: Edge) -> Vec<usize> {
        let known = self.between.get(&(vertex, canonical_edge(from, to)));
        let mut way = known.cloned().unwrap_or_default();
        if from > to {
            way.reverse();
        }
        way.push(to);
        way
    }

    /// Two faces use the line in opposite directions, and then it is not open.
    fn add(&mut self, vertex: usize, [from, to]: Edge) {
        let open = self.open.entry(vertex).or_default();
        if from != to && !open.remove(&[to, from]) {
            open.insert([from, to]);
        }
    }

    /// The cap at a vertex. Open lines of a border have none.
    fn cap(&self, vertex: usize, open: &BTreeSet<Edge>) -> Option<Vec<usize>> {
        let next: BTreeMap<usize, usize> = open.iter().map(|[from, to]| (*from, *to)).collect();
        let start = *next.keys().next()?;
        let mut cap = Vec::new();
        let mut at = start;
        for _ in 0..next.len() {
            let to = *next.get(&at)?;
            cap.extend(self.way(vertex, [at, to]));
            at = to;
            if at == start {
                return Some(cap);
            }
        }
        None
    }
}

struct Bevel<'a> {
    source: &'a SubdCage,
    made: SubdCage,
    corners: CornerPoints,
    options: EdgeBevel,
    ends: Ends,
}

/// The corners at a tip, which all faces of the strip have in common.
fn fan(line: &[usize], faces: usize) -> Vec<Vec<usize>> {
    let corners = |face: usize| {
        let first = usize::from(face > 0);
        let last = if face + 1 == faces { 3 } else { 2 };
        line[first..last].to_vec()
    };
    (0..faces).map(corners).collect()
}

impl SubdCage {
    /// Put a strip of faces in the place of each selected edge.
    ///
    /// Example: `let made = cage.beveled(&[[0, 1]], bevel)?;`
    pub(crate) fn beveled(
        &self,
        edges: &[Edge],
        options: EdgeBevel,
    ) -> Result<SubdCage, SubdError> {
        options.check()?;
        let selected = edges.iter().map(|[a, b]| canonical_edge(*a, *b)).collect();
        let (made, corners) = corner_points(self, &selected, options.width)?;
        let mut bevel = Bevel {
            source: self,
            made,
            corners,
            options,
            ends: Ends::default(),
        };
        let faces = bevel.all_faces(&selected);
        bevel.keep_creases(&selected);
        bevel.made.with_faces(faces)
    }
}

impl Bevel<'_> {
    /// The faces between the two sides of a selected edge.
    fn strip(&mut self, (a, b): (usize, usize)) -> Vec<Vec<usize>> {
        let side = |bevel: &Self, edge: Edge, vertex| match bevel.source.face_along(edge) {
            Some(face) => bevel.corners.inside[&(face, vertex)],
            None => vertex,
        };
        let sides = [a, b].map(|end| [[a, b], [b, a]].map(|edge| side(self, edge, end)));
        let at_a = self.end(a, sides[0], false);
        let at_b = self.end(b, sides[1], true);
        let pairs = at_a.into_iter().zip(at_b);
        let faces = pairs.map(|(from, to)| to.into_iter().rev().chain(from).collect());
        // Between two tips, only the first and the last faces have an area.
        faces.filter(|face: &Vec<usize>| face.len() > 2).collect()
    }

    /// The corners of each face of the strip at one end of it, from the left side to the right.
    fn end(&mut self, vertex: usize, sides: Edge, is_last: bool) -> Vec<Vec<usize>> {
        let is_tip = self.corners.tips.contains(&vertex);
        let line = match is_tip {
            true => vec![sides[0], vertex, sides[1]],
            false => self.across(vertex, sides),
        };
        let open = if is_tip { &line } else { &sides[..] };
        for pair in open.windows(2) {
            let [near, far] = [pair[0], pair[1]];
            let edge = if is_last { [near, far] } else { [far, near] };
            self.ends.add(vertex, edge);
        }
        match is_tip {
            true => fan(&line, self.options.divisions),
            false => line.windows(2).map(<[usize]>::to_vec).collect(),
        }
    }

    /// The smaller source faces, then the strips, and then the caps at their ends.
    fn all_faces(&mut self, selected: &BTreeSet<(usize, usize)>) -> Vec<Vec<usize>> {
        let strips = selected.iter().flat_map(|edge| self.strip(*edge));
        let strips: Vec<_> = strips.collect();
        let mut faces = self.faces();
        faces.extend(strips);
        let caps = self.ends.open.iter();
        faces.extend(caps.filter_map(|(vertex, open)| self.ends.cap(*vertex, open)));
        faces
    }

    /// All vertices across the strip at one end of it.
    fn across(&mut self, vertex: usize, [left, right]: Edge) -> Vec<usize> {
        let key = (vertex, canonical_edge(left, right));
        if !self.ends.between.contains_key(&key) {
            let (low, high) = key.1;
            let corner = self.source.vertices[vertex];
            let places = [self.made.vertices[low], corner, self.made.vertices[high]];
            let count = self.options.divisions;
            let first = self.made.vertices.len();
            let shares = (1..count).map(|step| step as f64 / count as f64);
            let new = shares.map(|share| self.options.profile(places, share));
            self.made.vertices.extend(new);
            let new = (first..self.made.vertices.len()).collect();
            self.ends.between.insert(key, new);
        }
        [vec![left], self.ends.way(vertex, [left, right])].concat()
    }

    /// The faces of the source with their new corners.
    fn faces(&mut self) -> Vec<Vec<usize>> {
        let source = self.source;
        let all = source.faces.iter().enumerate();
        all.map(|(number, face)| {
            let corner = |at: usize| self.corner(number, face, at);
            (0..face.len()).flat_map(corner).collect()
        })
        .collect()
    }

    fn corner(&mut self, number: usize, face: &[usize], at: usize) -> Vec<usize> {
        let vertex = face[at];
        if let Some(inside) = self.corners.inside.get(&(number, vertex)) {
            return vec![*inside];
        }
        let before = face[(at + face.len() - 1) % face.len()];
        let after = face[(at + 1) % face.len()];
        let [from, to] = [before, after].map(|other| self.corners.on_edge(vertex, other));
        if from == to {
            return vec![from];
        }
        self.ends.add(vertex, [to, from]);
        [vec![from], self.ends.way(vertex, [from, to])].concat()
    }

    /// The edges that no strip replaces keep their creases.
    fn keep_creases(&mut self, selected: &BTreeSet<(usize, usize)>) {
        let kept = self.source.edge_creases.iter();
        let kept = kept.filter(|(edge, _)| !selected.contains(edge));
        let kept = kept.map(|((a, b), sharp)| {
            let ends = [self.corners.on_edge(*a, *b), self.corners.on_edge(*b, *a)];
            (canonical_edge(ends[0], ends[1]), *sharp)
        });
        self.made.edge_creases = kept.collect();
    }
}

#[cfg(test)]
#[path = "bevel_tests.rs"]
mod tests;
