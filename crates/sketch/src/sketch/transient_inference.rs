// SPDX-License-Identifier: GPL-2.0-only
//! Solve inferred placement guidance without storing temporary relations or freezing durable DOF.
use super::{
    PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId, SketchError, SketchPoint2D,
    grounded, variables::SketchVariable,
};
use crate::parameter::ParameterCollection;
mod source;
use oblikovati_solve::{
    diagnostics::ConstraintStructure,
    nonlinear::{SolveOptions, SolveTermination},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt,
};

/// Immutable pre-placement solver values, keyed by owned entity identity.
/// Example: `let source = SketchInferenceFreeze::capture(&sketch)?;` before adding geometry.
#[derive(Clone, Debug)]
pub struct SketchInferenceFreeze {
    points: Vec<SketchPoint2D>,
    scalars: Vec<(SketchVariable, f64)>,
    entities: Vec<SketchEntityId>,
    constraints: Vec<super::SketchConstraint>,
    topology: source::FrozenTopology,
}
impl SketchInferenceFreeze {
    /// Capture the complete source variable set without altering the sketch.
    /// Example: `let frozen = SketchInferenceFreeze::capture(&source)?;`.
    pub fn capture(sketch: &Sketch2D) -> Result<Self, SketchError> {
        Ok(Self {
            points: sketch.points().to_vec(),
            scalars: capture_scalars(sketch)?,
            entities: sketch.entity_ids().to_vec(),
            constraints: sketch.constraints().to_vec(),
            topology: source::FrozenTopology::capture(sketch),
        })
    }
    /// Verify that all frozen source points still match their captured positions in `sketch`.
    pub fn validate_points(&self, sketch: &Sketch2D) -> Result<(), SketchTransientSolveError> {
        self.validate_structure(sketch)?;
        let indexed = super::point_index::PointIndex::new(sketch);
        for point in &self.points {
            let actual = indexed.position(sketch, point.id)?;
            if bits(actual) != bits(point.position) {
                return Err(SketchTransientSolveError::SourcePointChanged {
                    point: point.id,
                    expected: point.position,
                    actual,
                });
            }
        }
        Ok(())
    }
    fn validate_structure(&self, sketch: &Sketch2D) -> Result<(), SketchTransientSolveError> {
        self.topology.validate(sketch)?;
        if !sketch.entity_ids().starts_with(&self.entities) {
            return Err(SketchTransientSolveError::SourceStructureChanged(
                "source entity order or identity changed".into(),
            ));
        }
        if !self.constraints_match_prefix(sketch) {
            return Err(SketchTransientSolveError::SourceStructureChanged(
                "source constraints changed".into(),
            ));
        }
        Ok(())
    }

    fn constraints_match_prefix(&self, sketch: &Sketch2D) -> bool {
        sketch.constraints().len() >= self.constraints.len()
            && self
                .constraints
                .iter()
                .zip(sketch.constraints())
                .all(|(a, b)| {
                    a.id == b.id && super::recipe_compare::same_relation(&a.relation, &b.relation)
                })
    }
}
fn capture_scalars(sketch: &Sketch2D) -> Result<Vec<(SketchVariable, f64)>, SketchError> {
    let values = sketch.variable_values();
    scalar_variables(sketch)
        .into_iter()
        .map(|variable| read_scalar_value(sketch, &values, variable))
        .collect()
}

fn scalar_variables(sketch: &Sketch2D) -> Vec<SketchVariable> {
    sketch
        .circles()
        .iter()
        .map(|circle| SketchVariable::Radius(circle.id))
        .chain(
            sketch
                .ellipses()
                .iter()
                .flat_map(|ellipse| super::ellipse::variables::ellipse_variables(ellipse.id())),
        )
        .chain(
            sketch
                .offset_splines()
                .iter()
                .map(|offset| SketchVariable::OffsetSpline(offset.id())),
        )
        .collect()
}

fn read_scalar_value(
    sketch: &Sketch2D,
    values: &[f64],
    variable: SketchVariable,
) -> Result<(SketchVariable, f64), SketchError> {
    let column = sketch.variable_column(variable)?;
    let value = values.get(column).copied().ok_or_else(|| {
        SketchError::Definition(format!(
            "inference source scalar {variable:?} column {column}: expected an owned solver value"
        ))
    })?;
    Ok((variable, value))
}

/// Temporary inference inputs. Durable anchors are the document's real projected sources.
/// Example: `SketchTransientInference { source: &freeze, durable_anchors: &[], temporary_anchors: &[], temporary_relations: &[] }`.
pub struct SketchTransientInference<'a> {
    pub source: &'a SketchInferenceFreeze,
    pub durable_anchors: &'a [SketchPoint2D],
    pub temporary_anchors: &'a [SketchPoint2D],
    pub temporary_relations: &'a [PlanarConstraint],
}
/// Successful geometry and structure of the durable graph, without temporary identities.
#[derive(Debug)]
pub struct SketchTransientSolveOutcome {
    candidate: Sketch2D,
    durable_structure: ConstraintStructure,
}
impl SketchTransientSolveOutcome {
    /// Read the candidate without modifying it; example: `outcome.candidate().points()`.
    pub fn candidate(&self) -> &Sketch2D {
        &self.candidate
    }
    /// Read freedom without temporary guidance; example: `outcome.durable_structure().degrees_of_freedom`.
    pub fn durable_structure(&self) -> &ConstraintStructure {
        &self.durable_structure
    }
    /// Take the solved candidate; example: `let geometry = outcome.into_candidate();`.
    pub fn into_candidate(self) -> Sketch2D {
        self.candidate
    }
}
/// A transient inference solve declined before publication.
#[derive(Clone, Debug, PartialEq)]
pub enum SketchTransientSolveError {
    Sketch(SketchError),
    SourceStructureChanged(String),
    SourcePointChanged {
        point: SketchEntityId,
        expected: [f64; 2],
        actual: [f64; 2],
    },
    ConflictingAnchor {
        point: SketchEntityId,
        first: [f64; 2],
        second: [f64; 2],
    },
    AnchorMoved {
        point: SketchEntityId,
        expected: [f64; 2],
        actual: [f64; 2],
    },
    TemporaryDimension {
        relation: PlanarConstraint,
    },
    TemporaryIdentityExhausted,
    NotConverged(SolveTermination),
}
impl From<SketchError> for SketchTransientSolveError {
    fn from(cause: SketchError) -> Self {
        Self::Sketch(cause)
    }
}
impl fmt::Display for SketchTransientSolveError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sketch(cause) => write!(out, "transient inference solve: {cause}"),
            Self::SourceStructureChanged(detail) => write!(
                out,
                "inference {detail}: expected source identities and constraints preserved"
            ),
            Self::SourcePointChanged { .. }
            | Self::ConflictingAnchor { .. }
            | Self::AnchorMoved { .. } => self.fmt_point_error(out),
            Self::TemporaryDimension { .. }
            | Self::TemporaryIdentityExhausted
            | Self::NotConverged(_) => self.fmt_solve_error(out),
        }
    }
}
impl SketchTransientSolveError {
    fn fmt_point_error(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SourcePointChanged {
                point,
                expected,
                actual,
            } => write!(
                out,
                "inference source point {point:?} is {actual:?}: expected unchanged {expected:?}"
            ),
            Self::ConflictingAnchor { .. } => self.fmt_conflicting_anchor(out),
            Self::AnchorMoved { .. } => self.fmt_anchor_moved(out),
            _ => Ok(()),
        }
    }

    fn fmt_conflicting_anchor(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Self::ConflictingAnchor {
            point,
            first,
            second,
        } = self
        {
            return write!(
                out,
                "conflicting inference anchors for {point:?}: {first:?} and {second:?}; expected identical positions"
            );
        }
        Ok(())
    }

    fn fmt_anchor_moved(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Self::AnchorMoved {
            point,
            expected,
            actual,
        } = self
        {
            return write!(
                out,
                "inference anchor {point:?} is {actual:?}: expected unchanged {expected:?}"
            );
        }
        Ok(())
    }

    fn fmt_solve_error(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TemporaryDimension { relation } => write!(
                out,
                "temporary inference relation {relation:?}: expected a geometric relation without a parameter"
            ),
            Self::TemporaryIdentityExhausted => write!(
                out,
                "temporary inference relation IDs exhausted: expected an unused nonzero identity"
            ),
            Self::NotConverged(status) => write!(
                out,
                "transient inference solve {status:?}: expected convergence"
            ),
            _ => Ok(()),
        }
    }
}
impl Error for SketchTransientSolveError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Sketch(cause) => Some(cause),
            _ => None,
        }
    }
}
impl Sketch2D {
    /// Solve temporary inference on a private copy, then report only the durable graph.
    /// Example: `sketch.solve_transient_inference(&parameters, &context, options, || false)?`.
    pub fn solve_transient_inference(
        &self,
        parameters: &ParameterCollection<u64>,
        context: &SketchTransientInference<'_>,
        options: SolveOptions,
        cancelled: impl FnMut() -> bool,
    ) -> Result<SketchTransientSolveOutcome, SketchTransientSolveError> {
        context.source.validate_points(self)?;
        let anchors = merged_anchors(context)?;
        let (augmented, temporary_ids) =
            add_temporary_relations(self, context.temporary_relations)?;
        let scalars = &context.source.scalars;
        let restored = solve_augmented_transient(
            &augmented, parameters, &anchors, scalars, options, cancelled,
        )?;
        finalize_transient_candidate(restored, &temporary_ids, parameters, context, options)
    }
}

fn solve_augmented_transient(
    augmented: &Sketch2D,
    parameters: &ParameterCollection<u64>,
    anchors: &[SketchPoint2D],
    scalars: &[(SketchVariable, f64)],
    options: SolveOptions,
    cancelled: impl FnMut() -> bool,
) -> Result<Sketch2D, SketchTransientSolveError> {
    let prepared = grounded::prepare_with_fixed_scalars(augmented, parameters, anchors, scalars)?;
    let numerical = augmented.solve_prepared_grounded(&prepared, options, cancelled)?;
    if numerical.termination != SolveTermination::Converged {
        return Err(SketchTransientSolveError::NotConverged(
            numerical.termination,
        ));
    }
    Ok(augmented.candidate_values(&prepared.restore(&numerical.values)?)?)
}

fn finalize_transient_candidate(
    mut candidate: Sketch2D,
    temporary_ids: &[SketchConstraintId],
    parameters: &ParameterCollection<u64>,
    context: &SketchTransientInference<'_>,
    options: SolveOptions,
) -> Result<SketchTransientSolveOutcome, SketchTransientSolveError> {
    remove_temporary_relations(&mut candidate, temporary_ids)?;
    context.source.validate_points(&candidate)?;
    grounded::add_fixed_scalar_columns(&candidate, &context.source.scalars, &mut BTreeSet::new())?;
    let durable_structure = candidate.analyze_with_grounded_points(
        parameters,
        context.durable_anchors,
        options.rank_tolerance,
    )?;
    Ok(SketchTransientSolveOutcome {
        candidate,
        durable_structure,
    })
}

fn remove_temporary_relations(
    candidate: &mut Sketch2D,
    temporary_ids: &[SketchConstraintId],
) -> Result<(), SketchError> {
    for &id in temporary_ids {
        candidate.remove_authored_relation(id, false)?;
    }
    Ok(())
}

fn merged_anchors(
    context: &SketchTransientInference<'_>,
) -> Result<Vec<SketchPoint2D>, SketchTransientSolveError> {
    let mut unique = BTreeMap::new();
    let all_points = context
        .source
        .points
        .iter()
        .chain(context.durable_anchors)
        .chain(context.temporary_anchors);
    for point in all_points {
        insert_unique_anchor(&mut unique, point)?;
    }
    Ok(unique
        .into_iter()
        .map(|(id, position)| SketchPoint2D { id, position })
        .collect())
}

fn insert_unique_anchor(
    unique: &mut BTreeMap<SketchEntityId, [f64; 2]>,
    point: &SketchPoint2D,
) -> Result<(), SketchTransientSolveError> {
    if let Some(previous) = unique.insert(point.id, point.position)
        && bits(previous) != bits(point.position)
    {
        return Err(SketchTransientSolveError::ConflictingAnchor {
            point: point.id,
            first: previous,
            second: point.position,
        });
    }
    Ok(())
}

fn bits(position: [f64; 2]) -> [u64; 2] {
    position.map(f64::to_bits)
}

fn add_temporary_relations(
    sketch: &Sketch2D,
    relations: &[PlanarConstraint],
) -> Result<(Sketch2D, Vec<SketchConstraintId>), SketchTransientSolveError> {
    let mut candidate = sketch.clone();
    let mut used: BTreeSet<_> = sketch.constraints().iter().map(|c| c.id.0).collect();
    let mut next = u64::MAX;
    let mut ids = Vec::with_capacity(relations.len());
    for relation in relations {
        if super::dependencies::dimension_parameter(relation).is_some() {
            return Err(SketchTransientSolveError::TemporaryDimension {
                relation: relation.clone(),
            });
        }
        let id = next_temp_constraint_id(&mut used, &mut next)?;
        candidate.add_constraint(id, relation.clone())?;
        ids.push(id);
    }
    Ok((candidate, ids))
}

fn next_temp_constraint_id(
    used: &mut BTreeSet<u64>,
    next: &mut u64,
) -> Result<SketchConstraintId, SketchTransientSolveError> {
    while used.contains(next) {
        *next = next
            .checked_sub(1)
            .filter(|value| *value != 0)
            .ok_or(SketchTransientSolveError::TemporaryIdentityExhausted)?;
    }
    used.insert(*next);
    Ok(SketchConstraintId(*next))
}
