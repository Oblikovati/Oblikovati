// SPDX-License-Identifier: GPL-2.0-only
//! A chain of lines in which some segments are arcs that continue the segment before them (#4426).
use super::*;
use crate::sketch::{chain_layout::line_chain_indices, commit::tangent_circle};

impl SketchPlacementRecipe {
    /// Replace the segments with `true` in `arcs` by tangent arcs. The chain has only lines
    /// before; the arc centers become new points after the corners of the chain.
    /// Example: `SketchPlacementRecipe::line_chain(&points, false)?.with_tangent_arcs(&[false, true])?`.
    pub(crate) fn with_tangent_arcs(mut self, arcs: &[bool]) -> Result<Self, SketchError> {
        let corners = self.points.len();
        let closed = self.members.len() == corners;
        let mut before = None;
        for (segment, ends) in line_chain_indices(corners, closed).enumerate() {
            let [start, end] = ends.map(|index| self.points[index]);
            before = Some(match (arcs.get(segment), before) {
                (Some(true), Some(along)) => self.bend(segment, ends, along)?,
                (Some(true), None) => return Err(first_arc(start, end)),
                _ => [end[0] - start[0], end[1] - start[1]],
            });
        }
        // The typed length and angle belong to a line; the last segment can be an arc.
        if arcs.last() == Some(&true) {
            self.fields.clear();
        }
        self.validate()?;
        Ok(self)
    }

    fn tangent_to_previous(&self, segment: usize) -> SketchPlacementRelation {
        let before = segment - 1;
        match self.members[before].geometry {
            SketchPlacementGeometry::Path(SketchPathMember::Arc { .. }) => {
                SketchPlacementRelation::CircularTangent([before, segment])
            }
            _ => SketchPlacementRelation::LineTangent {
                line: before,
                curve: segment,
            },
        }
    }

    /// Make an arc of a line; returns the direction in which the arc ends.
    fn bend(
        &mut self,
        segment: usize,
        ends: [usize; 2],
        along: [f64; 2],
    ) -> Result<[f64; 2], SketchError> {
        let [start, end] = ends.map(|index| self.points[index]);
        let (center, counter_clockwise) = tangent_circle(start, along, end)?;
        self.relations.push(self.tangent_to_previous(segment));
        self.members[segment].geometry = SketchPlacementGeometry::Path(SketchPathMember::Arc {
            center: self.points.len(),
            endpoints: ends,
            counter_clockwise,
        });
        self.points.push(center);
        Ok(leaving_direction(center, end, counter_clockwise))
    }
}

/// The direction of an arc at its end.
fn leaving_direction(center: [f64; 2], end: [f64; 2], counter_clockwise: bool) -> [f64; 2] {
    let radial = [end[0] - center[0], end[1] - center[1]];
    if counter_clockwise {
        [-radial[1], radial[0]]
    } else {
        [radial[1], -radial[0]]
    }
}

fn first_arc(start: [f64; 2], end: [f64; 2]) -> SketchError {
    SketchError::Definition(format!(
        "tangent arc from {start:?} to {end:?}: expected a segment before it in the chain"
    ))
}
