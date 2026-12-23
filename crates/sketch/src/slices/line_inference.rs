// SPDX-License-Identifier: GPL-2.0-only

//! Horizontal, vertical, parallel, and perpendicular relations of the lines that the user draws
//! with the mouse (#4308).
//!
//! The end of a line goes to the exact direction before the line is made. Thus the new relation is
//! true at once, and the solver does not move the geometry that the sketch has already.

use super::{
    SketchWireSession,
    tool_recipe::{Freedom, ToolPoint},
};
use crate::{
    sketch::{
        LineRelation, PlanarConstraint, Sketch2D, SketchConstraintId, SketchDirectionInference,
        SketchEntityId, SketchError, SketchInferenceCandidates, SketchInferencePolicy,
    },
    tolerances::CONFUSION_TOL,
};
use oblikovati_api::types::{
    INFER_HORIZONTAL, INFER_PARALLEL, INFER_PERPENDICULAR, INFER_VERTICAL,
    INFERENCE_SCOPE_ALL_GEOMETRY, SketchSettings,
};
use oblikovati_foundation::{RecipeIdAllocator, UnitsOfMeasure};
use oblikovati_parameters::ParameterSheet;
use oblikovati_solve::nonlinear::SolveOptions;
use std::collections::BTreeMap;

/// What the inference may use: the settings of the document and the geometry that is in scope.
pub(crate) struct LineInference {
    settings: SketchSettings,
    scope: SketchInferenceCandidates,
}

/// The line ends after alignment, and the relation of each line that has one.
pub(super) struct AlignedLines {
    pub points: Vec<ToolPoint>,
    relations: Vec<InferredRelation>,
}

struct InferredRelation {
    line: usize,
    direction: SketchDirectionInference,
    /// The other line, when it is a line of the same chain.
    chain_target: Option<usize>,
    /// The end was not free, thus other relations can already fix the direction.
    fixed_end: bool,
}

impl LineInference {
    /// `None` when the document wants no relations from the mouse.
    pub(super) fn of(
        session: &SketchWireSession,
        sketch: u64,
    ) -> Result<Option<Self>, SketchError> {
        let settings = session.settings().clone();
        if !settings.infer_constraints || !settings.auto_apply_constraints {
            return Ok(None);
        }
        let scope = match session.inference_scope(sketch) {
            Some((mode, entities)) => {
                let entities: Vec<_> = entities.iter().copied().map(SketchEntityId).collect();
                SketchInferenceCandidates::new(mode.clone(), &entities)?
            }
            None => SketchInferenceCandidates::new(INFERENCE_SCOPE_ALL_GEOMETRY, &[])?,
        };
        Ok(Some(Self { settings, scope }))
    }

    /// Align the ends of the lines through `points` with the sketch and with each other.
    pub(super) fn align(
        &self,
        sketch: &Sketch2D,
        points: Vec<ToolPoint>,
        units: &UnitsOfMeasure,
    ) -> Result<AlignedLines, SketchError> {
        let policy = SketchInferencePolicy::for_units(units);
        let current = Self {
            settings: self.settings.clone(),
            scope: self.scope.existing_in(sketch),
        };
        let mut chain = KnownLines::new(sketch, points)?;
        let mut relations = Vec::new();
        for line in 0..chain.points.len().saturating_sub(1) {
            relations.extend(chain.align_line(line, &current, policy)?);
        }
        if !self.settings.persist_inferred_constraints {
            relations.clear();
        }
        Ok(AlignedLines {
            points: chain.points,
            relations,
        })
    }
}

/// A copy of the sketch that gets the lines of the chain one after the other. A line must not be
/// parallel to itself, thus the inference runs before the line is in the copy.
struct KnownLines {
    sketch: Sketch2D,
    points: Vec<ToolPoint>,
    next_id: u64,
    /// The entity of each chain point in the copy.
    ends: Vec<SketchEntityId>,
    /// The entity of each chain line in the copy, with its place in the chain.
    lines: BTreeMap<SketchEntityId, usize>,
}

impl KnownLines {
    fn new(sketch: &Sketch2D, points: Vec<ToolPoint>) -> Result<Self, SketchError> {
        let used = sketch.read_index().entity_ids().iter().map(|id| id.0).max();
        let mut known = Self {
            sketch: sketch.clone(),
            next_id: used.unwrap_or_default(),
            ends: Vec::with_capacity(points.len()),
            points,
            lines: BTreeMap::new(),
        };
        if let Some(first) = known.points.first().copied() {
            known.add_end(first)?;
        }
        Ok(known)
    }

    fn fresh_id(&mut self) -> SketchEntityId {
        self.next_id += 1;
        SketchEntityId(self.next_id)
    }

    fn add_end(&mut self, point: ToolPoint) -> Result<(), SketchError> {
        let id = match point.owned {
            Some(owned) => owned,
            None => {
                let id = self.fresh_id();
                self.sketch.add_defining_point(id, point.at)?;
                id
            }
        };
        self.ends.push(id);
        Ok(())
    }

    fn align_line(
        &mut self,
        line: usize,
        inference: &LineInference,
        policy: SketchInferencePolicy,
    ) -> Result<Option<InferredRelation>, SketchError> {
        let end = self.points[line + 1];
        self.add_end(end)?;
        let ends = [self.ends[line], self.ends[line + 1]];
        let direction = self.direction(ends, inference, policy)?;
        let relation = direction
            .map(|direction| self.adopt(line, direction))
            .transpose()?
            .flatten();
        if ends[0] != ends[1] {
            let id = self.fresh_id();
            self.sketch.add_line(id, ends)?;
            self.lines.insert(id, line);
        }
        Ok(relation)
    }

    fn direction(
        &mut self,
        ends: [SketchEntityId; 2],
        inference: &LineInference,
        policy: SketchInferencePolicy,
    ) -> Result<Option<SketchDirectionInference>, SketchError> {
        let current: Vec<_> = self.lines.keys().copied().collect();
        // The ends are protected: this module moves only the end that the user can move.
        let report = self.sketch.infer_owned_line_placement_scoped(
            ends,
            [true, true],
            &inference.settings,
            policy,
            &inference.scope,
            &current,
        )?;
        Ok(report.direction)
    }

    /// Move the free end to the direction. A fixed end takes the relation only when it is exact.
    fn adopt(
        &mut self,
        line: usize,
        direction: SketchDirectionInference,
    ) -> Result<Option<InferredRelation>, SketchError> {
        let (start, end) = (self.points[line].at, self.points[line + 1]);
        let aligned = self.aligned_end(start, end, direction)?;
        // A click on the first point closes the chain, thus this end must stay there.
        let closes = line > 0 && end.at == self.points[0].at;
        let fixed_end = closes || end.owned.is_some() || end.freedom == Freedom::Exact;
        let miss = (aligned[0] - end.at[0]).hypot(aligned[1] - end.at[1]);
        if fixed_end && miss > CONFUSION_TOL {
            return Ok(None);
        }
        if !fixed_end {
            self.points[line + 1].at = aligned;
            self.sketch.set_position(self.ends[line + 1], aligned)?;
        }
        Ok(Some(InferredRelation {
            line,
            direction,
            chain_target: direction.target.and_then(|id| self.lines.get(&id).copied()),
            fixed_end,
        }))
    }

    fn aligned_end(
        &self,
        start: [f64; 2],
        end: ToolPoint,
        direction: SketchDirectionInference,
    ) -> Result<[f64; 2], SketchError> {
        let offset = [end.at[0] - start[0], end.at[1] - start[1]];
        let axis = self.axis_of(direction)?;
        let along = offset[0] * axis[0] + offset[1] * axis[1];
        let keeps_length = end.freedom == Freedom::AtLength;
        // The other coordinate of a horizontal or vertical line stays on the grid.
        if !keeps_length && direction.kind == INFER_HORIZONTAL {
            return Ok([end.at[0], start[1]]);
        }
        if !keeps_length && direction.kind == INFER_VERTICAL {
            return Ok([start[0], end.at[1]]);
        }
        let reach = if keeps_length {
            offset[0].hypot(offset[1]).copysign(along)
        } else {
            along
        };
        Ok([start[0] + axis[0] * reach, start[1] + axis[1] * reach])
    }

    /// The unit direction that the line must have.
    fn axis_of(&self, direction: SketchDirectionInference) -> Result<[f64; 2], SketchError> {
        let Some(target) = direction.target else {
            let vertical = direction.kind == INFER_VERTICAL;
            return Ok(if vertical { [0.0, 1.0] } else { [1.0, 0.0] });
        };
        let [a, b] = self.sketch.line(target)?.endpoints;
        let (a, b) = (
            self.sketch.point(a)?.position,
            self.sketch.point(b)?.position,
        );
        let length = (b[0] - a[0]).hypot(b[1] - a[1]);
        let along = [(b[0] - a[0]) / length, (b[1] - a[1]) / length];
        let across = direction.kind == INFER_PERPENDICULAR;
        Ok(if across { [-along[1], along[0]] } else { along })
    }
}

impl AlignedLines {
    /// Add the relations to the lines that the tool made. A relation that says nothing new is left
    /// out, because it would over-constrain the sketch.
    pub(super) fn relate(
        &self,
        sketch: &mut Sketch2D,
        lines: &[SketchEntityId],
        parameters: &ParameterSheet,
        ids: &mut RecipeIdAllocator,
    ) -> Result<(), SketchError> {
        for inferred in &self.relations {
            let Some(relation) = inferred.relation(lines)? else {
                continue;
            };
            let id = ids.allocate().map_err(|cause| {
                SketchError::Definition(format!("inferred line relation: {cause}"))
            })?;
            let mut candidate = sketch.clone();
            candidate.add_constraint(SketchConstraintId(id), relation)?;
            let repeats = inferred.fixed_end
                && redundant(&candidate, parameters)? > redundant(sketch, parameters)?;
            if !repeats {
                *sketch = candidate;
            }
        }
        Ok(())
    }
}

fn redundant(sketch: &Sketch2D, parameters: &ParameterSheet) -> Result<usize, SketchError> {
    let tolerance = SolveOptions::default().rank_tolerance;
    let structure = sketch.analyze(parameters, tolerance)?;
    Ok(structure.redundant_equations)
}

impl InferredRelation {
    /// `None` when the tool made fewer lines, because the user closed the chain on its start.
    fn relation(&self, lines: &[SketchEntityId]) -> Result<Option<PlanarConstraint>, SketchError> {
        let Some(&line) = lines.get(self.line) else {
            return Ok(None);
        };
        let target = match self.chain_target {
            Some(index) => lines.get(index).copied(),
            None => self.direction.target,
        };
        let pair = |relation: LineRelation, target| PlanarConstraint::Lines {
            lines: [line, target],
            relation,
        };
        match (self.direction.kind, target) {
            (INFER_HORIZONTAL, None) => Ok(Some(PlanarConstraint::LineHorizontal { line })),
            (INFER_VERTICAL, None) => Ok(Some(PlanarConstraint::LineVertical { line })),
            (INFER_PARALLEL, Some(target)) => Ok(Some(pair(LineRelation::Parallel, target))),
            (INFER_PERPENDICULAR, Some(target)) => {
                Ok(Some(pair(LineRelation::Perpendicular, target)))
            }
            shape => Err(SketchError::Definition(format!(
                "inferred line relation {shape:?}: expected horizontal or vertical without a \
                 line, or parallel or perpendicular with a line"
            ))),
        }
    }
}
