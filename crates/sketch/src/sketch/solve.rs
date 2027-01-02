// SPDX-License-Identifier: GPL-2.0-only
use super::{
    Sketch2D, SketchConstraintId, SketchError, SketchPoint2D, SketchRelationId, grounded,
    source::source_failure,
};
use crate::parameter::ParameterCollection;
use oblikovati_solve::{
    diagnostics::{ConstraintStructure, analyze_structure, redundant_sources},
    nonlinear::{
        NonlinearResult, PreferenceTermination, SolveError, SolveOptions,
        solve_constraints_with_constants, solve_with_preference,
    },
    residual::evaluate_residuals,
};

/// Immutable solve candidate; callers decide how document health permits adoption.
#[derive(Clone, Debug)]
pub struct SketchSolveOutcome {
    pub(super) candidate: Sketch2D,
    pub(super) numerical: NonlinearResult,
    pub(super) origins: Vec<SketchRelationId>,
    parameter_dependencies: Vec<u64>,
    parameter_stamp: Option<super::parameter_stamp::ParameterStamp>,
    pub(super) operands: Vec<Vec<SketchResidualOperand>>,
    pub(super) equations: Vec<Vec<super::equation_evidence::EquationEvidence>>,
}
/// Identity and accepted value for a variable read by one prepared relation.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchResidualOperand {
    /// Column in the complete pre-elimination sketch variable layout.
    pub column: usize,
    /// A point coordinate when known; other variable kinds remain explicitly unidentified.
    pub point: Option<(super::SketchEntityId, usize)>,
    /// The accepted binary64 operand, not an uncertainty bound.
    pub value: f64,
    /// True when the solver took this point from the supplied grounded anchors.
    pub externally_grounded: bool,
}
/// One raw solver equation with its relation and convergence domain, not a certified bound.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchResidualRow {
    pub relation: SketchRelationId,
    pub equation: usize,
    /// Source-level inputs; a row may use only a subset. Targets are not included.
    pub operands: Vec<SketchResidualOperand>,
    /// Indices into `operands`; None means the equation layout is not yet attributed.
    pub operand_indices: Option<Vec<usize>>,
    /// Complete numeric target list, or None if target attribution is unsupported.
    pub targets: Option<Vec<super::SketchResidualTarget>>,
    pub value: f64,
    pub convergence_domain: oblikovati_solve::residual::ResidualTolerance,
    /// Physical unit of the raw value; unknown rows cannot be qualified by unit.
    pub unit: oblikovati_solve::residual::ResidualValueUnit,
}
impl SketchSolveOutcome {
    /// Retain raw source-ordered evidence; example: `outcome.residual_rows()`.
    pub fn residual_rows(&self) -> Vec<SketchResidualRow> {
        self.numerical
            .evaluation
            .source_rows()
            .iter()
            .enumerate()
            .flat_map(|(source, rows)| self.source_residual_rows(source, rows.clone()))
            .collect()
    }
    fn source_residual_rows(
        &self,
        source: usize,
        rows: std::ops::Range<usize>,
    ) -> impl Iterator<Item = SketchResidualRow> + '_ {
        let relation = self.origins[source];
        rows.enumerate()
            .map(move |(equation, index)| SketchResidualRow {
                relation,
                equation,
                operands: self.operands[source].clone(),
                operand_indices: self.equations[source][equation].operands.clone(),
                targets: self.equations[source][equation].targets.clone(),
                value: self.numerical.evaluation.values()[index],
                convergence_domain: self.numerical.residual_domains[index],
                unit: self.numerical.residual_units[index],
            })
    }
    /// Return whether the captured parameter dependency stamp still matches `parameters`.
    pub fn source_stamp_current(&self, parameters: &ParameterCollection<u64>) -> bool {
        self.parameter_stamp
            .as_ref()
            .is_some_and(|stamp| stamp.matches(parameters, &self.parameter_dependencies))
    }
    pub(super) fn verified_interval_center(
        &self,
        parameters: &ParameterCollection<u64>,
    ) -> Result<Vec<f64>, String> {
        let prepared =
            super::compile::prepare(&self.candidate, parameters).map_err(|e| e.to_string())?;
        let values = self.candidate.variable_values();
        if values.len() != self.numerical.values.len() || prepared.origins != self.origins {
            return Err("interval solve inputs: expected the same unprojected variable and relation identities".into());
        }
        if !exact_values_match(&values, &self.numerical.values) {
            return Err("interval solve values: expected the exact accepted candidate".into());
        }
        for (index, source) in prepared.sources.iter().enumerate() {
            verify_relation(self, source, index, &values)?;
        }
        Ok(values)
    }
    /// Inspect accepted numerical values without changing the input sketch; example: `outcome.candidate()`.
    pub fn candidate(&self) -> &Sketch2D {
        &self.candidate
    }
    /// Inspect convergence separately from DOF; example: `outcome.numerical().termination`.
    pub fn numerical(&self) -> &NonlinearResult {
        &self.numerical
    }
    /// Read directly referenced dimension parameters in first-use order; example: `outcome.parameter_dependencies()`.
    pub fn parameter_dependencies(&self) -> &[u64] {
        &self.parameter_dependencies
    }
    /// Inspect only authored conflicts; use `conflicting_relations()` for structural sources; example: `outcome.conflicting_constraints()`.
    pub fn conflicting_constraints(&self) -> Vec<SketchConstraintId> {
        self.conflicting_relations()
            .into_iter()
            .filter_map(SketchRelationId::authored)
            .collect()
    }
    /// Inspect only authored redundancies; use `redundant_relations()` for structural sources; example: `outcome.redundant_constraints(1e-9)?`.
    pub fn redundant_constraints(
        &self,
        tolerance: f64,
    ) -> Result<Vec<SketchConstraintId>, SketchError> {
        Ok(self
            .redundant_relations(tolerance)?
            .into_iter()
            .filter_map(SketchRelationId::authored)
            .collect())
    }
    /// Inspect all unsatisfied authored and structural relations in source order; example: `outcome.conflicting_relations()`.
    pub fn conflicting_relations(&self) -> Vec<SketchRelationId> {
        // #3802: residual severity can change across platforms; report stable source order.
        let mut sources = self.numerical.conflicts.clone();
        sources.sort_unstable();
        sources
            .into_iter()
            .map(|index| self.origins[index])
            .collect()
    }
    /// Inspect all individually redundant sources, including structural equations; example: `outcome.redundant_relations(1e-9)?`.
    pub fn redundant_relations(
        &self,
        tolerance: f64,
    ) -> Result<Vec<SketchRelationId>, SketchError> {
        Ok(redundant_sources(&self.numerical.evaluation, tolerance)
            .map_err(SolveError::from)?
            .into_iter()
            .map(|index| self.origins[index])
            .collect())
    }
    /// Take the candidate for an explicit document edit; example: `let candidate = outcome.into_candidate()`.
    pub fn into_candidate(self) -> Sketch2D {
        self.candidate
    }
}
impl Sketch2D {
    /// Solve with temporary point targets while preserving authored constraints and actual DOF.
    /// Example: `sketch.solve_with_point_preferences(&parameters, &anchors, &targets, options, || false)?`.
    pub fn solve_with_point_preferences(
        &self,
        parameters: &ParameterCollection<u64>,
        anchors: &[SketchPoint2D],
        targets: &[SketchPoint2D],
        options: SolveOptions,
        cancelled: impl FnMut() -> bool,
    ) -> Result<(SketchSolveOutcome, PreferenceTermination), SketchError> {
        let prepared = grounded::prepare(self, parameters, anchors)?;
        let (preferences, blocked) = self.preferred_coordinates(&prepared, targets)?;
        let result = self.solve_preferred_values(&prepared, &preferences, options, cancelled)?;
        let candidate = self.candidate_values(&prepared.restore(&result.solution.values)?)?;
        let outcome =
            self.build_solve_outcome(parameters, prepared, anchors, candidate, result.solution)?;
        let status = preference_status(blocked, result.preference);
        Ok((outcome, status))
    }

    fn solve_preferred_values(
        &self,
        prepared: &grounded::GroundedSketch,
        preferences: &[(usize, f64)],
        options: SolveOptions,
        cancelled: impl FnMut() -> bool,
    ) -> Result<oblikovati_solve::nonlinear::PreferenceResult, SketchError> {
        solve_with_preference(
            &prepared.warm_start_values(self),
            &prepared.blocks(),
            &prepared.constants,
            preferences,
            options,
            cancelled,
        )
        .map_err(|cause| source_failure(&prepared.origins, cause))
    }

    fn preferred_coordinates(
        &self,
        prepared: &grounded::GroundedSketch,
        targets: &[SketchPoint2D],
    ) -> Result<(Vec<(usize, f64)>, bool), SketchError> {
        let mut seen = std::collections::BTreeSet::new();
        let mut result = Vec::new();
        let mut blocked = false;
        for target in targets {
            blocked |= self.push_preferred_point(prepared, target, &mut seen, &mut result)?;
        }
        Ok((result, blocked))
    }

    fn push_preferred_point(
        &self,
        prepared: &grounded::GroundedSketch,
        target: &SketchPoint2D,
        seen: &mut std::collections::BTreeSet<super::SketchEntityId>,
        result: &mut Vec<(usize, f64)>,
    ) -> Result<bool, SketchError> {
        let index = self.validated_preferred_point_index(target, seen)?;
        let mut blocked = false;
        for (axis, value) in target.position.into_iter().enumerate() {
            let (slot, conflict) = prepared.preference_slot(index * 2 + axis, value);
            if let Some(slot) = slot {
                result.push((slot, value));
            }
            blocked |= conflict;
        }
        Ok(blocked)
    }

    fn validated_preferred_point_index(
        &self,
        target: &SketchPoint2D,
        seen: &mut std::collections::BTreeSet<super::SketchEntityId>,
    ) -> Result<usize, SketchError> {
        if !seen.insert(target.id) || !target.position.iter().all(|value| value.is_finite()) {
            return Err(SketchError::Definition(format!(
                "preferred point {target:?}: expected a unique point with finite coordinates"
            )));
        }
        self.points()
            .iter()
            .position(|point| point.id == target.id)
            .ok_or_else(|| {
                SketchError::Definition(format!(
                    "preferred point {:?}: expected an owned point",
                    target.id
                ))
            })
    }
    /// Solve on owned values with healthy parameter targets; example: `sketch.solve(&parameters, SolveOptions::default(), || false)?`.
    pub fn solve(
        &self,
        parameters: &ParameterCollection<u64>,
        options: SolveOptions,
        cancelled: impl FnMut() -> bool,
    ) -> Result<SketchSolveOutcome, SketchError> {
        self.solve_with_grounded_points(parameters, &[], options, cancelled)
    }
    /// Treat current reference coordinates as constants through the shared solver.
    /// Example: `sketch.solve_with_grounded_points(&parameters, &anchors, options, || false)?`.
    pub fn solve_with_grounded_points(
        &self,
        parameters: &ParameterCollection<u64>,
        anchors: &[SketchPoint2D],
        options: SolveOptions,
        cancelled: impl FnMut() -> bool,
    ) -> Result<SketchSolveOutcome, SketchError> {
        let prepared = grounded::prepare(self, parameters, anchors)?;
        let mut numerical = self.solve_prepared_grounded(&prepared, options, cancelled)?;
        let candidate = self.candidate_values(&prepared.restore(&numerical.values)?)?;
        let candidate = super::arc_sweep_preserve::preserve_free_arc_sweeps(
            self,
            &candidate,
            &prepared,
            anchors,
            &mut numerical,
        )
        .unwrap_or(candidate);
        self.build_solve_outcome(parameters, prepared, anchors, candidate, numerical)
    }
    fn build_solve_outcome(
        &self,
        parameters: &ParameterCollection<u64>,
        prepared: grounded::GroundedSketch,
        anchors: &[SketchPoint2D],
        mut candidate: Sketch2D,
        mut numerical: NonlinearResult,
    ) -> Result<SketchSolveOutcome, SketchError> {
        candidate.refresh_pattern_spacing(parameters);
        numerical.structure = candidate.with_equation_curve_freedom(numerical.structure);
        let operands = residual_operands(self, &prepared, &numerical.values, anchors)?;
        let equations = prepared.equation_evidence(self);
        let deps = prepared.parameter_dependencies;
        let stamp = super::parameter_stamp::ParameterStamp::capture(parameters, &deps);
        let orig = prepared.origins;
        Ok(pack_solve_outcome(
            stamp, equations, operands, orig, candidate, numerical, deps,
        ))
    }
    pub(super) fn solve_prepared_grounded(
        &self,
        prepared: &grounded::GroundedSketch,
        options: SolveOptions,
        cancelled: impl FnMut() -> bool,
    ) -> Result<NonlinearResult, SketchError> {
        solve_constraints_with_constants(
            &prepared.warm_start_values(self),
            &prepared.blocks(),
            &prepared.constants,
            options,
            cancelled,
        )
        .map_err(|cause| source_failure(&prepared.origins, cause))
    }
    /// Inspect local DOF without changing geometry or iterating; example: `sketch.analyze(&parameters, 1e-9)?`.
    pub fn analyze(
        &self,
        parameters: &ParameterCollection<u64>,
        rank_tolerance: f64,
    ) -> Result<ConstraintStructure, SketchError> {
        self.analyze_with_grounded_points(parameters, &[], rank_tolerance)
    }
    /// Inspect active DOF while keeping current reference coordinates exact.
    /// Example: `sketch.analyze_with_grounded_points(&parameters, &anchors, 1e-9)?`.
    pub fn analyze_with_grounded_points(
        &self,
        parameters: &ParameterCollection<u64>,
        anchors: &[SketchPoint2D],
        rank_tolerance: f64,
    ) -> Result<ConstraintStructure, SketchError> {
        let prepared = grounded::prepare(self, parameters, anchors)?;
        let evaluation = evaluate_residuals(&prepared.values, &prepared.blocks())
            .map_err(|cause| source_failure(&prepared.origins, cause.into()))?;
        let structure = analyze_structure(&evaluation, rank_tolerance).map_err(SolveError::from)?;
        Ok(self.with_equation_curve_freedom(structure))
    }
}

#[cfg(test)]
#[path = "solve_tests.rs"]
mod conflict_order_tests;

fn residual_operands(
    sketch: &Sketch2D,
    prepared: &grounded::GroundedSketch,
    values: &[f64],
    anchors: &[SketchPoint2D],
) -> Result<Vec<Vec<SketchResidualOperand>>, SketchError> {
    let restored = prepared.restore(values)?;
    Ok(prepared
        .operand_columns()
        .into_iter()
        .map(|columns| {
            columns
                .into_iter()
                .map(|column| residual_operand(sketch, &restored, anchors, column))
                .collect()
        })
        .collect())
}
fn residual_operand(
    sketch: &Sketch2D,
    values: &[f64],
    anchors: &[SketchPoint2D],
    column: usize,
) -> SketchResidualOperand {
    let point = sketch
        .points()
        .get(column / 2)
        .map(|point| (point.id, column % 2));
    let externally_grounded =
        point.is_some_and(|(id, _)| anchors.iter().any(|anchor| anchor.id == id));
    SketchResidualOperand {
        column,
        point,
        value: values[column],
        externally_grounded,
    }
}

fn pack_solve_outcome(
    parameter_stamp: Option<super::parameter_stamp::ParameterStamp>,
    equations: Vec<Vec<super::equation_evidence::EquationEvidence>>,
    operands: Vec<Vec<SketchResidualOperand>>,
    origins: Vec<SketchRelationId>,
    candidate: Sketch2D,
    numerical: NonlinearResult,
    parameter_dependencies: Vec<u64>,
) -> SketchSolveOutcome {
    SketchSolveOutcome {
        parameter_stamp,
        equations,
        operands,
        origins,
        candidate,
        numerical,
        parameter_dependencies,
    }
}

fn preference_status(blocked: bool, status: PreferenceTermination) -> PreferenceTermination {
    if blocked && status == PreferenceTermination::Converged {
        PreferenceTermination::Unavailable
    } else {
        status
    }
}

fn exact_values_match(first: &[f64], second: &[f64]) -> bool {
    first
        .iter()
        .zip(second)
        .all(|(a, b)| a.to_bits() == b.to_bits())
}

fn verify_relation(
    outcome: &SketchSolveOutcome,
    source: &super::residual::PreparedConstraint,
    index: usize,
    values: &[f64],
) -> Result<(), String> {
    let origin = outcome.origins[index];
    if !operands_match_unprojected(outcome, source, index, values) {
        return Err(format!(
            "interval relation {origin:?}: expected unchanged unprojected operands"
        ));
    }
    let current = super::equation_evidence::rows(&outcome.candidate, origin, source);
    if !same_equation_evidence(&outcome.equations[index], &current) {
        return Err(format!(
            "interval relation {origin:?}: expected unchanged equation inputs and targets"
        ));
    }
    Ok(())
}

fn operands_match_unprojected(
    outcome: &SketchSolveOutcome,
    source: &super::residual::PreparedConstraint,
    index: usize,
    values: &[f64],
) -> bool {
    let operands = &outcome.operands[index];
    operands.len() == source.variables.len()
        && operands.iter().zip(&source.variables).all(|(op, &col)| {
            let expected_pt = outcome
                .candidate
                .points()
                .get(col / 2)
                .map(|point| (point.id, col % 2));
            !op.externally_grounded
                && op.column == col
                && op.point == expected_pt
                && op.value.to_bits() == values[col].to_bits()
        })
}
pub(super) fn same_equation_evidence(
    first: &[super::equation_evidence::EquationEvidence],
    second: &[super::equation_evidence::EquationEvidence],
) -> bool {
    first.len() == second.len()
        && first
            .iter()
            .zip(second)
            .all(|(a, b)| a.operands == b.operands && same_targets(&a.targets, &b.targets))
}
fn same_targets(
    first: &Option<Vec<super::SketchResidualTarget>>,
    second: &Option<Vec<super::SketchResidualTarget>>,
) -> bool {
    match (first, second) {
        (None, None) => true,
        (Some(a), Some(b)) => {
            a.len() == b.len()
                && a.iter()
                    .zip(b)
                    .all(|(a, b)| a.source == b.source && a.value.to_bits() == b.value.to_bits())
        }
        _ => false,
    }
}

#[cfg(test)]
#[path = "solve_operand_tests.rs"]
mod operand_tests;
