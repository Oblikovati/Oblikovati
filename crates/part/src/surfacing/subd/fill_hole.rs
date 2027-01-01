// SPDX-License-Identifier: GPL-2.0-only
//! New faces in the holes of a cage (#4405).
use super::{
    SubdCage, SubdError,
    chains::{Edge, refused},
};
use crate::vec3;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// The faces that close a hole.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HoleFill {
    /// Faces with four corners around a new vertex. An odd border gets one face with three.
    Several,
    /// One face with all corners of the hole.
    Single,
}

impl SubdCage {
    /// Close each hole that has one of the `edges` in its border.
    ///
    /// Example: `let made = cage.with_filled_holes(&[[0, 1]], HoleFill::Single)?;`
    pub(crate) fn with_filled_holes(
        &self,
        edges: &[Edge],
        fill: HoleFill,
    ) -> Result<SubdCage, SubdError> {
        let next = self.next_on_border()?;
        let (mut made, mut closed) = (self.clone(), BTreeSet::new());
        for edge in edges {
            let start = start_on_border(*edge, &next)?;
            if !closed.contains(&start) {
                let hole = hole_from(start, &next);
                closed.extend(hole.iter().copied());
                made.close_hole(hole, fill);
            }
        }
        let faces = made.faces.clone();
        made.with_faces(faces)
    }

    /// The next vertex along the border from each vertex of it.
    fn next_on_border(&self) -> Result<BTreeMap<usize, usize>, SubdError> {
        let mut next = BTreeMap::new();
        for [a, b] in self.border() {
            if next.insert(a, b).is_some() {
                return Err(refused(format!(
                    "two holes meet at vertex {a}, expected a hole with one simple border"
                )));
            }
        }
        Ok(next)
    }

    fn close_hole(&mut self, hole: Vec<usize>, fill: HoleFill) {
        let count = hole.len();
        if fill == HoleFill::Single || count <= 4 {
            self.faces.push(hole);
            return;
        }
        let places = hole.iter().map(|vertex| self.vertices[*vertex]);
        let middle = vec3::scale(places.fold([0.0; 3], vec3::add), 1.0 / count as f64);
        let center = self.vertices.len();
        self.vertices.push(middle);
        for first in (0..count).step_by(2) {
            let corners = [0, 1, 2].map(|step| hole[(first + step) % count]);
            let used = if first + 1 == count { 2 } else { 3 };
            self.faces.push([&[center], &corners[..used]].concat());
        }
    }
}

/// The border of a hole against the direction of the faces around it.
fn start_on_border([a, b]: Edge, next: &BTreeMap<usize, usize>) -> Result<usize, SubdError> {
    match (next.get(&a) == Some(&b), next.get(&b) == Some(&a)) {
        (true, _) => Ok(a),
        (_, true) => Ok(b),
        _ => Err(refused(format!(
            "edge {:?} is between two faces, expected an edge of the border",
            [a, b]
        ))),
    }
}

fn hole_from(start: usize, next: &BTreeMap<usize, usize>) -> Vec<usize> {
    let mut hole = vec![start];
    let mut at = next[&start];
    while at != start {
        hole.push(at);
        at = next[&at];
    }
    hole.reverse();
    hole
}

#[cfg(test)]
#[path = "fill_hole_tests.rs"]
mod tests;
