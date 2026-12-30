// SPDX-License-Identifier: GPL-2.0-only
use super::entity_geometry::{self, OwnedSketchGeometry};
use super::{PlanarConstraint, Sketch2D, SketchEntityId, SketchError, SketchPoint2D, grounded};
use crate::parameter::ParameterCollection;
use oblikovati_api::types::{
    GeometryMoveableStatus, MOVEABLE_BY_DIMENSION_CHANGE, MOVEABLE_FIXED, MOVEABLE_FREE,
    SketchEntityKind,
};
use oblikovati_solve::{
    diagnostics::{ConstraintStatus, analyze_structure, coordinate_freedoms},
    nonlinear::{SolveError, SolveOptions},
    residual::evaluate_residuals,
};
use std::collections::{BTreeMap, BTreeSet};

/// Display-oriented constraint and role classification for one sketch entity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SketchEntityConstraintState {
    UnderConstrained,
    FullyConstrained,
    OverConstrained,
    Construction,
    Projected,
}
/// Current analytic shape and movement classification in document working units.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchEntityInspection {
    pub id: SketchEntityId,
    pub kind: SketchEntityKind,
    pub points: Vec<[f64; 2]>,
    pub radius: f64,
    pub movement: GeometryMoveableStatus,
    pub construction: bool,
    pub fit_method: Option<oblikovati_api::types::SplineFitMethod>,
}
/// Separate rank conditioning and squared local-freedom policy.
#[derive(Clone, Copy, Debug)]
pub struct SketchMovementOptions {
    pub rank_tolerance: f64,
    pub squared_freedom_tolerance: f64,
}
impl Default for SketchMovementOptions {
    fn default() -> Self {
        Self {
            rank_tolerance: SolveOptions::default().rank_tolerance,
            // Go #1417 retains this squared projection policy after analytic derivatives replaced differences.
            squared_freedom_tolerance: crate::tolerances::GEOMETRIC_COINCIDENCE_TOL,
        }
    }
}
impl Sketch2D {
    /// Inspect all entities against one current Jacobian, with grounded references held exact.
    /// Example: `sketch.inspect_entities(&parameters, &anchors, Default::default())?;`.
    pub fn inspect_entities(
        &self,
        parameters: &ParameterCollection<u64>,
        anchors: &[SketchPoint2D],
        options: SketchMovementOptions,
    ) -> Result<Vec<SketchEntityInspection>, SketchError> {
        let prepared = grounded::prepare(self, parameters, anchors)?;
        let evaluated = evaluate_residuals(&prepared.values, &prepared.blocks())
            .map_err(|cause| super::source::source_failure(&prepared.origins, cause.into()))?;
        let free = coordinate_freedoms(
            &evaluated,
            options.rank_tolerance,
            options.squared_freedom_tolerance,
        )
        .map_err(SolveError::from)?;
        let seed = self.candidate_values(&prepared.restore(&prepared.values)?)?;
        let free = prepared.restore_freedoms(&free)?;
        let fixed = fixed_points(self, anchors);
        inspect_in_order(&seed, &free, &fixed)
    }

    /// Classify every point and curve in the sketch for constraint-state display.
    /// Example: `sketch.entity_constraint_states(&parameters, &anchors, Default::default())?;`.
    pub fn entity_constraint_states(
        &self,
        parameters: &ParameterCollection<u64>,
        anchors: &[SketchPoint2D],
        options: SketchMovementOptions,
    ) -> Result<BTreeMap<SketchEntityId, SketchEntityConstraintState>, SketchError> {
        let (free, over_constrained) =
            self.evaluate_constraint_freedoms(parameters, anchors, options)?;
        let projected: BTreeSet<SketchEntityId> = anchors.iter().map(|point| point.id).collect();
        let mut states = self.point_constraint_states(&projected, over_constrained, &free)?;
        for (id, shape) in entity_geometry::catalogue(self) {
            let state =
                self.classify_shape_state(id, shape, &projected, over_constrained, &free)?;
            states.insert(id, state);
        }
        Ok(states)
    }

    fn evaluate_constraint_freedoms(
        &self,
        parameters: &ParameterCollection<u64>,
        anchors: &[SketchPoint2D],
        options: SketchMovementOptions,
    ) -> Result<(Vec<bool>, bool), SketchError> {
        let prepared = grounded::prepare(self, parameters, anchors)?;
        let evaluated = evaluate_residuals(&prepared.values, &prepared.blocks())
            .map_err(|cause| super::source::source_failure(&prepared.origins, cause.into()))?;
        let structure =
            analyze_structure(&evaluated, options.rank_tolerance).map_err(SolveError::from)?;
        let free = coordinate_freedoms(
            &evaluated,
            options.rank_tolerance,
            options.squared_freedom_tolerance,
        )
        .map_err(SolveError::from)?;
        let over = structure.status == ConstraintStatus::OverConstrained;
        Ok((prepared.restore_freedoms(&free)?, over))
    }

    fn point_constraint_states(
        &self,
        projected: &BTreeSet<SketchEntityId>,
        over_constrained: bool,
        free: &[bool],
    ) -> Result<BTreeMap<SketchEntityId, SketchEntityConstraintState>, SketchError> {
        let mut states = BTreeMap::new();
        for point in self.points() {
            let state = self.classify_point_state(point.id, projected, over_constrained, free)?;
            states.insert(point.id, state);
        }
        Ok(states)
    }

    fn classify_point_state(
        &self,
        id: SketchEntityId,
        projected: &BTreeSet<SketchEntityId>,
        over_constrained: bool,
        free: &[bool],
    ) -> Result<SketchEntityConstraintState, SketchError> {
        if projected.contains(&id) {
            return Ok(SketchEntityConstraintState::Projected);
        }
        if over_constrained {
            return Ok(SketchEntityConstraintState::OverConstrained);
        }
        let cols = self
            .point_variables(&[id])
            .into_iter()
            .map(|v| self.variable_column(v))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(classify_columns(&cols, free))
    }

    fn classify_shape_state(
        &self,
        id: SketchEntityId,
        shape: OwnedSketchGeometry<'_>,
        projected: &BTreeSet<SketchEntityId>,
        over_constrained: bool,
        free: &[bool],
    ) -> Result<SketchEntityConstraintState, SketchError> {
        if projected.contains(&id) {
            return Ok(SketchEntityConstraintState::Projected);
        }
        if self.is_construction(id).unwrap_or(false) {
            return Ok(SketchEntityConstraintState::Construction);
        }
        if over_constrained {
            return Ok(SketchEntityConstraintState::OverConstrained);
        }
        Ok(classify_columns(&shape.columns(self)?, free))
    }
}

/// tol:ratio — a line that keeps less than this part of its length has no direction any more.
const COLLAPSED_PART: f64 = 1.0e-6;

impl Sketch2D {
    /// The first line that had a length in `before` and has none now. Horizontal and Vertical on one
    /// line are two independent equations, and only a line without a length satisfies both (#4430).
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::Sketch2D;
    /// let sketch = Sketch2D::default();
    /// assert_eq!(sketch.collapsed_line(&sketch), None);
    /// ```
    pub fn collapsed_line(&self, before: &Self) -> Option<SketchEntityId> {
        let length = |sketch: &Self, id: SketchEntityId| {
            let [from, to] = sketch.line(id).ok()?.endpoints;
            let [from, to] = [sketch.point(from).ok()?, sketch.point(to).ok()?];
            let along = [0, 1].map(|axis| to.position[axis] - from.position[axis]);
            Some(along[0].hypot(along[1]))
        };
        let is_collapsed = |id: SketchEntityId| {
            let lengths = length(before, id).zip(length(self, id));
            lengths.is_some_and(|(old, new)| new < old * COLLAPSED_PART)
        };
        let mut lines = self.lines().iter().map(|line| line.id);
        lines.find(|id| is_collapsed(*id))
    }
}

fn classify_columns(columns: &[usize], free: &[bool]) -> SketchEntityConstraintState {
    if !columns.is_empty()
        && columns
            .iter()
            .all(|column| free.get(*column).is_some_and(|is_free| !*is_free))
    {
        SketchEntityConstraintState::FullyConstrained
    } else {
        SketchEntityConstraintState::UnderConstrained
    }
}
fn inspect_in_order(
    sketch: &Sketch2D,
    free: &[bool],
    fixed: &BTreeSet<SketchEntityId>,
) -> Result<Vec<SketchEntityInspection>, SketchError> {
    let shapes = entity_geometry::catalogue(sketch);
    sketch
        .entity_ids()
        .iter()
        .map(|id| {
            let shape = shapes.get(id).ok_or_else(|| {
                SketchError::Definition(format!(
                    "sketch entity {id:?}: expected an owned sketch geometry value"
                ))
            })?;
            inspect_shape(sketch, *shape, free, fixed)
        })
        .collect()
}
fn fixed_points(sketch: &Sketch2D, anchors: &[SketchPoint2D]) -> BTreeSet<SketchEntityId> {
    sketch
        .constraints()
        .iter()
        .flat_map(|constraint| match constraint.relation {
            PlanarConstraint::Fix { point, .. } => vec![point],
            PlanarConstraint::FixCircle { circle, .. } => sketch
                .circle(circle)
                .ok()
                .map(|shape| shape.center)
                .into_iter()
                .collect(),
            PlanarConstraint::Ground { ref points } => {
                points.iter().map(|point| point.id).collect()
            }
            _ => Vec::new(),
        })
        .chain(anchors.iter().map(|point| point.id))
        .collect()
}
fn inspect_shape(
    sketch: &Sketch2D,
    shape: OwnedSketchGeometry<'_>,
    free: &[bool],
    fixed: &BTreeSet<SketchEntityId>,
) -> Result<SketchEntityInspection, SketchError> {
    let point_ids = shape.points();
    let columns = shape.columns(sketch)?;
    let points = point_positions(sketch, &point_ids)?;
    Ok(SketchEntityInspection {
        id: shape.id(),
        kind: shape.kind(),
        points,
        radius: shape.radius(sketch)?,
        movement: movement(&columns, &point_ids, free, fixed),
        construction: sketch.is_construction(shape.id())?,
        fit_method: shape.fit_method(),
    })
}

fn point_positions(
    sketch: &Sketch2D,
    point_ids: &[SketchEntityId],
) -> Result<Vec<[f64; 2]>, SketchError> {
    point_ids
        .iter()
        .map(|id| Ok(sketch.point(*id)?.position))
        .collect()
}
fn movement(
    columns: &[usize],
    points: &[SketchEntityId],
    free: &[bool],
    fixed: &BTreeSet<SketchEntityId>,
) -> GeometryMoveableStatus {
    if columns.iter().any(|column| free[*column]) {
        return MOVEABLE_FREE;
    }
    if points.iter().any(|point| fixed.contains(point)) {
        return MOVEABLE_FIXED;
    }
    MOVEABLE_BY_DIMENSION_CHANGE
}
