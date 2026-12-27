// SPDX-License-Identifier: GPL-2.0-only
//! Conditional Krawczyk check on a retained solve, not an operation gate.
mod krawczyk;
use super::{
    SketchIntervalTarget, SketchRelationId, SketchSolveOutcome,
    interval_equations::enclosure::Enclosure,
};
use crate::parameter::ParameterCollection;
use oblikovati_solve::nonlinear::SolveTermination;

/// An explicit point-value assumption for one authored fixed coordinate.
#[derive(Clone, Debug, PartialEq)]
pub struct FixedCoordinateAssumption {
    pub relation: SketchRelationId,
    pub equation: usize,
    pub value: f64,
}
/// Conditional root enclosure, assuming the supplied target bounds and interval backend are valid.
#[derive(Clone, Debug, PartialEq)]
pub struct ConditionalSketchRoot {
    sketch: super::Sketch2D,
    center: Vec<f64>,
    input_box: Vec<[f64; 2]>,
    enclosure: Vec<[f64; 2]>,
    relations: Vec<(SketchRelationId, usize)>,
    /// Retained solve evidence supplies operand and equation identities.
    source_rows: Vec<super::SketchResidualRow>,
    preconditioner: Vec<Vec<f64>>,
    targets: Vec<SketchIntervalTarget>,
    parameter_bounds: Option<Vec<super::ConditionalParameterBound>>,
    fixed_assumptions: Vec<FixedCoordinateAssumption>,
    contraction_upper: f64,
}
impl ConditionalSketchRoot {
    /// Read the retained accepted sketch; example: `root.sketch()`.
    pub fn sketch(&self) -> &super::Sketch2D {
        &self.sketch
    }
    /// Read the accepted center; example: `root.center()`.
    pub fn center(&self) -> &[f64] {
        &self.center
    }
    /// Read the assumed input box; example: `root.input_box()`.
    pub fn input_box(&self) -> &[[f64; 2]] {
        &self.input_box
    }
    /// Read the conditional root bounds; example: `root.enclosure()`.
    pub fn enclosure(&self) -> &[[f64; 2]] {
        &self.enclosure
    }
    /// Read equation identities; example: `root.relations()`.
    pub fn relations(&self) -> &[(SketchRelationId, usize)] {
        &self.relations
    }
    /// Read the accepted solve evidence; example: `root.source_rows()`.
    pub fn source_rows(&self) -> &[super::SketchResidualRow] {
        &self.source_rows
    }
    /// Read the checked preconditioner; example: `root.preconditioner()`.
    pub fn preconditioner(&self) -> &[Vec<f64>] {
        &self.preconditioner
    }
    /// Read caller-supplied target assumptions; example: `root.targets()`.
    pub fn targets(&self) -> &[SketchIntervalTarget] {
        &self.targets
    }
    /// Read source-derived target bounds, if this check used them; example: `root.parameter_bounds()`.
    pub fn parameter_bounds(&self) -> Option<&[super::ConditionalParameterBound]> {
        self.parameter_bounds.as_deref()
    }
    /// Read explicit fixed-coordinate assumptions; example: `root.fixed_assumptions()`.
    pub fn fixed_assumptions(&self) -> &[FixedCoordinateAssumption] {
        &self.fixed_assumptions
    }
    /// Read the verified interval norm upper bound; example: `root.contraction_upper()`.
    pub fn contraction_upper(&self) -> f64 {
        self.contraction_upper
    }
}

impl SketchSolveOutcome {
    /// Check with bounds derived from supported authored parameter sources.
    /// Example: `outcome.conditional_root_from_sources(&parameters, &box_values, &fixed, &inverse)?`.
    /// Source bounds and interval arithmetic remain conditional; this does not qualify a feature.
    pub fn conditional_root_from_sources(
        &self,
        parameters: &ParameterCollection<u64>,
        bounds: &[[f64; 2]],
        fixed: &[FixedCoordinateAssumption],
        preconditioner: &[Vec<f64>],
    ) -> Result<ConditionalSketchRoot, String> {
        if !self.source_stamp_current(parameters) {
            return Err(
                "parameter source graph: expected the unchanged accepted solve inputs".into(),
            );
        }
        let (targets, evidence) = source_targets(self, parameters)?;
        let mut root =
            self.conditional_root(parameters, bounds, &targets, fixed, preconditioner)?;
        root.parameter_bounds = Some(evidence);
        Ok(root)
    }
    /// Test a retained solve against a finite box and caller-supplied preconditioner.
    /// Example: `outcome.conditional_root(&parameters, &box_values, &targets, &fixed, &inverse)?`.
    /// This is conditional evidence only; it does not qualify a feature or validate input uncertainty.
    pub fn conditional_root(
        &self,
        parameters: &ParameterCollection<u64>,
        bounds: &[[f64; 2]],
        targets: &[SketchIntervalTarget],
        fixed: &[FixedCoordinateAssumption],
        preconditioner: &[Vec<f64>],
    ) -> Result<ConditionalSketchRoot, String> {
        let (center, box_rows, point_rows) =
            self.evaluate_root_interval_rows(parameters, bounds, targets, fixed)?;
        let result = run_krawczyk(&center, bounds, &box_rows, &point_rows, preconditioner)?;
        let a = RootAssumptions {
            bounds,
            preconditioner,
            targets,
            fixed,
        };
        Ok(self.pack_conditional_root((center, &box_rows, result), a))
    }

    fn evaluate_root_interval_rows(
        &self,
        parameters: &ParameterCollection<u64>,
        bounds: &[[f64; 2]],
        targets: &[SketchIntervalTarget],
        fixed: &[FixedCoordinateAssumption],
    ) -> Result<RootIntervalRows, String> {
        self.require_converged_solve()?;
        let center = self.verified_interval_center(parameters)?;
        validate_box(&center, bounds)?;
        let box_rows = self.eval_interval_box(parameters, bounds, targets)?;
        require_square_system(&center, &box_rows)?;
        verify_fixed_assumptions(self, fixed)?;
        let point_box: Vec<_> = center.iter().map(|v| [*v, *v]).collect();
        let point_rows = self.eval_interval_box(parameters, &point_box, targets)?;
        Ok((center, box_rows, point_rows))
    }

    fn require_converged_solve(&self) -> Result<(), String> {
        if self.numerical().termination != SolveTermination::Converged {
            return Err(format!(
                "solve {:?}: expected converged solve",
                self.numerical().termination
            ));
        }
        Ok(())
    }

    fn eval_interval_box(
        &self,
        parameters: &ParameterCollection<u64>,
        bounds: &[[f64; 2]],
        targets: &[SketchIntervalTarget],
    ) -> Result<Vec<super::SketchIntervalEquation>, String> {
        self.candidate()
            .interval_equations_with_targets(parameters, bounds, targets)
            .map_err(|e| e.to_string())
    }

    fn pack_conditional_root(
        &self,
        (center, box_rows, result): RootPack<'_>,
        a: RootAssumptions<'_>,
    ) -> ConditionalSketchRoot {
        let relations = box_rows.iter().map(|r| (r.relation, r.equation)).collect();
        ConditionalSketchRoot {
            sketch: self.candidate().clone(),
            center,
            input_box: a.bounds.to_vec(),
            enclosure: result.enclosure,
            relations,
            source_rows: self.residual_rows(),
            preconditioner: a.preconditioner.to_vec(),
            targets: a.targets.to_vec(),
            parameter_bounds: None,
            fixed_assumptions: a.fixed.to_vec(),
            contraction_upper: result.contraction_upper,
        }
    }
}

fn run_krawczyk(
    center: &[f64],
    bounds: &[[f64; 2]],
    box_rows: &[super::SketchIntervalEquation],
    point_rows: &[super::SketchIntervalEquation],
    preconditioner: &[Vec<f64>],
) -> Result<krawczyk::RootCheck, String> {
    let box_in: Vec<_> = box_rows.iter().map(krawczyk::RootRow::from).collect();
    let pt_in: Vec<_> = point_rows.iter().map(krawczyk::RootRow::from).collect();
    krawczyk::evaluate(center, bounds, &box_in, &pt_in, preconditioner)
}

type RootPack<'a> = (
    Vec<f64>,
    &'a [super::SketchIntervalEquation],
    krawczyk::RootCheck,
);

struct RootAssumptions<'a> {
    bounds: &'a [[f64; 2]],
    preconditioner: &'a [Vec<f64>],
    targets: &'a [SketchIntervalTarget],
    fixed: &'a [FixedCoordinateAssumption],
}

type RootIntervalRows = (
    Vec<f64>,
    Vec<super::SketchIntervalEquation>,
    Vec<super::SketchIntervalEquation>,
);

fn require_square_system(
    center: &[f64],
    box_rows: &[super::SketchIntervalEquation],
) -> Result<(), String> {
    if center.is_empty() || box_rows.len() != center.len() {
        return Err(format!(
            "interval system has {} equations and {} variables: expected a nonempty square system",
            box_rows.len(),
            center.len()
        ));
    }
    Ok(())
}
fn validate_box(center: &[f64], bounds: &[[f64; 2]]) -> Result<(), String> {
    if center.len() != bounds.len() {
        return Err(format!(
            "interval box length {}: expected {} solve variables",
            bounds.len(),
            center.len()
        ));
    }
    for (index, (&value, &interval)) in center.iter().zip(bounds).enumerate() {
        Enclosure::new(interval)?;
        if value < interval[0] || value > interval[1] {
            return Err(format!(
                "solve variable {index} value {value:?} and box {interval:?}: expected the accepted value inside the box"
            ));
        }
    }
    Ok(())
}

type SourceTargetList = (
    Vec<SketchIntervalTarget>,
    Vec<super::ConditionalParameterBound>,
);

fn source_targets(
    outcome: &SketchSolveOutcome,
    parameters: &ParameterCollection<u64>,
) -> Result<SourceTargetList, String> {
    let mut targets = Vec::new();
    let mut evidence = Vec::new();
    for row in outcome.residual_rows() {
        collect_row_source_targets(&row, parameters, &mut targets, &mut evidence)?;
    }
    Ok((targets, evidence))
}

fn collect_row_source_targets(
    row: &super::SketchResidualRow,
    parameters: &ParameterCollection<u64>,
    targets: &mut Vec<SketchIntervalTarget>,
    evidence: &mut Vec<super::ConditionalParameterBound>,
) -> Result<(), String> {
    let row_targets = row
        .targets
        .as_ref()
        .ok_or_else(|| format!("relation {:?}: expected attributed targets", row.relation))?;
    for input in row_targets {
        if let Some(id) = resolve_target_parameter(row.relation, &input.source)? {
            push_unique_source_target(row.relation, id, parameters, targets, evidence)?;
        }
    }
    Ok(())
}

fn push_unique_source_target(
    relation: SketchRelationId,
    parameter: u64,
    parameters: &ParameterCollection<u64>,
    targets: &mut Vec<SketchIntervalTarget>,
    evidence: &mut Vec<super::ConditionalParameterBound>,
) -> Result<(), String> {
    if has_source_target(targets, relation, parameter) {
        return Ok(());
    }
    let bound = super::conditional_parameter_bound(parameters, parameter)?;
    let bounds = bound.bounds();
    targets.push(SketchIntervalTarget {
        relation,
        parameter,
        bounds,
    });
    evidence.push(bound);
    Ok(())
}

fn has_source_target(
    targets: &[SketchIntervalTarget],
    relation: SketchRelationId,
    parameter: u64,
) -> bool {
    targets
        .iter()
        .any(|t| t.relation == relation && t.parameter == parameter)
}

fn resolve_target_parameter(
    relation: SketchRelationId,
    source: &super::SketchTargetSource,
) -> Result<Option<u64>, String> {
    match source {
        super::SketchTargetSource::Parameter(id) => Ok(Some(*id)),
        super::SketchTargetSource::Unknown => Err(format!(
            "relation {relation:?}: expected a known target source"
        )),
        _ => Ok(None),
    }
}

fn verify_fixed_assumptions(
    outcome: &SketchSolveOutcome,
    assumptions: &[FixedCoordinateAssumption],
) -> Result<(), String> {
    let mut used = vec![false; assumptions.len()];
    for row in outcome.residual_rows() {
        verify_row_fixed_assumptions(&row, assumptions, &mut used)?;
    }
    if used.iter().any(|used| !used) {
        return Err(format!(
            "fixed assumptions {assumptions:?}: expected each assumption to match one fixed coordinate"
        ));
    }
    Ok(())
}

fn verify_row_fixed_assumptions(
    row: &super::SketchResidualRow,
    assumptions: &[FixedCoordinateAssumption],
    used: &mut [bool],
) -> Result<(), String> {
    let Some(targets) = &row.targets else {
        return Ok(());
    };
    for target in targets {
        if matches!(target.source, super::SketchTargetSource::AuthoredPosition) {
            mark_fixed_assumption(row.relation, row.equation, target.value, assumptions, used)?;
        }
    }
    Ok(())
}

fn mark_fixed_assumption(
    relation: SketchRelationId,
    equation: usize,
    value: f64,
    assumptions: &[FixedCoordinateAssumption],
    used: &mut [bool],
) -> Result<(), String> {
    let matches: Vec<_> = assumptions
        .iter()
        .enumerate()
        .filter(|(_, a)| a.matches_target(relation, equation, value))
        .collect();
    let [(index, _)] = matches.as_slice() else {
        return Err(format!(
            "fixed target {relation:?} row {equation} value {value:?}: expected one explicit exact-value assumption"
        ));
    };
    used[*index] = true;
    Ok(())
}

impl FixedCoordinateAssumption {
    fn matches_target(&self, relation: SketchRelationId, equation: usize, value: f64) -> bool {
        self.relation == relation
            && self.equation == equation
            && self.value.to_bits() == value.to_bits()
    }
}
