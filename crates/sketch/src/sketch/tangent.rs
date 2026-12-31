// SPDX-License-Identifier: GPL-2.0-only
use super::{
    PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId, SketchError, tangent_residual,
};
use oblikovati_solve::{ad::DualNumber, residual::ResidualError};

/// Retained side of the oriented line A→B, never reselected during iteration.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum LineContactSide {
    Left,
    Right,
}
/// Retained external contact or explicit enclosing circular-curve identity by pair order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum CircleContact {
    External,
    FirstContainsSecond,
    SecondContainsFirst,
}
impl Sketch2D {
    /// Select and retain the current contact side; example: `sketch.add_line_tangent(id, line, curve)?`.
    pub fn add_line_tangent(
        &mut self,
        id: SketchConstraintId,
        line: SketchEntityId,
        curve: SketchEntityId,
    ) -> Result<(), SketchError> {
        self.shared_line_contact(line, curve)?;
        let values = self.line_curve_values(line, curve)?;
        let side = select_line_side(&values).map_err(|cause| selection_error(id, cause))?;
        self.add_constraint(id, PlanarConstraint::LineTangent { line, curve, side })
    }
    /// Retain the seed contact branch; shared points use radial orientation, otherwise the nearer target (external wins ties); example: `sketch.add_circular_tangent(id, [first, second])?`.
    pub fn add_circular_tangent(
        &mut self,
        id: SketchConstraintId,
        curves: [SketchEntityId; 2],
    ) -> Result<(), SketchError> {
        let touch = self.shared_circular_contact(curves)?;
        let values = self.circular_pair_values(curves)?;
        let contact = if let Some(touch) = touch {
            let point = self.point(touch)?.position;
            select_pinned_contact(&values, point)
        } else {
            select_circle_contact(&values)
        }
        .map_err(|cause| selection_error(id, cause))?;
        self.add_constraint(id, PlanarConstraint::CircularTangent { curves, contact })
    }
    pub(super) fn line_curve_values(
        &self,
        line: SketchEntityId,
        curve: SketchEntityId,
    ) -> Result<Vec<f64>, SketchError> {
        let mut values = Vec::new();
        for point in self.line(line)?.endpoints {
            values.extend(self.point(point)?.position);
        }
        if let Ok(ellipse) = self.ellipse(curve) {
            values.extend(self.point(ellipse.center())?.position);
            values.extend(ellipse.radii());
            values.push(ellipse.orientation());
            return Ok(values);
        }
        let (center, radius) = self.frame_values(self.circular_frame(curve)?)?;
        values.extend([center[0], center[1], radius]);
        Ok(values)
    }
    fn circular_pair_values(&self, curves: [SketchEntityId; 2]) -> Result<Vec<f64>, SketchError> {
        let first = self.frame_values(self.circular_frame(curves[0])?)?;
        let second = self.frame_values(self.circular_frame(curves[1])?)?;
        let mut values = first.0.to_vec();
        values.extend(second.0);
        values.extend([first.1, second.1]);
        Ok(values)
    }
    /// Solve while preferring the current radii of the given circles during initial tangency.
    pub fn solve_preserving_circle_radii(
        &self,
        parameters: &crate::parameter::ParameterCollection<u64>,
        anchors: &[super::SketchPoint2D],
        curves: [SketchEntityId; 2],
        options: oblikovati_solve::nonlinear::SolveOptions,
    ) -> Result<Option<Sketch2D>, SketchError> {
        let prepared = super::grounded::prepare(self, parameters, anchors)?;
        let mut preferences = Vec::new();
        for id in curves {
            if let Ok(circle) = self.circle(id) {
                self.push_radius_preference(&prepared, id, circle.radius, &mut preferences)?;
            }
        }
        self.solve_with_preferences(&prepared, &preferences, options)
    }
    /// Solve EqualRadius preferring the second curve's radius and both curve centers so
    /// free circles adopt the second curve's size and free arcs enlarge radially in place.
    pub fn solve_preserving_equal_radius(
        &self,
        parameters: &crate::parameter::ParameterCollection<u64>,
        anchors: &[super::SketchPoint2D],
        curves: [SketchEntityId; 2],
        options: oblikovati_solve::nonlinear::SolveOptions,
    ) -> Result<Option<Sketch2D>, SketchError> {
        let prepared = super::grounded::prepare(self, parameters, anchors)?;
        let mut preferences = Vec::new();
        self.push_first_equal_radius_prefs(&prepared, curves[0], curves[1], &mut preferences)?;
        self.push_second_equal_radius_prefs(&prepared, curves[1], &mut preferences)?;
        self.solve_with_preferences(&prepared, &preferences, options)
    }
    fn push_first_equal_radius_prefs(
        &self,
        prepared: &super::grounded::GroundedSketch,
        first: SketchEntityId,
        second: SketchEntityId,
        preferences: &mut Vec<(usize, f64)>,
    ) -> Result<(), SketchError> {
        if let Ok(arc) = self.arc(first) {
            self.push_point_preference(prepared, arc.center, preferences)?;
            if let Some(target_r) = self.circular_radius(second) {
                self.push_arc_radial_preferences(prepared, arc, target_r, preferences)?;
            }
        } else if let Ok(circle) = self.circle(first) {
            self.push_point_preference(prepared, circle.center, preferences)?;
        }
        Ok(())
    }
    fn push_second_equal_radius_prefs(
        &self,
        prepared: &super::grounded::GroundedSketch,
        second: SketchEntityId,
        preferences: &mut Vec<(usize, f64)>,
    ) -> Result<(), SketchError> {
        if let Ok(circle) = self.circle(second) {
            self.push_radius_preference(prepared, second, circle.radius, preferences)?;
            self.push_point_preference(prepared, circle.center, preferences)?;
        } else if let Ok(arc) = self.arc(second) {
            for point in [arc.center, arc.start, arc.end] {
                self.push_point_preference(prepared, point, preferences)?;
            }
        }
        Ok(())
    }
    fn push_radius_preference(
        &self,
        prepared: &super::grounded::GroundedSketch,
        id: SketchEntityId,
        radius: f64,
        preferences: &mut Vec<(usize, f64)>,
    ) -> Result<(), SketchError> {
        let col = self.variable_column(super::variables::SketchVariable::Radius(id))?;
        if let (Some(slot), _) = prepared.preference_slot(col, radius) {
            preferences.push((slot, radius));
        }
        Ok(())
    }
    fn push_point_preference(
        &self,
        prepared: &super::grounded::GroundedSketch,
        point_id: SketchEntityId,
        preferences: &mut Vec<(usize, f64)>,
    ) -> Result<(), SketchError> {
        let pos = self.point(point_id)?.position;
        self.push_point_target_preference(prepared, point_id, pos, preferences)
    }
    fn push_point_target_preference(
        &self,
        prepared: &super::grounded::GroundedSketch,
        point_id: SketchEntityId,
        target: [f64; 2],
        preferences: &mut Vec<(usize, f64)>,
    ) -> Result<(), SketchError> {
        for (axis, variable) in self.point_variables(&[point_id]).into_iter().enumerate() {
            let col = self.variable_column(variable)?;
            if let (Some(slot), _) = prepared.preference_slot(col, target[axis]) {
                preferences.push((slot, target[axis]));
            }
        }
        Ok(())
    }
    fn circular_radius(&self, id: SketchEntityId) -> Option<f64> {
        if let Ok(circle) = self.circle(id) {
            return Some(circle.radius);
        }
        let arc = self.arc(id).ok()?;
        let c = self.point(arc.center).ok()?.position;
        let s = self.point(arc.start).ok()?.position;
        let r = (s[0] - c[0]).hypot(s[1] - c[1]);
        (r.is_finite() && r > 0.0).then_some(r)
    }
    fn push_arc_radial_preferences(
        &self,
        prepared: &super::grounded::GroundedSketch,
        arc: &super::SketchArc2D,
        target_r: f64,
        preferences: &mut Vec<(usize, f64)>,
    ) -> Result<(), SketchError> {
        let c = self.point(arc.center)?.position;
        for endpoint in [arc.start, arc.end] {
            let p = self.point(endpoint)?.position;
            let r = (p[0] - c[0]).hypot(p[1] - c[1]);
            if r.is_finite() && r > f64::EPSILON {
                let scale = target_r / r;
                let target = [c[0] + (p[0] - c[0]) * scale, c[1] + (p[1] - c[1]) * scale];
                self.push_point_target_preference(prepared, endpoint, target, preferences)?;
            }
        }
        Ok(())
    }
    fn solve_with_preferences(
        &self,
        prepared: &super::grounded::GroundedSketch,
        preferences: &[(usize, f64)],
        options: oblikovati_solve::nonlinear::SolveOptions,
    ) -> Result<Option<Sketch2D>, SketchError> {
        if preferences.is_empty() {
            return Ok(None);
        }
        let warm = prepared.warm_start_values(self);
        let result = run_preference_solve(&warm, prepared, preferences, options)?;
        if result.solution.termination != oblikovati_solve::nonlinear::SolveTermination::Converged {
            return Ok(None);
        }
        self.candidate_values(&prepared.restore(&result.solution.values)?)
            .map(Some)
    }
}

fn run_preference_solve(
    warm: &[f64],
    prepared: &super::grounded::GroundedSketch,
    preferences: &[(usize, f64)],
    options: oblikovati_solve::nonlinear::SolveOptions,
) -> Result<oblikovati_solve::nonlinear::PreferenceResult, SketchError> {
    oblikovati_solve::nonlinear::solve_with_preference(
        warm,
        &prepared.blocks(),
        &prepared.constants,
        preferences,
        options,
        || false,
    )
    .map_err(|cause| super::source::source_failure(&prepared.origins, cause))
}
pub(super) fn constants(values: &[f64]) -> Result<Vec<DualNumber>, ResidualError> {
    Ok(values
        .iter()
        .map(|value| DualNumber::constant(*value))
        .collect::<Result<_, _>>()?)
}
pub(super) fn select_line_side(values: &[f64]) -> Result<LineContactSide, ResidualError> {
    let variables = constants(values)?;
    let signed = tangent_residual::signed_line_distance(&variables)?.value();
    select_signed_side(signed)
}
pub(super) fn select_signed_side(signed: f64) -> Result<LineContactSide, ResidualError> {
    if signed == 0.0 {
        return Err(ResidualError::Domain("line contact signed distance 0.0: expected a nonzero seed side or an explicit Left/Right constraint".into()));
    }
    Ok(if signed > 0.0 {
        LineContactSide::Left
    } else {
        LineContactSide::Right
    })
}
fn select_circle_contact(values: &[f64]) -> Result<CircleContact, ResidualError> {
    let variables = constants(values)?;
    let (first, second) = (&variables[4], &variables[5]);
    let distance = super::residual::point(&variables, 0)?
        .minus(&super::residual::point(&variables, 2)?)?
        .length()?
        .value();
    let external = first.plus(second)?.value();
    let internal = first.minus(second)?.abs()?.value();
    let contact =
        choose_circle_contact(distance, external, internal, first.value(), second.value());
    tangent_residual::circle_tangent(&variables, contact)?;
    Ok(contact)
}

fn choose_circle_contact(
    distance: f64,
    external: f64,
    internal: f64,
    first: f64,
    second: f64,
) -> CircleContact {
    if (distance - internal).abs() >= (distance - external).abs() {
        CircleContact::External
    } else if first > second {
        CircleContact::FirstContainsSecond
    } else {
        CircleContact::SecondContainsFirst
    }
}
fn selection_error(id: SketchConstraintId, cause: ResidualError) -> SketchError {
    SketchError::ContactSelection {
        constraint: id,
        cause,
    }
}

fn select_pinned_contact(values: &[f64], touch: [f64; 2]) -> Result<CircleContact, ResidualError> {
    let mut values = values.to_vec();
    values.extend(touch);
    let variables = constants(&values)?;
    if values[4] == 0.0 || values[5] == 0.0 {
        // The side opens between the two centers.
        tangent_residual::pinned_circular_tangent(&variables, CircleContact::External)?;
        return Ok(CircleContact::External);
    }
    let dot = tangent_residual::radial_contact_dot(&variables)?.value();
    let contact = if dot <= 0.0 {
        CircleContact::External
    } else if values[4] > values[5] {
        CircleContact::FirstContainsSecond
    } else {
        CircleContact::SecondContainsFirst
    };
    tangent_residual::pinned_circular_tangent(&variables, contact)?;
    Ok(contact)
}

#[cfg(test)]
#[path = "tangent_equal_radius_tests.rs"]
mod equal_radius_tests;
