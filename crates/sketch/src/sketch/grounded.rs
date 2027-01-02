// SPDX-License-Identifier: GPL-2.0-only
use super::{
    Sketch2D, SketchError, SketchPoint2D, SketchRelationId, compile,
    residual::{PlanarEquation, PreparedConstraint},
};
use crate::parameter::ParameterCollection;
use oblikovati_solve::{
    ad::DualNumber,
    nonlinear::{SolveOptions, SolveTermination, solve_constraints},
    residual::{ResidualBlock, ResidualError, ResidualSource},
};
use std::collections::BTreeSet;
mod coincident_constants;
mod layout;
use layout::{GroundedLayout, GroundedSlot};

pub(super) struct GroundedSketch {
    pub values: Vec<f64>,
    pub constants: Vec<(usize, f64)>,
    pub origins: Vec<SketchRelationId>,
    pub parameter_dependencies: Vec<u64>,
    sources: Vec<GroundedResidual>,
    layout: GroundedLayout,
}
impl GroundedSketch {
    /// Build residual blocks referencing the grounded active variables.
    pub fn blocks(&self) -> Vec<ResidualBlock<'_>> {
        self.sources
            .iter()
            .map(|source| ResidualBlock {
                source,
                variables: &source.variables,
                equations: source.original.equations(),
            })
            .collect()
    }
    /// The equation of the relation `source`, for a solve that goes to its target in steps.
    pub fn equation_mut(&mut self, source: usize) -> &mut PlanarEquation {
        &mut self.sources[source].original.equation
    }
    /// Collect per-constraint equation evidence rows mapped back to `sketch`.
    pub fn equation_evidence(
        &self,
        sketch: &Sketch2D,
    ) -> Vec<Vec<super::equation_evidence::EquationEvidence>> {
        self.sources
            .iter()
            .zip(&self.origins)
            .map(|(source, origin)| {
                super::equation_evidence::rows(sketch, *origin, &source.original)
            })
            .collect()
    }
    /// Return the mapping from original variable columns to active solver slot indices.
    pub fn active_slots(&self) -> Vec<Option<usize>> {
        self.layout.active_slots()
    }
    /// Return the original variable column lists for each residual source.
    pub fn operand_columns(&self) -> Vec<Vec<usize>> {
        self.sources
            .iter()
            .map(|source| source.original.variables.clone())
            .collect()
    }
    /// Extract active warm-start variable values from `sketch`.
    pub fn warm_start_values(&self, sketch: &Sketch2D) -> Vec<f64> {
        self.layout.active_values(&sketch.variable_values())
    }
    /// Expand active freedom flags back into the full sketch variable layout.
    pub fn restore_freedoms(&self, values: &[bool]) -> Result<Vec<bool>, SketchError> {
        self.layout.restore_freedoms(values)
    }
    /// Expand active solved scalar values back into the full sketch variable layout.
    pub fn restore(&self, values: &[f64]) -> Result<Vec<f64>, SketchError> {
        self.layout.restore(values)
    }
    /// Resolve a variable column to its active preference slot and whether a grounded constant disagrees with `target`.
    pub fn preference_slot(&self, column: usize, target: f64) -> (Option<usize>, bool) {
        match self.layout.slot(column) {
            GroundedSlot::Active(index) => (Some(index), false),
            GroundedSlot::Constant(value) => (None, value != target),
        }
    }
}
pub(super) fn prepare(
    sketch: &Sketch2D,
    parameters: &ParameterCollection<u64>,
    anchors: &[SketchPoint2D],
) -> Result<GroundedSketch, SketchError> {
    prepare_with_fixed_scalars(sketch, parameters, anchors, &[])
}
pub(super) fn prepare_with_fixed_scalars(
    sketch: &Sketch2D,
    parameters: &ParameterCollection<u64>,
    anchors: &[SketchPoint2D],
    scalars: &[(super::variables::SketchVariable, f64)],
) -> Result<GroundedSketch, SketchError> {
    let (prepared, layout, constants) = prepare_coordinates(sketch, parameters, anchors, scalars)?;
    let values = layout.active_values(&prepared.values);
    let constants = layout.active_constants(&constants);
    let fixed = FixedColumns::new(&constants, &values);
    let (origins, sources) = ground_residuals(prepared.origins, prepared.sources, (&layout, fixed));
    Ok(GroundedSketch {
        values,
        constants,
        origins,
        parameter_dependencies: prepared.parameter_dependencies,
        sources,
        layout,
    })
}

/// The active columns that the relations Fix and Ground hold, and the values of all active columns.
struct FixedColumns<'a> {
    columns: BTreeSet<usize>,
    values: &'a [f64],
}

impl<'a> FixedColumns<'a> {
    fn new(constants: &[(usize, f64)], values: &'a [f64]) -> Self {
        let columns = constants.iter().map(|(column, _)| *column).collect();
        Self { columns, values }
    }

    /// An arc with three fixed points is round already when its two radii agree. The user did not
    /// add this relation, thus it must not tell that the sketch is over-constrained (#4432). Radii
    /// that do not agree stay a conflict.
    ///
    /// The same applies to a geometric relation that the fixed geometry satisfies: Fix on the ends of
    /// a horizontal line does not make its Horizontal relation wrong (slot-center-point-arc-12), and
    /// Fix does not hold the shape of a spline, thus Smooth stays useful (smooth-11). A dimension is
    /// different, because its value is one too many then.
    fn satisfy(&self, residual: &GroundedResidual, origin: SketchRelationId) -> bool {
        let is_arc = matches!(origin, SketchRelationId::ArcCircularity(_));
        if is_arc && residual.variables.is_empty() {
            return true;
        }
        let mut columns = residual.variables.iter();
        if !columns.all(|column| self.columns.contains(column)) {
            return false;
        }
        match is_arc {
            true => self.radii_agree(residual),
            false => is_geometric(&residual.original) && self.are_at_target(residual),
        }
    }

    /// The solver accepts the equations of `residual` without a step.
    fn are_at_target(&self, residual: &GroundedResidual) -> bool {
        let block = ResidualBlock {
            source: residual,
            variables: &residual.variables,
            equations: residual.original.equations(),
        };
        let options = SolveOptions {
            max_iterations: 0,
            ..SolveOptions::default()
        };
        solve_constraints(self.values, &[block], options, || false)
            .is_ok_and(|checked| checked.termination == SolveTermination::Converged)
    }

    fn radii_agree(&self, residual: &GroundedResidual) -> bool {
        let columns = residual.variables.iter();
        let values: Vec<f64> = columns.map(|column| self.values[*column]).collect();
        let size = values
            .iter()
            .fold(0.0_f64, |size, value| size.max(value.abs()));
        let rows = super::tangent::constants(&values).and_then(|inputs| residual.evaluate(&inputs));
        rows.is_ok_and(|rows| {
            rows.iter()
                .all(|row| row.value().abs() <= ROUND_SHARE * size)
        })
    }
}

/// True for a relation without a size that also does not hold a place itself. A relation of a line
/// with itself tells nothing, thus it stays one too many.
fn is_geometric(relation: &PreparedConstraint) -> bool {
    match relation.equation {
        PlanarEquation::Smooth { .. }
        | PlanarEquation::Coordinate(_)
        | PlanarEquation::Midpoint
        | PlanarEquation::PointOnLine => true,
        PlanarEquation::Lines { .. } => {
            let (first, second) = relation.variables.split_at(relation.variables.len() / 2);
            first != second
        }
        _ => false,
    }
}

/// The part of the coordinates that rounding can put between two equal radii.
const ROUND_SHARE: f64 = 1.0e-12; // tol:metric relative to the largest coordinate

fn ground_residuals(
    origins: Vec<SketchRelationId>,
    sources: Vec<PreparedConstraint>,
    (layout, fixed): (&GroundedLayout, FixedColumns<'_>),
) -> (Vec<SketchRelationId>, Vec<GroundedResidual>) {
    origins
        .into_iter()
        .zip(sources)
        .filter_map(|(origin, source)| {
            let residual = GroundedResidual::new(source, layout);
            (!fixed.satisfy(&residual, origin)).then_some((origin, residual))
        })
        .unzip()
}
type PreparedCoordinates = (compile::PreparedSketch, GroundedLayout, Vec<(usize, f64)>);
fn prepare_coordinates(
    sketch: &Sketch2D,
    parameters: &ParameterCollection<u64>,
    anchors: &[SketchPoint2D],
    scalars: &[(super::variables::SketchVariable, f64)],
) -> Result<PreparedCoordinates, SketchError> {
    // #3762 / #3808: branch and contact preparation must see the current reference coordinates.
    let (warm, identities) = grounded_seed(sketch, anchors)?;
    let mut columns = grounded_columns(&warm, &identities);
    add_fixed_scalar_columns(&warm, scalars, &mut columns)?;
    let targets = super::frozen::authored_targets(&warm)?;
    let constants = coincident_constants::propagate(&warm, anchors, &targets, &columns)?;
    let seed = super::frozen::seed_authored(&warm, &constants)?;
    // #3808: rank inspection evaluates the same fixed target positions as nonlinear iteration.
    let prepared = compile::prepare(&seed, parameters)?;
    let layout = GroundedLayout::new(&prepared.values, &columns);
    Ok((prepared, layout, constants))
}

pub(super) fn add_fixed_scalar_columns(
    sketch: &Sketch2D,
    scalars: &[(super::variables::SketchVariable, f64)],
    columns: &mut BTreeSet<usize>,
) -> Result<(), SketchError> {
    if scalars.is_empty() {
        return Ok(());
    }
    let values = sketch.variable_values();
    for &(variable, expected) in scalars {
        columns.insert(verify_fixed_scalar(sketch, &values, variable, expected)?);
    }
    Ok(())
}

fn verify_fixed_scalar(
    sketch: &Sketch2D,
    values: &[f64],
    variable: super::variables::SketchVariable,
    expected: f64,
) -> Result<usize, SketchError> {
    let column = sketch.variable_column(variable)?;
    let actual = *values.get(column).ok_or_else(|| {
        SketchError::Definition(format!(
            "inference source scalar {variable:?} column {column}: expected an owned solver value"
        ))
    })?;
    if actual.to_bits() != expected.to_bits() {
        return Err(SketchError::Definition(format!(
            "inference source scalar {variable:?} is {actual:?}: expected unchanged {expected:?}"
        )));
    }
    Ok(column)
}

fn grounded_seed(
    sketch: &Sketch2D,
    anchors: &[SketchPoint2D],
) -> Result<(Sketch2D, BTreeSet<super::SketchEntityId>), SketchError> {
    let mut seed = sketch.clone();
    let mut identities = BTreeSet::new();
    if anchors.len() < 2 {
        for anchor in anchors {
            identities.insert(anchor.id);
            seed.set_position(anchor.id, anchor.position)?;
        }
        return Ok((seed, identities));
    }
    let indexed = super::point_index::PointIndex::new(&seed);
    for anchor in anchors {
        apply_indexed_anchor(sketch, &indexed, &mut seed, &mut identities, anchor)?;
    }
    Ok((seed, identities))
}

fn apply_indexed_anchor(
    sketch: &Sketch2D,
    indexed: &super::point_index::PointIndex,
    seed: &mut Sketch2D,
    identities: &mut BTreeSet<super::SketchEntityId>,
    anchor: &SketchPoint2D,
) -> Result<(), SketchError> {
    let id = anchor.id;
    if !identities.insert(id) {
        return Err(grounded_anchor_err(
            id,
            "one current coordinate source per point",
        ));
    }
    super::geometry::require_position(anchor.position)?;
    let index = indexed.index(sketch, id)?;
    let err = || grounded_anchor_err(id, "a valid indexed position");
    seed.points.get_mut(index).ok_or_else(err)?.position = anchor.position;
    Ok(())
}

fn grounded_anchor_err(id: super::SketchEntityId, expected: &str) -> SketchError {
    SketchError::Definition(format!("grounded sketch point {id:?}: expected {expected}"))
}
fn grounded_columns(
    seed: &Sketch2D,
    identities: &BTreeSet<super::SketchEntityId>,
) -> BTreeSet<usize> {
    seed.points()
        .iter()
        .enumerate()
        .filter(|(_, point)| identities.contains(&point.id))
        .flat_map(|(index, _)| [index * 2, index * 2 + 1])
        .collect()
}
struct GroundedResidual {
    original: PreparedConstraint,
    slots: Option<Vec<GroundedSlot>>,
    variables: Vec<usize>,
}
impl GroundedResidual {
    fn new(original: PreparedConstraint, layout: &GroundedLayout) -> Self {
        let slots = layout.local_slots(&original.variables);
        let variables = slots
            .iter()
            .filter_map(|slot| match slot {
                GroundedSlot::Active(index) => Some(*index),
                GroundedSlot::Constant(_) => None,
            })
            .collect();
        Self {
            original,
            // Ordinary sketches retain the original residual input path without another allocation.
            slots: slots
                .iter()
                .any(|slot| matches!(slot, GroundedSlot::Constant(_)))
                .then_some(slots),
            variables,
        }
    }
}
impl ResidualSource for GroundedResidual {
    fn tolerance_kind(&self) -> oblikovati_solve::residual::ResidualTolerance {
        self.original.tolerance_kind()
    }

    fn equation_tolerance(&self, row: usize) -> oblikovati_solve::residual::ResidualTolerance {
        self.original.equation_tolerance(row)
    }
    fn equation_unit(&self, row: usize) -> oblikovati_solve::residual::ResidualValueUnit {
        self.original.equation_unit(row)
    }
    fn evaluate(&self, variables: &[DualNumber]) -> Result<Vec<DualNumber>, ResidualError> {
        let Some(slots) = &self.slots else {
            return self.original.evaluate(variables);
        };
        if variables.len() != self.variables.len() {
            return Err(ResidualError::Domain(format!(
                "grounded residual has {} inputs: expected {} active coordinates",
                variables.len(),
                self.variables.len()
            )));
        }
        self.original
            .evaluate(&expand_grounded_inputs(slots, variables)?)
    }
}
fn expand_grounded_inputs(
    slots: &[GroundedSlot],
    variables: &[DualNumber],
) -> Result<Vec<DualNumber>, ResidualError> {
    let mut active = variables.iter();
    slots
        .iter()
        .map(|slot| match slot {
            GroundedSlot::Constant(value) => {
                DualNumber::constant(*value).map_err(ResidualError::from)
            }
            GroundedSlot::Active(_) => {
                Ok(active.next().expect("validated active input count").clone())
            }
        })
        .collect()
}

#[cfg(test)]
#[path = "grounded_tests.rs"]
mod tests;
