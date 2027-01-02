// SPDX-License-Identifier: GPL-2.0-only

//! Horizontal, vertical, parallel, and perpendicular relations of the lines that the user draws
//! with the mouse (#4308).
//!
//! The end of a line goes to the exact direction before the line is made. Thus the new relation is
//! true at once, and the solver does not move the geometry that the sketch has already.

use super::{
    SketchWireSession,
    curve_picks::{add_unless_repeated, new_relation_id},
    tool_recipe::{Freedom, ToolPoint},
};
use crate::{
    sketch::{
        LineRelation, PlanarConstraint, Sketch2D, SketchConstraintId, SketchDirectionInference,
        SketchEntityId, SketchError, SketchInferenceCandidates, SketchInferencePolicy, allows_type,
    },
    tolerances::CONFUSION_TOL,
};
use oblikovati_api::types::{
    INFER_HORIZONTAL, INFER_PARALLEL, INFER_PERPENDICULAR, INFER_VERTICAL,
    INFERENCE_SCOPE_ALL_GEOMETRY, INFERENCE_SCOPE_CURRENT_COMMAND, SKETCH_INFER_COINCIDENT,
    SketchSettings,
};
use oblikovati_foundation::{RecipeIdAllocator, UnitsOfMeasure};
use oblikovati_parameters::ParameterSheet;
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
    /// Neither end is free of other relations, thus these can fix the direction already.
    can_repeat: bool,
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
            None => SketchInferenceCandidates::new(INFERENCE_SCOPE_CURRENT_COMMAND, &[])?,
        };
        Ok(Some(Self { settings, scope }))
    }

    /// True when a point that the user picks on a curve gets a relation to this curve.
    pub(super) fn keeps_picked_curves(&self) -> bool {
        self.settings.persist_inferred_constraints
            && allows_type(&self.settings, SKETCH_INFER_COINCIDENT)
    }

    /// The sketch point that a new point at this position joins.
    pub(super) fn point_at(
        &self,
        sketch: &Sketch2D,
        at: [f64; 2],
        reach: f64,
    ) -> Result<Option<SketchEntityId>, SketchError> {
        if !self.keeps_picked_curves() {
            return Ok(None);
        }
        let policy = SketchInferencePolicy {
            snap_distance_working: reach,
            ..SketchInferencePolicy::for_units(&UnitsOfMeasure::default())
        };
        let scope = if *self.scope.mode() == INFERENCE_SCOPE_CURRENT_COMMAND {
            SketchInferenceCandidates::new(INFERENCE_SCOPE_ALL_GEOMETRY, &[])?
        } else {
            self.scope.existing_in(sketch)
        };
        sketch.infer_point_coincidence_scoped(at, &[], &self.settings, policy, &scope, &[])
    }

    /// Align the ends of the lines through `points` with the sketch and with each other.
    pub(super) fn align(
        &self,
        sketch: &Sketch2D,
        points: Vec<ToolPoint>,
        units: &UnitsOfMeasure,
    ) -> Result<AlignedLines, SketchError> {
        let policy = SketchInferencePolicy::for_units(units);
        let current = self.with_scope(sketch);
        let mut chain = KnownLines::new(sketch, points)?;
        let relations =
            chain.align_all(&current, policy, self.settings.persist_inferred_constraints)?;
        Ok(AlignedLines {
            points: chain.points,
            relations,
        })
    }

    fn with_scope(&self, sketch: &Sketch2D) -> Self {
        Self {
            settings: self.settings.clone(),
            scope: self.scope.existing_in(sketch),
        }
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
    fn align_all(
        &mut self,
        current: &LineInference,
        policy: SketchInferencePolicy,
        persist: bool,
    ) -> Result<Vec<InferredRelation>, SketchError> {
        let mut relations = Vec::new();
        for line in 0..self.points.len().saturating_sub(1) {
            relations.extend(self.align_line(line, current, policy)?);
        }
        if !persist {
            relations.clear();
        }
        Ok(relations)
    }

    fn new(sketch: &Sketch2D, points: Vec<ToolPoint>) -> Result<Self, SketchError> {
        // A new point that no curve uses is not in the entity index yet.
        let drawn = sketch.points().iter().map(|point| point.id.0);
        let entities = sketch.read_index().entity_ids().iter().map(|id| id.0).max();
        let used = drawn.max().max(entities);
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
        if end.ends_arc {
            return Ok(None);
        }
        let ends = [self.ends[line], self.ends[line + 1]];
        let direction = self.direction(ends, inference, self.policy_for(line, policy))?;
        let relation = direction
            .map(|d| self.adopt(line, d))
            .transpose()?
            .flatten();
        self.record_segment(line, ends)?;
        Ok(relation)
    }

    fn record_segment(
        &mut self,
        line: usize,
        ends: [SketchEntityId; 2],
    ) -> Result<(), SketchError> {
        if ends[0] != ends[1] {
            let id = self.fresh_id();
            self.sketch.add_line(id, ends)?;
            self.lines.insert(id, line);
        }
        Ok(())
    }

    /// Only an exact direction is of use for a line that must not move. The strongest direction
    /// near the line must not hide a second one that is exact.
    fn policy_for(&self, line: usize, policy: SketchInferencePolicy) -> SketchInferencePolicy {
        let (start, end) = (self.points[line].at, self.points[line + 1]);
        if end.owned.is_none() && end.freedom != Freedom::Exact {
            return policy;
        }
        let length = (end.at[0] - start[0]).hypot(end.at[1] - start[1]);
        // The smallest angle is above the rounding error of an angle from a cosine.
        let exact = (CONFUSION_TOL / length).max(CONFUSION_TOL);
        SketchInferencePolicy {
            angle_tolerance_radians: exact.min(policy.angle_tolerance_radians),
            ..policy
        }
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
        let fixed = closes || end.owned.is_some() || end.freedom == Freedom::Exact;
        if fixed && (aligned[0] - end.at[0]).hypot(aligned[1] - end.at[1]) > CONFUSION_TOL {
            return Ok(None);
        }
        if !fixed {
            self.points[line + 1].at = aligned;
            self.sketch.set_position(self.ends[line + 1], aligned)?;
        }
        Ok(Some(self.inferred_relation(line, direction, closes, end)))
    }

    fn inferred_relation(
        &self,
        line: usize,
        direction: SketchDirectionInference,
        closes: bool,
        end: ToolPoint,
    ) -> InferredRelation {
        let start_is_new = line == 0 && is_new(self.points[line]);
        InferredRelation {
            line,
            direction,
            chain_target: direction.target.and_then(|id| self.lines.get(&id).copied()),
            can_repeat: closes || !(start_is_new || is_new(end)),
        }
    }

    fn aligned_end(
        &self,
        start: [f64; 2],
        end: ToolPoint,
        direction: SketchDirectionInference,
    ) -> Result<[f64; 2], SketchError> {
        let keeps_length = end.freedom == Freedom::AtLength;
        if let Some(snapped) = cardinal_end(start, end.at, direction.kind, keeps_length) {
            return Ok(snapped);
        }
        let offset = [end.at[0] - start[0], end.at[1] - start[1]];
        let axis = self.axis_of(direction)?;
        let along = offset[0] * axis[0] + offset[1] * axis[1];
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
    /// out, because it would over-constrain the sketch. Returns the new relations.
    pub(super) fn relate(
        &self,
        sketch: &mut Sketch2D,
        lines: &[SketchEntityId],
        parameters: &ParameterSheet,
        ids: &mut RecipeIdAllocator,
    ) -> Result<Vec<SketchConstraintId>, SketchError> {
        let mut added = Vec::new();
        for inf in &self.relations {
            if let Some(rel) = inf.relation(lines)? {
                let res = apply_inferred(sketch, rel, inf.can_repeat, parameters, ids)?;
                added.extend(res);
            }
        }
        Ok(added)
    }
}

fn apply_inferred(
    sketch: &mut Sketch2D,
    relation: PlanarConstraint,
    can_repeat: bool,
    parameters: &ParameterSheet,
    ids: &mut RecipeIdAllocator,
) -> Result<Option<SketchConstraintId>, SketchError> {
    if can_repeat {
        return add_unless_repeated(sketch, relation, parameters, ids);
    }
    let id = new_relation_id(ids)?;
    sketch.add_constraint(id, relation)?;
    Ok(Some(id))
}

/// A new point that is not on a curve has no relation yet.
fn is_new(point: ToolPoint) -> bool {
    point.owned.is_none() && point.curve.is_none()
}

impl InferredRelation {
    /// `None` when the tool made fewer lines, because the user closed the chain on its start.
    fn relation(&self, lines: &[SketchEntityId]) -> Result<Option<PlanarConstraint>, SketchError> {
        let Some(&line) = lines.get(self.line) else {
            return Ok(None);
        };
        let target = self
            .chain_target
            .map_or(self.direction.target, |index| lines.get(index).copied());
        build_inferred_relation(self.direction.kind, line, target).map(Some)
    }
}

fn cardinal_end(
    start: [f64; 2],
    end: [f64; 2],
    kind: oblikovati_api::types::ConstraintInferenceKind,
    keeps_length: bool,
) -> Option<[f64; 2]> {
    if keeps_length {
        return None;
    }
    match kind {
        k if k == INFER_HORIZONTAL => Some([end[0], start[1]]),
        k if k == INFER_VERTICAL => Some([start[0], end[1]]),
        _ => None,
    }
}

fn build_inferred_relation(
    kind: oblikovati_api::types::ConstraintInferenceKind,
    line: SketchEntityId,
    target: Option<SketchEntityId>,
) -> Result<PlanarConstraint, SketchError> {
    let pair = |relation: LineRelation, t| PlanarConstraint::Lines {
        lines: [line, t],
        relation,
    };
    match (kind, target) {
        (k, None) if k == INFER_HORIZONTAL => Ok(PlanarConstraint::LineHorizontal { line }),
        (k, None) if k == INFER_VERTICAL => Ok(PlanarConstraint::LineVertical { line }),
        (k, Some(t)) if k == INFER_PARALLEL => Ok(pair(LineRelation::Parallel, t)),
        (k, Some(t)) if k == INFER_PERPENDICULAR => Ok(pair(LineRelation::Perpendicular, t)),
        shape => Err(SketchError::Definition(format!(
            "inferred line relation {shape:?}: expected horizontal or vertical without a line, or parallel or perpendicular with a line"
        ))),
    }
}
