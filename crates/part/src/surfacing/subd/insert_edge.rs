// SPDX-License-Identifier: GPL-2.0-only
//! A new edge beside an edge of a cage (#4405).
//!
//! A cage has no vertex in the middle of an edge, thus the new edge goes on through each face with
//! four corners. It ends at the border, at a face with another number of corners, or at its start.
use super::{
    SubdCage, SubdError, canonical_edge,
    split::{FacePlace, NewVertices},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// How the new edges of a cage are made.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EdgeInsertion {
    /// The place between the selected edge (0) and the opposite edge of the face (1).
    pub location: f64,
    /// On both sides of the selected edge, and not only on the first one.
    pub is_on_both_sides: bool,
    /// Move the vertices such that the surface stays at its place.
    pub keeps_surface: bool,
}

impl EdgeInsertion {
    fn check(self, edges: usize) -> Result<(), SubdError> {
        let location = self.location;
        match location > 0.0 && location < 1.0 {
            _ if edges == 0 => Err(invalid("0 edges, expected 1 or more".into())),
            false => Err(invalid(format!(
                "location {location}, expected more than 0 and less than 1"
            ))),
            true => Ok(()),
        }
    }
}

/// An edge that the new edge cuts: the end beside the selected edge, and the other end.
type Rung = [usize; 2];

/// The way of a new edge through the cage.
struct Course {
    rungs: Vec<Rung>,
    /// Each face that the new edge divides, with the numbers of its two rungs.
    faces: Vec<(usize, [usize; 2])>,
}

impl Course {
    fn check_new(&self, face: usize) -> Result<(), SubdError> {
        match self.faces.iter().any(|(known, _)| *known == face) {
            true => Err(invalid(format!(
                "the new edge goes through face {face} two times, expected one time"
            ))),
            false => Ok(()),
        }
    }
}

impl SubdCage {
    /// The cage with new edges beside `edges`, which are pairs of vertices.
    ///
    /// Example: `let made = cage.with_inserted_edges(&[[0, 1]], insertion)?;`
    pub(crate) fn with_inserted_edges(
        &self,
        edges: &[[usize; 2]],
        insertion: EdgeInsertion,
    ) -> Result<SubdCage, SubdError> {
        insertion.check(edges.len())?;
        let mut made = self.clone();
        for edge in edges {
            for start in made.sides_of(*edge, insertion.is_on_both_sides)? {
                made = made.with_edge_beside(start, insertion)?;
            }
        }
        let faces = made.faces.clone();
        made.with_faces(faces)
    }

    /// The directions of an edge in its faces with four corners. The first face comes first.
    fn sides_of(&self, [a, b]: Rung, both: bool) -> Result<Vec<Rung>, SubdError> {
        let sides = [[a, b], [b, a]].into_iter();
        let mut sides: Vec<_> = sides
            .filter_map(|side| Some((self.face_along(side)?, side)))
            .collect();
        let has_edge = !sides.is_empty();
        sides.retain(|(face, _)| self.faces[*face].len() == 4);
        sides.sort_unstable();
        sides.truncate(if both { 2 } else { 1 });
        let expected = match has_edge {
            true if sides.is_empty() => "a face with four corners beside it",
            true => return Ok(sides.into_iter().map(|(_, side)| side).collect()),
            false => "an edge that no other new edge divides",
        };
        Err(invalid(format!("edge {:?}: expected {expected}", [a, b])))
    }

    fn with_edge_beside(
        &self,
        start: Rung,
        insertion: EdgeInsertion,
    ) -> Result<SubdCage, SubdError> {
        let course = self.course_beside(start)?;
        let mut made = self.clone();
        let rungs = course.rungs.iter();
        let new: Vec<usize> = rungs
            .map(|rung| made.split_edge(*rung, insertion.location))
            .collect();
        for (face, ends) in &course.faces {
            made.divide_face(*face, ends.map(|rung| new[rung]))?;
        }
        if insertion.keeps_surface {
            let places = self.places_on(&course, &new, insertion.location);
            made.move_to_surface_of(self, &places)?;
        }
        Ok(made)
    }

    /// Follow the new edge from the face at `start` to both sides.
    fn course_beside(&self, start: Rung) -> Result<Course, SubdError> {
        let first = self.face_along(start);
        let first = first.ok_or_else(|| invalid(format!("edge {start:?} has no face")))?;
        let [left, right] = across(&self.faces[first], start);
        let mut course = Course {
            rungs: vec![left, right],
            faces: vec![(first, [0, 1])],
        };
        let is_closed = self.follow(&mut course, 1)?;
        if !is_closed {
            self.follow(&mut course, 0)?;
        }
        Ok(course)
    }

    /// Go on from a rung until the new edge ends. True when it comes back to its start.
    fn follow(&self, course: &mut Course, mut last: usize) -> Result<bool, SubdError> {
        let start = 1 - last;
        let mut face = course.faces[0].0;
        while let Some(next) = self.beside(face, course.rungs[last]) {
            course.check_new(next)?;
            let rung = opposite(&self.faces[next], course.rungs[last]);
            if canonical(rung) == canonical(course.rungs[start]) {
                course.faces.push((next, [last, start]));
                return Ok(true);
            }
            course.rungs.push(rung);
            let made = course.rungs.len() - 1;
            course.faces.push((next, [last, made]));
            (face, last) = (next, made);
        }
        Ok(false)
    }

    /// The other face of an edge, when the new edge can go through it.
    fn beside(&self, face: usize, [a, b]: Rung) -> Option<usize> {
        let sides = [[a, b], [b, a]].into_iter();
        let mut others = sides.filter_map(|side| self.face_along(side));
        others.find(|other| *other != face && self.faces[*other].len() == 4)
    }

    fn places_on(&self, course: &Course, new: &[usize], share: f64) -> NewVertices {
        let of_face = |(face, ends): &(usize, [usize; 2])| {
            ends.map(|rung| {
                let at = place_on_edge(&self.faces[*face], course.rungs[rung], share);
                (new[rung], FacePlace { face: *face, at })
            })
        };
        let places: BTreeMap<_, _> = course.faces.iter().flat_map(of_face).collect();
        places.into_iter().collect()
    }
}

/// The place on the edge of a face with four corners, at `share` of the way along `edge`.
fn place_on_edge(quad: &[usize], [from, to]: Rung, share: f64) -> [f64; 2] {
    const CORNERS: [[f64; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    let corner = |vertex: usize| {
        let at = quad.iter().position(|id| *id == vertex);
        CORNERS[at.unwrap_or(0)]
    };
    let (from, to) = (corner(from), corner(to));
    [0, 1].map(|axis| from[axis] + share * (to[axis] - from[axis]))
}

/// The two edges of a face that start at the ends of an edge.
fn across(quad: &[usize], [a, b]: Rung) -> [Rung; 2] {
    let at = quad.iter().position(|id| *id == a).unwrap_or(0);
    let step = if quad[(at + 1) % 4] == b { 1 } else { 3 };
    [
        [a, quad[(at + 4 - step) % 4]],
        [b, quad[(at + 2 * step) % 4]],
    ]
}

/// The edge on the other side of a face, with its near end first.
fn opposite(quad: &[usize], [near, far]: Rung) -> Rung {
    let [[_, beside_near], [_, beside_far]] = across(quad, [near, far]);
    [beside_near, beside_far]
}

fn canonical([a, b]: Rung) -> (usize, usize) {
    canonical_edge(a, b)
}

fn invalid(reason: String) -> SubdError {
    SubdError::InvalidCage(reason)
}

#[cfg(test)]
#[path = "insert_edge_tests.rs"]
mod tests;
