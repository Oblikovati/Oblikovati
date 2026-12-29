// SPDX-License-Identifier: GPL-2.0-only
//! The start of an edited distance keeps its place (#4430).
//!
//! The solver changes all free coordinates as little as possible, thus a new width moves the two
//! sides of a free rectangle by one half each. A user expects that the first measured point stays
//! and that the other end goes to the new size.

use super::PlacedSketch;
use crate::{
    parameter::ParameterCollection,
    sketch::{PlanarConstraint, Sketch2D, SketchEntityId, SketchPoint2D, SketchSolveOutcome},
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
};
use oblikovati_solve::nonlinear::{SolveOptions, SolveTermination};
use std::collections::BTreeSet;

/// Take `solved` to the place where the starts of the edited distances did not move. A sketch
/// whose relations move a start anyway keeps `solved`.
pub(super) fn keep_measured_starts(
    placed: &PlacedSketch,
    parameters: &ParameterCollection<u64>,
    anchors: &[SketchPoint2D],
    options: SolveOptions,
    solved: SketchSolveOutcome,
    poll: &mut impl FnMut() -> bool,
) -> SketchSolveOutcome {
    let starts = measured_starts(placed, parameters);
    let converged = solved.numerical().termination == SolveTermination::Converged;
    if !converged || stay_in_place(solved.candidate(), &starts) {
        return solved;
    }
    solved
        .candidate()
        .solve_with_point_preferences(parameters, anchors, &starts, options, poll)
        .ok()
        .and_then(|(held, _)| keeps(&held, &starts).then_some(held))
        .unwrap_or(solved)
}

/// The first points of the distances that got a new size, at their place before the edit.
fn measured_starts(
    placed: &PlacedSketch,
    parameters: &ParameterCollection<u64>,
) -> Vec<SketchPoint2D> {
    let edited = placed.edited_parameters(parameters);
    let relations = placed.geometry.constraints().iter();
    let starts: BTreeSet<SketchEntityId> = relations
        .filter_map(|row| match row.relation {
            PlanarConstraint::Distance {
                points, parameter, ..
            } => edited.contains(&parameter).then_some(points[0]),
            _ => None,
        })
        .collect();
    let place = |start| placed.geometry.point(start).ok().copied();
    starts.into_iter().filter_map(place).collect()
}

fn keeps(outcome: &SketchSolveOutcome, starts: &[SketchPoint2D]) -> bool {
    outcome.numerical().termination == SolveTermination::Converged
        && stay_in_place(outcome.candidate(), starts)
}

fn stay_in_place(geometry: &Sketch2D, starts: &[SketchPoint2D]) -> bool {
    starts.iter().all(|start| {
        geometry.point(start.id).is_ok_and(|now| {
            let [x, y] = [0, 1].map(|axis| now.position[axis] - start.position[axis]);
            x.hypot(y) <= GEOMETRIC_COINCIDENCE_TOL
        })
    })
}

#[cfg(test)]
#[path = "edited_distance_tests.rs"]
mod tests;
