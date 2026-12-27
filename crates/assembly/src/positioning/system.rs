// SPDX-License-Identifier: GPL-2.0-only
//! The numerical solve of connected components with the shared constraint core (ADR-0006, ADR-0050).
//!
//! Each component that can move has six variables: a shift in cm and a turn. The turn is the vector
//! of Cayley, scaled with the reach of the component, thus all variables are lengths of one order.
//! The variables start at zero in each round, and a round ends with the motion in the placement.

use super::{
    equation::{MovedFrame, constant},
    least_motion::nearest,
    pose::RigidMotion,
    primitive::Primitive,
    relation::Relation,
    state::Placements,
    vector::{Vec3, length, minus, plus, scaled, unit},
};
use crate::tolerances::{POSITION_ANGLE_TOL, POSITION_LENGTH_TOL, ZERO_NORM_TOL};
use oblikovati_solve::{
    ad::{DualNumber, DualVector},
    nonlinear::{SolveOptions, solve_constraints},
    residual::{
        ResidualBlock, ResidualError, ResidualEvaluation, ResidualSource, ResidualTolerance,
        evaluate_residuals,
    },
};
use std::collections::BTreeMap;

const VARIABLES: usize = 6;
/// A new round starts from the reached placement, thus one round needs few iterations.
const ROUNDS: usize = 6;
const ROUND_ITERATIONS: usize = 40;
/// A round must bring the residual below this part of the last one. Relations that contradict each
/// other stop at one distance from a solution, or push the components away without an end, where
/// a small turn closes a gap. More rounds then only cost time (#4428).
const LEAST_PROGRESS: f64 = 0.5;

/// Where the six variables of one component act.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Handle {
    first: usize,
    pub(crate) pivot: Vec3,
    /// A turn of one radian moves geometry at this distance by the same length.
    pub(crate) reach: f64,
}

/// Relations that are solved together, with the components that can move for them.
pub(crate) struct System<'a> {
    pub(crate) handles: BTreeMap<u64, Handle>,
    sources: Vec<Placed<'a>>,
}

/// One relation with its geometry at the start of the round.
struct Placed<'a> {
    relation: &'a Relation,
    sides: [Option<(Primitive, Option<Handle>)>; 3],
    variables: Vec<usize>,
}

impl<'a> System<'a> {
    /// Prepare `relations` at `placements`; only the components in `free` have variables.
    pub(crate) fn new(relations: &[&'a Relation], placements: &Placements, free: &[u64]) -> Self {
        let handles = handles(relations, placements, free);
        let sources = relations
            .iter()
            .map(|relation| Placed::new(relation, placements, &handles))
            .collect();
        Self { handles, sources }
    }

    pub(crate) fn variable_count(&self) -> usize {
        self.handles.len() * VARIABLES
    }

    fn blocks(&self) -> Vec<ResidualBlock<'_>> {
        let with_rows = self.sources.iter();
        with_rows
            .map(|source| ResidualBlock {
                source,
                variables: &source.variables,
                equations: source.relation.rows.iter().map(|row| row.count()).sum(),
            })
            .collect()
    }

    /// The equations and their derivatives at the present placement.
    pub(crate) fn evaluate(&self) -> Result<ResidualEvaluation, String> {
        let start = vec![0.0; self.variable_count()];
        evaluate_residuals(&start, &self.blocks()).map_err(|cause| cause.to_string())
    }

    /// True when each relation holds. The limits grow with the size of the model, because the
    /// placements of a large model have fewer digits after the point.
    pub(crate) fn holds(&self) -> bool {
        self.unsatisfied().is_empty()
    }

    /// The indexes of the relations that do not hold at the present placement.
    pub(crate) fn unsatisfied(&self) -> Vec<usize> {
        let failed = |source: &Placed<'_>| !source.holds();
        let all = self.sources.iter().enumerate();
        all.filter(|(_, source)| failed(source))
            .map(|(index, _)| index)
            .collect()
    }

    /// Run one round from the present placement, and give the motion of each component.
    fn round(&self) -> Result<Round, String> {
        let options = SolveOptions {
            max_iterations: ROUND_ITERATIONS,
            ..SolveOptions::default()
        };
        let start = vec![0.0; self.variable_count()];
        let solved = solve_constraints(&start, &self.blocks(), options, || false)
            .map_err(|cause| cause.to_string())?;
        let motions = self.handles.iter();
        Ok(Round {
            motions: motions
                .map(|(body, handle)| (*body, handle.motion(&solved.values)))
                .collect(),
            residual: solved.relative_residual,
        })
    }

    /// Solve `relations` from `seed`, and come as near to `start` as the relations permit. The
    /// result is `None` when no solution is near the seed; a placement that is returned satisfies
    /// each relation.
    pub(crate) fn solve(
        relations: &[&'a Relation],
        start: &Placements,
        seed: &Placements,
        free: &[u64],
    ) -> Option<Placements> {
        let reached = Self::converge(relations, seed, free)?;
        Some(nearest(relations, start, reached, free))
    }

    /// Repeat the rounds until the relations hold, or until a round makes no progress.
    pub(crate) fn converge(
        relations: &[&'a Relation],
        placements: &Placements,
        free: &[u64],
    ) -> Option<Placements> {
        let (mut reached, mut last) = (placements.clone(), f64::INFINITY);
        for _ in 0..ROUNDS {
            let system = Self::new(relations, &reached, free);
            if system.holds() {
                return Some(reached);
            }
            if !advance_round(&system, &mut reached, &mut last)? {
                break;
            }
        }
        Self::new(relations, &reached, free)
            .holds()
            .then_some(reached)
    }
}

fn advance_round(system: &System<'_>, reached: &mut Placements, last: &mut f64) -> Option<bool> {
    let round = system.round().ok()?;
    let stuck = round.is_stuck(*last);
    *last = round.residual;
    apply_round_motions(reached, round.motions);
    Some(!stuck)
}

fn apply_round_motions(reached: &mut Placements, motions: BTreeMap<u64, RigidMotion>) {
    for (body, motion) in motions {
        reached.set(body, motion.applied_to(reached.pose(body)));
    }
}

/// The motion of one round, and how far the relations are from a solution.
struct Round {
    motions: BTreeMap<u64, RigidMotion>,
    residual: f64,
}

impl Round {
    fn is_stuck(&self, last: f64) -> bool {
        self.residual > LEAST_PROGRESS * last
    }
}

fn handles(
    relations: &[&Relation],
    placements: &Placements,
    free: &[u64],
) -> BTreeMap<u64, Handle> {
    free.iter()
        .enumerate()
        .map(|(index, &body)| (body, body_handle(relations, placements, index, body)))
        .collect()
}

fn body_handle(
    relations: &[&Relation],
    placements: &Placements,
    index: usize,
    body: u64,
) -> Handle {
    let points = anchor_points(relations, placements, body);
    let sum = points.iter().fold([0.0; 3], |s, &at| plus(s, at));
    let pivot = scaled(sum, 1.0 / points.len().max(1) as f64);
    let far = points
        .iter()
        .map(|&at| length(minus(at, pivot)))
        .fold(0.0_f64, f64::max);
    let reach = if far > ZERO_NORM_TOL { far } else { 1.0 };
    Handle {
        first: index * VARIABLES,
        pivot,
        reach,
    }
}

fn anchor_points(relations: &[&Relation], placements: &Placements, body: u64) -> Vec<Vec3> {
    let sides = relations
        .iter()
        .flat_map(|relation| [&relation.a, &relation.b]);
    let on_body = sides.filter(|anchor| anchor.body == body);
    on_body
        .map(|anchor| anchor.primitive.placed(placements.pose(body)).at)
        .collect()
}

impl Handle {
    /// The turn about `pivot` and the shift that the solved variables describe.
    pub(crate) fn motion(&self, values: &[f64]) -> RigidMotion {
        let part = |i: usize| values[self.first + i];
        let half_turn = [part(3), part(4), part(5)].map(|value| 0.5 * value / self.reach);
        let axis = unit(half_turn).unwrap_or([0.0, 0.0, 1.0]);
        RigidMotion {
            pivot: self.pivot,
            axis,
            angle: 2.0 * length(half_turn).atan(),
            shift: [part(0), part(1), part(2)],
        }
    }

    /// The column of the first of the six variables.
    pub(crate) const fn first(&self) -> usize {
        self.first
    }

    fn variables(&self) -> std::ops::Range<usize> {
        self.first..self.first + VARIABLES
    }
}

impl<'a> Placed<'a> {
    fn new(
        relation: &'a Relation,
        placements: &Placements,
        handles: &BTreeMap<u64, Handle>,
    ) -> Self {
        let side = |a: &super::resolve::Anchor| place_side(a, placements, handles);
        let sides = [
            Some(side(&relation.a)),
            Some(side(&relation.b)),
            relation.third.as_ref().map(side),
        ];
        Self {
            relation,
            variables: collect_side_variables(&sides),
            sides,
        }
    }
}

fn place_side(
    a: &super::resolve::Anchor,
    placements: &Placements,
    handles: &BTreeMap<u64, Handle>,
) -> (Primitive, Option<Handle>) {
    (
        a.primitive.placed(placements.pose(a.body)),
        handles.get(&a.body).copied(),
    )
}

fn collect_side_variables(sides: &[Option<(Primitive, Option<Handle>)>; 3]) -> Vec<usize> {
    let mut vars: Vec<usize> = sides
        .iter()
        .filter_map(|s| s.as_ref()?.1)
        .flat_map(|h| h.variables())
        .collect();
    vars.sort_unstable();
    vars.dedup();
    vars
}

impl<'a> Placed<'a> {
    fn frame(
        &self,
        index: usize,
        variables: &[DualNumber],
    ) -> Result<Option<MovedFrame>, ResidualError> {
        let Some((base, handle)) = &self.sides[index] else {
            return Ok(None);
        };
        let Some(handle) = handle else {
            return fixed_frame(*base).map(Some);
        };
        let first = self.variables.iter().position(|at| *at == handle.first);
        let first = first.ok_or_else(|| {
            ResidualError::Domain(format!("variables of side {index}: expected six columns"))
        })?;
        moved_frame(*base, handle, &variables[first..first + VARIABLES]).map(Some)
    }

    fn holds(&self) -> bool {
        let zeros = vec![0.0; self.variables.len()];
        let rows = DualNumber::seed(&zeros)
            .map_err(ResidualError::from)
            .and_then(|variables| self.evaluate(&variables));
        let Ok(rows) = rows else { return false };
        let size = self.sides.iter().flatten().map(|side| length(side.0.at));
        let size = size.fold(1.0_f64, f64::max);
        rows.iter().enumerate().all(|(index, row)| {
            let limit = match self.equation_tolerance(index) {
                ResidualTolerance::Unitless => POSITION_ANGLE_TOL,
                _ => POSITION_LENGTH_TOL * size,
            };
            row.value().abs() <= limit
        })
    }
}

impl ResidualSource for Placed<'_> {
    fn equation_tolerance(&self, row: usize) -> ResidualTolerance {
        let mut end = 0;
        let owner = self.relation.rows.iter().find(|equation| {
            end += equation.count();
            row < end
        });
        owner.map_or(ResidualTolerance::Unitless, |equation| equation.tolerance())
    }

    fn evaluate(&self, variables: &[DualNumber]) -> Result<Vec<DualNumber>, ResidualError> {
        let expected = || ResidualError::Domain("relation: expected two sides".into());
        let mut a = self.frame(0, variables)?.ok_or_else(expected)?;
        let b = self.frame(1, variables)?.ok_or_else(expected)?;
        let third = self.frame(2, variables)?;
        if self.relation.mirrored {
            let plane = third.as_ref().ok_or_else(expected)?;
            a = mirrored(a, plane)?;
        }
        let mut rows = Vec::new();
        for equation in &self.relation.rows {
            rows.extend(equation.rows(&a, &b, third.as_ref())?);
        }
        Ok(rows)
    }
}

fn fixed_frame(base: Primitive) -> Result<MovedFrame, ResidualError> {
    Ok(MovedFrame {
        base,
        at: constant(base.at)?,
        along: constant(base.along)?,
        across: constant(base.across)?,
        half_turn: constant([0.0; 3])?,
    })
}

fn moved_frame(
    base: Primitive,
    handle: &Handle,
    own: &[DualNumber],
) -> Result<MovedFrame, ResidualError> {
    let [x, y, z, u, v, w] = own else {
        return Err(wrong_variable_count(own.len()));
    };
    let shift = DualVector::new([x.clone(), y.clone(), z.clone()])?;
    let turn = DualVector::new([u.clone(), v.clone(), w.clone()])?.scaled(0.5 / handle.reach)?;
    let arm = turned(&constant(minus(base.at, handle.pivot))?, &turn)?;
    Ok(MovedFrame {
        base,
        at: arm.plus(&shift)?.plus(&constant(handle.pivot)?)?,
        along: turned(&constant(base.along)?, &turn)?,
        across: turned(&constant(base.across)?, &turn)?,
        half_turn: turn,
    })
}

fn wrong_variable_count(count: usize) -> ResidualError {
    ResidualError::Domain(format!(
        "{count} variables of a component: expected {VARIABLES}"
    ))
}

/// The rotation of Cayley: exact for each value of the variables, without a unit condition.
fn turned(a: &DualVector<3>, half_turn: &DualVector<3>) -> Result<DualVector<3>, ResidualError> {
    let once = half_turn.cross(a)?;
    let twice = half_turn.cross(&once)?;
    let size = half_turn.dot(half_turn)?.shifted(1.0)?;
    let factor = DualNumber::constant(2.0)?.quotient(&size)?;
    Ok(a.plus(&once.plus(&twice)?.product(&factor)?)?)
}

fn mirrored(frame: MovedFrame, plane: &MovedFrame) -> Result<MovedFrame, ResidualError> {
    let normal = &plane.along;
    let reflect = |a: &DualVector<3>| -> Result<DualVector<3>, ResidualError> {
        let height = a.dot(normal)?.scaled(2.0)?;
        Ok(a.minus(&normal.product(&height)?)?)
    };
    let from_plane = frame.at.minus(&plane.at)?;
    Ok(MovedFrame {
        base: frame.base,
        at: plane.at.plus(&reflect(&from_plane)?)?,
        along: reflect(&frame.along)?,
        across: reflect(&frame.across)?,
        half_turn: frame.half_turn,
    })
}

#[cfg(test)]
#[path = "system_tests.rs"]
mod tests;
