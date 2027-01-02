// SPDX-License-Identifier: GPL-2.0-only
//! The sides of an offset loop keep one distance (#4430). Only the first side has a dimension; each
//! other side gets its distance from the first side, thus one dimension moves the full loop.

use super::{
    PlanarConstraint, Sketch2D, SketchEntityId, SketchError, line_residual::signed_offset,
};
use oblikovati_solve::{ad::DualNumber, residual::ResidualError};
use std::collections::{BTreeMap, BTreeSet};

/// A source line and its offset.
type LinePair = [SketchEntityId; 2];

/// Where the two pairs start in the variables: each pair has a point of the offset, and then the
/// two ends of its source.
const PAIR_STARTS: [usize; 2] = [0, 6];

impl Sketch2D {
    /// The relation that gives `pair` the distance of `reference`. Each pair is a source line and
    /// its offset. The sides come from the geometry, and an edit of the distance keeps them.
    ///
    /// # Errors
    /// Names an entity that is not a line, and a line without a direction.
    ///
    /// # Example
    /// `sketch.equal_offset_relation([bottom, bottom_offset], [left, left_offset])?`
    pub fn equal_offset_relation(
        &self,
        reference: [SketchEntityId; 2],
        pair: [SketchEntityId; 2],
    ) -> Result<PlanarConstraint, SketchError> {
        let points = self.equal_offset_points([reference, pair])?;
        let refused = |cause: ResidualError| {
            SketchError::Definition(format!(
                "equal offset of {reference:?} and {pair:?}: expected lines with a direction: {cause}"
            ))
        };
        let variables = self.point_constants(&points, refused)?;
        let [first, second] = distances(&variables).map_err(refused)?;
        Ok(PlanarConstraint::EqualOffset {
            reference,
            pair,
            opposite: first.value() * second.value() < 0.0,
        })
    }

    pub(super) fn equal_offset_points(
        &self,
        pairs: [[SketchEntityId; 2]; 2],
    ) -> Result<Vec<SketchEntityId>, SketchError> {
        let mut points = Vec::with_capacity(6);
        for [source, offset] in pairs {
            points.push(self.line(offset)?.endpoints[0]);
            points.extend(self.line(source)?.endpoints);
        }
        Ok(points)
    }

    /// Give the sides that follow a retired side a new reference: the first side that stays. The
    /// relation of that side to the retired one is lost, and the others keep one distance with it.
    pub(super) fn hand_over_offset_reference(&mut self, retired: &BTreeSet<SketchEntityId>) {
        let mut heirs: BTreeMap<LinePair, (LinePair, bool)> = BTreeMap::new();
        let is_lost = |lines: &LinePair| lines.iter().any(|line| retired.contains(line));
        for (reference, pair, opposite) in self.equal_offsets_mut() {
            if !is_lost(reference) || is_lost(pair) {
                continue;
            }
            let Some((heir, heir_opposite)) = heirs.get(reference) else {
                heirs.insert(*reference, (*pair, *opposite));
                continue;
            };
            *reference = *heir;
            *opposite ^= *heir_opposite;
        }
    }

    fn equal_offsets_mut(
        &mut self,
    ) -> impl Iterator<Item = (&mut LinePair, &mut LinePair, &mut bool)> {
        self.constraints
            .iter_mut()
            .filter_map(|row| match &mut row.relation {
                PlanarConstraint::EqualOffset {
                    reference,
                    pair,
                    opposite,
                } => Some((reference, pair, opposite)),
                _ => None,
            })
    }
}

/// The distances of the two pairs, each positive on the left side of its source.
fn distances(variables: &[DualNumber]) -> Result<[DualNumber; 2], ResidualError> {
    let [first, second] = PAIR_STARTS;
    Ok([
        signed_offset(variables, first + 2, first)?,
        signed_offset(variables, second + 2, second)?,
    ])
}

pub(super) fn equal_offset_residual(
    variables: &[DualNumber],
    opposite: bool,
) -> Result<Vec<DualNumber>, ResidualError> {
    let [first, second] = distances(variables)?;
    let second = second.scaled(if opposite { -1.0 } else { 1.0 })?;
    Ok(vec![first.minus(&second)?])
}

#[cfg(test)]
#[path = "equal_offset_tests.rs"]
mod tests;
