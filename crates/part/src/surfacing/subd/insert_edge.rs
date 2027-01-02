// SPDX-License-Identifier: GPL-2.0-only
//! A new edge beside an edge of a cage (#4405).
//!
//! A cage has no vertex in the middle of an edge, thus the new edge goes on through each face with
//! four corners. It ends at the border, at a face with another number of corners, or at its start.
use super::{
    SubdCage, SubdError, canonical_edge,
    split::{FacePlace, NewVertices},
};
use crate::vec3;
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
    /// The distance in cm from the selected edge, which takes the place of `location`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distance_cm: Option<f64>,
    /// The new edge starts on the selected edge and goes away from it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub crosses: bool,
    /// The new edge divides only the face beside the selected edge.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_in_one_face: bool,
}

impl EdgeInsertion {
    /// One edge in the middle of the faces beside the selected edge.
    pub const MIDDLE: Self = Self {
        location: 0.5,
        is_on_both_sides: false,
        keeps_surface: false,
        distance_cm: None,
        crosses: false,
        is_in_one_face: false,
    };

    fn at_share(self, location: f64) -> Self {
        Self {
            location,
            distance_cm: None,
            ..self
        }
    }

    /// The place of the new vertex on an edge with this length.
    fn share_of(self, length: f64) -> Result<f64, SubdError> {
        match self.distance_cm {
            None => Ok(self.location),
            Some(far) if far > 0.0 && far < length => Ok(far / length),
            Some(far) => Err(invalid(format!(
                "distance {far} cm, expected more than 0 and less than {length} cm"
            ))),
        }
    }

    fn check(self, edges: usize) -> Result<(), SubdError> {
        let location = self.location;
        let is_inside = location > 0.0 && location < 1.0;
        match is_inside || self.distance_cm.is_some() {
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
            if insertion.crosses {
                made = made.with_edge_across(*edge, insertion)?;
                continue;
            }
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
        let mut made = self.clone();
        let course = self.course_from(start, insertion)?;
        let shares = self.shares_on(&course, insertion)?;
        let rungs = course.rungs.iter().zip(&shares);
        let new = rungs.map(|(rung, share)| made.split_edge(*rung, *share));
        let new: Vec<usize> = new.collect();
        for (face, ends) in &course.faces {
            made.divide_face(*face, ends.map(|rung| new[rung]))?;
        }
        if insertion.keeps_surface {
            let places = self.places_on(&course, &new, &shares);
            made.move_to_surface_of(self, &places)?;
        }
        Ok(made)
    }

    fn shares_on(&self, course: &Course, insertion: EdgeInsertion) -> Result<Vec<f64>, SubdError> {
        let rungs = course.rungs.iter();
        let length = |[a, b]: &Rung| vec3::dist(self.vertices[*a], self.vertices[*b]);
        rungs.map(|rung| insertion.share_of(length(rung))).collect()
    }

    /// New edges that start on an edge, at the same distance from one of its ends or from both.
    fn with_edge_across(
        &self,
        [a, b]: Rung,
        insertion: EdgeInsertion,
    ) -> Result<SubdCage, SubdError> {
        let share = insertion.share_of(vec3::dist(self.vertices[a], self.vertices[b]))?;
        let at = |location| insertion.at_share(location);
        if !insertion.is_on_both_sides {
            return self.with_edge_beside([a, b], at(share));
        }
        let near = share.min(1.0 - share);
        let made = self.with_edge_beside([a, b], at(near))?;
        let middle = self.vertices.len();
        // The second edge goes on the longer part of the divided edge.
        match near < 0.5 {
            true => made.with_edge_beside([b, middle], at(near / (1.0 - near))),
            false => Ok(made),
        }
    }

    /// A face with four corners on one side of an edge. The side along the edge comes first.
    fn quad_beside(&self, edge: Rung) -> Result<usize, SubdError> {
        let sides = [edge, [edge[1], edge[0]]].into_iter();
        let mut faces = sides.filter_map(|side| self.face_along(side));
        let quad = faces.find(|face| self.faces[*face].len() == 4);
        quad.ok_or_else(|| {
            let reason = format!("edge {edge:?}: expected a face with four corners beside it");
            invalid(reason)
        })
    }

    /// The way of the new edge from the face at `start`.
    fn course_from(&self, start: Rung, insertion: EdgeInsertion) -> Result<Course, SubdError> {
        let first = self.quad_beside(start)?;
        let quad = &self.faces[first];
        let [left, right] = match insertion.crosses {
            true => [start, opposite(quad, start)],
            false => across(quad, start),
        };
        let mut course = Course {
            rungs: vec![left, right],
            faces: vec![(first, [0, 1])],
        };
        if insertion.is_in_one_face {
            return Ok(course);
        }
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

    fn places_on(&self, course: &Course, new: &[usize], shares: &[f64]) -> NewVertices {
        let of_face = |(face, ends): &(usize, [usize; 2])| {
            ends.map(|rung| {
                let at = place_on_edge(&self.faces[*face], course.rungs[rung], shares[rung]);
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
