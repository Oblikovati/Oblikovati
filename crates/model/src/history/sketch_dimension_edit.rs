// SPDX-License-Identifier: GPL-2.0-only
use super::DocumentSnapshot;
use crate::{
    document_sketch::DocumentSketchId,
    sketch::{
        PlanarConstraint, Sketch2D, SketchConstraintId, SketchDimensionLimits, SketchEntityId,
        SketchError, SketchPoint2D,
    },
};
use oblikovati_solve::nonlinear::{SolveOptions, SolveTermination};
/// Optional authored changes; omitted fields preserve the existing dimension state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SketchDimensionEdit {
    pub target_expression: Option<String>,
    /// Resolve the source once instead of retaining its parameter references.
    pub resolve_once: bool,
    pub reference: Option<bool>,
    pub drive_limits: Option<SketchDimensionLimits>,
}
/// Collapsed arc diameter in working units (cm): displays as 0 mm while keeping positive solver radius.
const COLLAPSED_ARC_DIAMETER_CM: f64 = 1e-6;

impl DocumentSnapshot {
    /// Edit one dimension on an isolated candidate, retaining its expression unless limits clamp it.
    /// Example: `snapshot.edit_sketch_dimension(sketch, dimension, &edit)?;` inside an edit.
    pub fn edit_sketch_dimension(
        &mut self,
        sketch: DocumentSketchId,
        dimension: SketchConstraintId,
        edit: &SketchDimensionEdit,
    ) -> Result<(), SketchError> {
        let mut candidate = self.clone();
        candidate.apply_dimension_edit(sketch, dimension, edit, false)?;
        let _ = candidate.sync_dependent_geometry_projections(sketch);
        self.parameters = candidate.parameters;
        self.sketches = candidate.sketches;
        Ok(())
    }
    /// Edit one dimension, optionally scaling ungrounded sketch geometry when it is the first driving dimension.
    pub fn edit_sketch_dimension_auto_scale(
        &mut self,
        sketch: DocumentSketchId,
        dimension: SketchConstraintId,
        edit: &SketchDimensionEdit,
        auto_scale_initial: bool,
    ) -> Result<(), SketchError> {
        let mut candidate = self.clone();
        candidate.apply_dimension_edit(sketch, dimension, edit, auto_scale_initial)?;
        let _ = candidate.sync_dependent_geometry_projections(sketch);
        self.parameters = candidate.parameters;
        self.sketches = candidate.sketches;
        Ok(())
    }
    /// Check whether converting a driven dimension to driving (Normal) would over-constrain the sketch.
    /// Example: `snapshot.driving_dimension_would_overconstrain(sketch, dimension)?;`.
    pub fn driving_dimension_would_overconstrain(
        &self,
        sketch: DocumentSketchId,
        dimension: SketchConstraintId,
    ) -> Result<bool, SketchError> {
        let geometry = self.sketches.get(sketch)?.geometry();
        if !geometry.dimension_is_reference(dimension)? {
            return Ok(false);
        }
        let anchors = self.resolve_sketch_projected_points(sketch)?;
        let tol = SolveOptions::default().rank_tolerance;
        let prior = geometry
            .analyze_with_grounded_points(&self.parameters, &anchors, tol)?
            .redundant_equations;
        let mut candidate = geometry.clone();
        candidate.set_dimension_reference(dimension, false)?;
        let after = candidate
            .analyze_with_grounded_points(&self.parameters, &anchors, tol)?
            .redundant_equations;
        Ok(after > prior)
    }
    fn apply_dimension_edit(
        &mut self,
        sketch: DocumentSketchId,
        dimension: SketchConstraintId,
        edit: &SketchDimensionEdit,
        auto_scale_initial: bool,
    ) -> Result<(), SketchError> {
        self.sketches
            .get(sketch)?
            .geometry()
            .dimension_source(dimension)?;
        if let Some(limits) = edit.drive_limits {
            self.sketches
                .set_dimension_limits(sketch, dimension, limits)?;
        }
        if let Some(reference) = edit.reference {
            self.sketches
                .set_dimension_reference(sketch, dimension, reference)?;
        }
        let Some(source) = &edit.target_expression else {
            return Ok(());
        };
        if auto_scale_initial {
            self.scale_for_initial_dimension(sketch, dimension, source)?;
        }
        self.drive_dimension_target(sketch, dimension, source, edit.resolve_once)?;
        self.sketches
            .get(sketch)?
            .geometry()
            .validate_driving_dimension(dimension, &self.parameters)?;
        self.validate_arc_slot_width_edit(sketch, dimension)?;
        self.hold_measured_start(sketch, dimension)
    }
    fn scale_for_initial_dimension(
        &mut self,
        sketch: DocumentSketchId,
        dimension: SketchConstraintId,
        source: &str,
    ) -> Result<(), SketchError> {
        let geometry = self.sketches.get(sketch)?.geometry();
        if geometry.dimension_is_reference(dimension)? {
            return Ok(());
        }
        let driving_count = geometry
            .dimensional_constraints()
            .filter(|(c, _)| !geometry.dimension_is_reference(c.id).unwrap_or(true))
            .count();
        if driving_count != 1 {
            return Ok(());
        }
        let (_, category) = geometry.dimension_source(dimension)?;
        if category != crate::quantity::Dimension::Length {
            return Ok(());
        }
        let Ok(target) = self.parameters.evaluate_scalar_expression(source, category) else {
            return Ok(());
        };
        let old = geometry.measure_dimension(dimension)?.value;
        if old <= 1e-12 || target.value <= 1e-12 || (target.value - old).abs() <= 1e-12 {
            return Ok(());
        }
        let scale = target.value / old;
        let mut grounded: Vec<SketchEntityId> = self
            .resolve_sketch_projected_points(sketch)?
            .into_iter()
            .map(|p| p.id)
            .collect();
        for constraint in geometry.constraints() {
            if let PlanarConstraint::Fix { point, .. } = constraint.relation {
                grounded.push(point);
            }
        }
        let mut scaled = geometry.clone();
        scaled.scale_ungrounded(scale, &grounded)?;
        self.sketches.replace_geometry(sketch, scaled)
    }
    /// A distance grows from its first point, an arc's turn from its center and start, a radius
    /// from its center: those hold, and what hangs off the rest follows. With them held the
    /// sketch may have no solution; the ordinary recompute then decides.
    fn hold_measured_start(
        &mut self,
        sketch: DocumentSketchId,
        dimension: SketchConstraintId,
    ) -> Result<(), SketchError> {
        let geometry = self.sketches.get(sketch)?.geometry();
        let held = held_while_driven(geometry, dimension);
        if held.is_empty() {
            return Ok(());
        }
        let mut anchors = self.resolve_sketch_projected_points(sketch)?;
        for point in held {
            if !anchors.iter().any(|anchor| anchor.id == point) {
                anchors.push(*geometry.point(point)?);
            }
        }
        let value = self.driven_value(sketch, dimension)?;
        for end in value.map_or(Vec::new(), |value| {
            arc_ends_at_radius(geometry, dimension, value)
        }) {
            if !anchors.iter().any(|anchor| anchor.id == end.id) {
                anchors.push(end);
            }
        }
        let solved = geometry.solve_with_grounded_points(
            &self.parameters,
            &anchors,
            SolveOptions::default(),
            || false,
        );
        let Ok(outcome) = solved else {
            return Ok(());
        };
        if outcome.numerical().termination != SolveTermination::Converged {
            return Ok(());
        }
        let candidate = outcome.candidate().clone();
        self.sketches.replace_geometry(sketch, candidate)
    }
    /// The value a just-driven dimension now holds; example: an arc's new radius.
    fn driven_value(
        &self,
        sketch: DocumentSketchId,
        dimension: SketchConstraintId,
    ) -> Result<Option<f64>, SketchError> {
        let (parameter, _) = self
            .sketches
            .get(sketch)?
            .geometry()
            .dimension_source(dimension)?;
        Ok(self
            .parameters
            .get(parameter)
            .and_then(|state| state.current_value())
            .map(|value| value.value))
    }
    fn drive_dimension_target(
        &mut self,
        sketch: DocumentSketchId,
        dimension: SketchConstraintId,
        source: &str,
        resolve_once: bool,
    ) -> Result<(), SketchError> {
        let geometry = self.sketches.get(sketch)?.geometry();
        let (parameter, category) = geometry.dimension_source(dimension)?;
        self.parameters
            .validate_owned_scalar(parameter)
            .map_err(|cause| drive_error(parameter, source, cause))?;
        let target = self
            .parameters
            .evaluate_scalar_expression(source, category)
            .map_err(|cause| drive_error(parameter, source, cause))?;
        let collapsed_arc_zero = target.value == 0.0
            && category == crate::quantity::Dimension::Length
            && geometry.constraints().iter().any(|c| {
                c.id == dimension
                    && matches!(
                        c.relation,
                        PlanarConstraint::Diameter { curve, .. } if geometry.arc(curve).is_ok()
                    )
            });
        let limits = geometry.dimension_limits(dimension)?;
        if collapsed_arc_zero {
            let mut value = target;
            value.value = COLLAPSED_ARC_DIAMETER_CM;
            self.parameters
                .set_value(parameter, value)
                .map_err(|cause| drive_error(parameter, source, cause))?;
        } else if resolve_once {
            self.parameters
                .set_value(parameter, target)
                .map_err(|cause| drive_error(parameter, source, cause))?;
        } else {
            self.parameters
                .set_scalar_expression(parameter, source, category)
                .map_err(|cause| drive_error(parameter, source, cause))?;
        }
        self.parameters
            .model_value(parameter)
            .map_err(|cause| drive_error(parameter, source, cause))?;
        if let Some(clamped) = limits.map(|bounds| bounds.clamp(target.value))
            && clamped != target.value
        {
            let mut value = target;
            value.value = clamped;
            self.parameters
                .set_value(parameter, value)
                .map_err(|cause| drive_error(parameter, source, cause))?;
        }
        Ok(())
    }
    /// Refuse an arc-slot width edit that equals or exceeds twice the driven center-arc radius.
    fn validate_arc_slot_width_edit(
        &self,
        sketch: DocumentSketchId,
        dimension: SketchConstraintId,
    ) -> Result<(), SketchError> {
        let geometry = self.sketches.get(sketch)?.geometry();
        if geometry.dimension_is_reference(dimension)? {
            return Ok(());
        }
        let Some(constraint) = geometry.constraints().iter().find(|c| c.id == dimension) else {
            return Ok(());
        };
        let (cap_id, cap_radius) = match constraint.relation {
            PlanarConstraint::Diameter { curve, parameter } => {
                let Some(val) = self
                    .parameters
                    .get(parameter)
                    .and_then(|s| s.current_value())
                else {
                    return Ok(());
                };
                (curve, val.value * 0.5)
            }
            PlanarConstraint::Radius { curve, parameter } => {
                let Some(val) = self
                    .parameters
                    .get(parameter)
                    .and_then(|s| s.current_value())
                else {
                    return Ok(());
                };
                (curve, val.value)
            }
            _ => return Ok(()),
        };
        let Ok(cap) = geometry.arc(cap_id) else {
            return Ok(());
        };
        // Find concentric side arcs tangent to `cap`.
        let mut tangent_centers = Vec::new();
        for c in geometry.constraints() {
            if let PlanarConstraint::CircularTangent { curves: [a, b], .. } = c.relation {
                let other = if a == cap_id {
                    b
                } else if b == cap_id {
                    a
                } else {
                    continue;
                };
                if let Ok(side) = geometry.arc(other) {
                    tangent_centers.push(side.center);
                }
            }
        }
        let Some(&shared_center) = tangent_centers
            .iter()
            .find(|&&c| tangent_centers.iter().filter(|&&o| o == c).count() >= 2)
        else {
            return Ok(());
        };
        // Check if center radius is driven by a Distance constraint between shared_center and cap.center.
        for c in geometry.constraints() {
            if geometry.dimension_is_reference(c.id).unwrap_or(true) {
                continue;
            }
            if let PlanarConstraint::Distance {
                points: [p0, p1],
                parameter,
                ..
            } = c.relation
                && ((p0 == shared_center && p1 == cap.center)
                    || (p1 == shared_center && p0 == cap.center))
                && let Some(center_r) = self
                    .parameters
                    .get(parameter)
                    .and_then(|s| s.current_value())
                && cap_radius >= center_r.value
            {
                return Err(SketchError::Definition(format!(
                    "arc slot width {} exceeds twice center radius {}: inner arc radius must stay positive",
                    cap_radius * 2.0,
                    center_r.value
                )));
            }
        }
        Ok(())
    }
}
fn held_while_driven(geometry: &Sketch2D, dimension: SketchConstraintId) -> Vec<SketchEntityId> {
    let Some(constraint) = geometry
        .constraints()
        .iter()
        .find(|known| known.id == dimension)
    else {
        return Vec::new();
    };
    let center_of = |curve: SketchEntityId| {
        geometry
            .circle(curve)
            .map(|circle| circle.center)
            .or_else(|_| geometry.arc(curve).map(|arc| arc.center))
            .map_or(Vec::new(), |center| vec![center])
    };
    match constraint.relation {
        PlanarConstraint::Distance { points, .. } | PlanarConstraint::PointAngle { points, .. } => {
            vec![points[0]]
        }
        PlanarConstraint::Radius { curve, .. } | PlanarConstraint::Diameter { curve, .. } => {
            center_of(curve)
        }
        PlanarConstraint::ArcLength { arc, .. } => center_of(arc),
        PlanarConstraint::ArcSweep { arc, .. } => geometry
            .arc(arc)
            .map_or(Vec::new(), |arc| vec![arc.center, arc.start]),
        _ => Vec::new(),
    }
}
/// An arc keeps its turn as its size changes: both ends slide out along their own radii.
fn arc_ends_at_radius(
    geometry: &Sketch2D,
    dimension: SketchConstraintId,
    value: f64,
) -> Vec<SketchPoint2D> {
    let relation = geometry
        .constraints()
        .iter()
        .find(|known| known.id == dimension)
        .map(|constraint| &constraint.relation);
    let (curve, radius) = match relation {
        Some(PlanarConstraint::Radius { curve, .. }) => (*curve, value.abs()),
        Some(PlanarConstraint::Diameter { curve, .. }) => (*curve, value / 2.),
        _ => return Vec::new(),
    };
    let Ok(arc) = geometry.arc(curve) else {
        return Vec::new();
    };
    let Ok(center) = geometry.point(arc.center).map(|point| point.position) else {
        return Vec::new();
    };
    let slid = |id| {
        let at = geometry.point(id).ok()?.position;
        let reach = (at[0] - center[0]).hypot(at[1] - center[1]);
        (reach > 0.).then(|| SketchPoint2D {
            id,
            position: std::array::from_fn(|axis| {
                center[axis] + (at[axis] - center[axis]) * radius / reach
            }),
        })
    };
    [arc.start, arc.end].into_iter().filter_map(slid).collect()
}
fn drive_error(parameter: u64, source: &str, cause: impl std::fmt::Display) -> SketchError {
    SketchError::Definition(format!(
        "dimension parameter {parameter} drive expression {source:?}: expected a finite compatible owned Model scalar target: {cause}"
    ))
}
