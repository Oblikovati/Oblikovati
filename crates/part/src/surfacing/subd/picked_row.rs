// SPDX-License-Identifier: GPL-2.0-only
//! A row of picked cage vertices, and the places that its alignment gives them (#4405).
use super::{
    SubdCage, SubdError,
    chains::{Chain, Edge, chains_of, refused},
};
use crate::vec3;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// A row needs so many vertices.
const FEWEST: usize = 3;

/// What an alignment puts on its target.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AlignedPart {
    /// The vertices of the cage.
    ControlCage,
    /// The points of the smooth surface at these vertices.
    LimitSurface,
}

impl SubdCage {
    /// The picked vertices in the order along their edges, from the first picked vertex on. An open
    /// row starts at one of its ends.
    ///
    /// Example: `let row = cage.row_of(&[3, 1, 2], "contiguous")?;`
    pub(super) fn row_of(&self, picked: &[usize], expected: &str) -> Result<Chain, SubdError> {
        let refuse = || {
            refused(format!(
                "Pick at least {FEWEST} {expected} CVs, got the vertices {picked:?}"
            ))
        };
        let own: BTreeSet<usize> = picked.iter().copied().collect();
        let edges = self.edges_between(&own);
        let chains = chains_of(&edges).map_err(|_| refuse())?;
        let [mut row] = <[Chain; 1]>::try_from(chains).map_err(|_| refuse())?;
        if row.vertices.len() != own.len() || own.len() < FEWEST {
            return Err(refuse());
        }
        row.start_at(picked[0], picked[1]);
        Ok(row)
    }

    /// As [`Self::row_of`], for a row on the border of the cage.
    pub(super) fn border_row_of(&self, picked: &[usize]) -> Result<Chain, SubdError> {
        let row = self.row_of(picked, "border")?;
        let border = self.border();
        let is_inside = |[a, b]: &Edge| !border.contains(&[*a, *b]) && !border.contains(&[*b, *a]);
        match row.edges().iter().any(is_inside) {
            false => Ok(row),
            true => Err(refused(format!(
                "Pick at least {FEWEST} border CVs, got the vertices {picked:?} in the inside"
            ))),
        }
    }

    fn edges_between(&self, own: &BTreeSet<usize>) -> Vec<Edge> {
        let beside = self.vertices_beside();
        let edges = own.iter().flat_map(|a| {
            let others = beside.get(*a).into_iter().flatten();
            let others = others.filter(|b| *a < **b && own.contains(b));
            others.map(|b| [*a, *b]).collect::<Vec<_>>()
        });
        edges.collect()
    }

    /// Put each vertex, or the surface at it, on its target.
    pub(super) fn put_on(
        &mut self,
        targets: &[(usize, [f64; 3])],
        part: AlignedPart,
    ) -> Result<(), SubdError> {
        if part == AlignedPart::LimitSurface {
            return self.move_surface_at(targets);
        }
        for (vertex, target) in targets {
            self.vertices[*vertex] = *target;
        }
        Ok(())
    }
}

impl Chain {
    /// The edges in the order of the row. A closed row has one between its last and first vertex.
    pub(super) fn edges(&self) -> Vec<Edge> {
        let open = self.vertices.windows(2).map(|ends| [ends[0], ends[1]]);
        let last = self
            .vertices
            .last()
            .copied()
            .zip(self.vertices.first().copied());
        let closing = last.filter(|_| self.is_closed).map(|(a, b)| [a, b]);
        open.chain(closing).collect()
    }

    /// The positions of the neighbors in the row of the vertex at `position`.
    pub(super) fn beside(&self, position: usize) -> Vec<usize> {
        let count = self.vertices.len();
        match self.is_closed {
            true => vec![(position + count - 1) % count, (position + 1) % count],
            false => {
                let before = position.checked_sub(1);
                let after = Some(position + 1).filter(|next| *next < count);
                before.into_iter().chain(after).collect()
            }
        }
    }

    fn start_at(&mut self, first: usize, second: usize) {
        let place = |row: &[usize], of: usize| row.iter().position(|vertex| *vertex == of);
        if self.is_closed {
            let turn = place(&self.vertices, first).unwrap_or_default();
            self.vertices.rotate_left(turn);
            if self.vertices.last() == Some(&second) {
                self.vertices[1..].reverse();
            }
        } else if self.vertices.last() == Some(&first) {
            self.vertices.reverse();
        }
    }
}

/// The share of the length of a row at each of its places, from 0 to 1.
///
/// Example: `assert_eq!(shares_along(&[[0.0; 3], [1.0, 0.0, 0.0]]), [0.0, 1.0]);`
pub(super) fn shares_along(places: &[[f64; 3]]) -> Vec<f64> {
    let mut along = vec![0.0];
    for ends in places.windows(2) {
        along.push(along[along.len() - 1] + vec3::dist(ends[0], ends[1]));
    }
    let total = along[along.len() - 1].max(f64::MIN_POSITIVE);
    along.into_iter().map(|length| length / total).collect()
}

#[cfg(test)]
#[path = "picked_row_tests.rs"]
mod tests;
