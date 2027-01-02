// SPDX-License-Identifier: GPL-2.0-only
//! The start of an edited distance or angle keeps its place (#4430).
//!
//! The solver changes all free coordinates as little as possible, thus a new width moves the two
//! sides of a free rectangle by one half each. A user expects that the first measured point stays
//! and that the other end goes to the new size. In the same way, a new angle turns its second leg
//! about the vertex: the center of an arc slot stays when its sweep changes (slot-center-point-arc-22).

use super::PlacedSketch;
use crate::{
    parameter::ParameterCollection,
    sketch::{PlanarConstraint, Sketch2D, SketchEntityId, SketchPoint2D, SketchSolveOutcome},
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
};
use oblikovati_solve::nonlinear::{SolveOptions, SolveTermination};
use std::collections::BTreeSet;

/// Take `solved` to the place where the starts of the edited sizes did not move. A sketch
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

/// The first points of the distances and the first legs of the angles that got a new size, at their
/// place before the edit.
fn measured_starts(
    placed: &PlacedSketch,
    parameters: &ParameterCollection<u64>,
) -> Vec<SketchPoint2D> {
    let edited = placed.edited_parameters(parameters);
    let relations = placed.geometry.constraints().iter();
    let starts: BTreeSet<SketchEntityId> = relations
        .filter_map(|row| start_of(&placed.geometry, &row.relation))
        .filter(|(parameter, _)| edited.contains(parameter))
        .flat_map(|(_, points)| points)
        .collect();
    let place = |start| placed.geometry.point(start).ok().copied();
    starts.into_iter().filter_map(place).collect()
}

/// The parameter of a size, and the points from which the user measures it.
fn start_of(
    geometry: &Sketch2D,
    relation: &PlanarConstraint,
) -> Option<(u64, Vec<SketchEntityId>)> {
    use PlanarConstraint::{ArcSweep, Distance, ThreePointAngle};
    let (parameter, starts) = match relation {
        Distance {
            points, parameter, ..
        } => (parameter, vec![points[0]]),
        ThreePointAngle {
            vertex,
            points,
            parameter,
            ..
        } => (parameter, vec![*vertex, points[0]]),
        ArcSweep { arc, parameter } => (parameter, center_and_start(geometry, *arc)?),
        _ => return None,
    };
    Some((*parameter, starts))
}

fn center_and_start(geometry: &Sketch2D, arc: SketchEntityId) -> Option<Vec<SketchEntityId>> {
    let arc = geometry.arc(arc).ok()?;
    Some(vec![arc.center, arc.start])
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
