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
        let endpoints = self.line(line)?.endpoints;
        let mut values = Vec::new();
        for point in endpoints {
            values.extend(self.point(point)?.position);
        }
        if let Ok(ellipse) = self.ellipse(curve) {
            values.extend(self.point(ellipse.center())?.position);
            values.extend(ellipse.radii());
            values.push(ellipse.orientation());
            return Ok(values);
        }
        let (center, radius) = self.frame_values(self.circular_frame(curve)?)?;
        values.extend(center);
        values.push(radius);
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
    pub(crate) fn solve_preserving_circle_radii(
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
    pub(crate) fn solve_preserving_equal_radius(
        &self,
        parameters: &crate::parameter::ParameterCollection<u64>,
        anchors: &[super::SketchPoint2D],
        curves: [SketchEntityId; 2],
        options: oblikovati_solve::nonlinear::SolveOptions,
    ) -> Result<Option<Sketch2D>, SketchError> {
        let prepared = super::grounded::prepare(self, parameters, anchors)?;
        let mut preferences = Vec::new();
        let [first, second] = curves;
        if let Ok(arc) = self.arc(first) {
            self.push_point_preference(&prepared, arc.center, &mut preferences)?;
            if let Some(target_r) = self.circular_radius(second) {
                self.push_arc_radial_preferences(&prepared, arc, target_r, &mut preferences)?;
            }
        } else if let Ok(circle) = self.circle(first) {
            self.push_point_preference(&prepared, circle.center, &mut preferences)?;
        }
        if let Ok(circle) = self.circle(second) {
            self.push_radius_preference(&prepared, second, circle.radius, &mut preferences)?;
            self.push_point_preference(&prepared, circle.center, &mut preferences)?;
        } else if let Ok(arc) = self.arc(second) {
            for point in [arc.center, arc.start, arc.end] {
                self.push_point_preference(&prepared, point, &mut preferences)?;
            }
        }
        self.solve_with_preferences(&prepared, &preferences, options)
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
        let result = oblikovati_solve::nonlinear::solve_with_preference(
            &prepared.warm_start_values(self),
            &prepared.blocks(),
            &prepared.constants,
            preferences,
            options,
            || false,
        )
        .map_err(|cause| super::source::source_failure(&prepared.origins, cause))?;
        if result.solution.termination != oblikovati_solve::nonlinear::SolveTermination::Converged {
            return Ok(None);
        }
        let values = prepared.restore(&result.solution.values)?;
        self.candidate_values(&values).map(Some)
    }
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
    let first = &variables[4];
    let second = &variables[5];
    let distance = super::residual::point(&variables, 0)?
        .minus(&super::residual::point(&variables, 2)?)?
        .length()?
        .value();
    let external = first.plus(second)?.value();
    let internal = first.minus(second)?.abs()?.value();
    let contact = if (distance - internal).abs() < (distance - external).abs() {
        if first.value() > second.value() {
            CircleContact::FirstContainsSecond
        } else {
            CircleContact::SecondContainsFirst
        }
    } else {
        CircleContact::External
    };
    tangent_residual::circle_tangent(&variables, contact)?;
    Ok(contact)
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
mod equal_radius_tests {
    use super::*;
    use crate::parameter::ParameterCollection;
    use oblikovati_solve::nonlinear::SolveOptions;

    #[test]
    fn equal_radius_between_free_circles_adopts_second_radius() {
        let mut sketch = Sketch2D::default();
        let (c1, c2) = (SketchEntityId(1), SketchEntityId(2));
        let (k1, k2) = (SketchEntityId(3), SketchEntityId(4));
        sketch.add_point(c1, [-0.7, -4.8]).unwrap();
        sketch.add_point(c2, [-0.7, -6.7821]).unwrap();
        sketch.add_circle(k1, c1, 0.3).unwrap();
        sketch.add_circle(k2, c2, 0.4891).unwrap();
        sketch
            .add_constraint(
                SketchConstraintId(1),
                PlanarConstraint::EqualRadius { curves: [k1, k2] },
            )
            .unwrap();
        let solved = sketch
            .solve_preserving_equal_radius(
                &ParameterCollection::new(crate::units::UnitsOfMeasure::default()),
                &[],
                [k1, k2],
                SolveOptions::default(),
            )
            .unwrap()
            .expect("expected converged equal-radius solve");
        assert!((solved.circle(k1).unwrap().radius - 0.4891).abs() < 1e-6);
        assert!((solved.circle(k2).unwrap().radius - 0.4891).abs() < 1e-6);
        let p1 = solved.point(c1).unwrap().position;
        let p2 = solved.point(c2).unwrap().position;
        assert!(((p1[0] - p2[0]).hypot(p1[1] - p2[1]) - 1.9821).abs() < 1e-6);
    }

    #[test]
    fn equal_radius_arc_to_fixed_circle_preserves_center_and_sweep() {
        let mut sketch = Sketch2D::default();
        let (cc, ac, a_start, a_end) = (
            SketchEntityId(1),
            SketchEntityId(2),
            SketchEntityId(3),
            SketchEntityId(4),
        );
        let (circle, arc) = (SketchEntityId(5), SketchEntityId(6));
        let (cy, cz) = (-0.5, 1.0);
        let (ay, az) = (cy + 0.29, cz - 0.945_422_239_002_235_4);
        let r0 = 0.2_f64;
        let half = 73.53_f64.to_radians();
        sketch.add_point(cc, [cy, cz]).unwrap();
        sketch.add_point(ac, [ay, az]).unwrap();
        sketch
            .add_point(a_start, [ay + r0 * (-half).cos(), az + r0 * (-half).sin()])
            .unwrap();
        sketch
            .add_point(a_end, [ay + r0 * half.cos(), az + r0 * half.sin()])
            .unwrap();
        sketch.add_circle(circle, cc, 0.36).unwrap();
        sketch.add_arc(arc, ac, [a_start, a_end], true).unwrap();
        sketch
            .add_constraint(
                SketchConstraintId(1),
                PlanarConstraint::FixCircle {
                    circle,
                    center: [cy, cz],
                    radius: 0.36,
                },
            )
            .unwrap();
        sketch
            .add_constraint(
                SketchConstraintId(2),
                PlanarConstraint::EqualRadius {
                    curves: [arc, circle],
                },
            )
            .unwrap();
        let solved = sketch
            .solve_preserving_equal_radius(
                &ParameterCollection::new(crate::units::UnitsOfMeasure::default()),
                &[],
                [arc, circle],
                SolveOptions::default(),
            )
            .unwrap()
            .expect("expected converged arc-circle equal-radius solve");
        let new_ac = solved.point(ac).unwrap().position;
        let new_s = solved.point(a_start).unwrap().position;
        let new_e = solved.point(a_end).unwrap().position;
        let new_r = (new_s[0] - new_ac[0]).hypot(new_s[1] - new_ac[1]);
        assert!((new_r - 0.36).abs() < 1e-6);
        assert!(((new_ac[0] - cy).hypot(new_ac[1] - cz) - 0.9889).abs() < 1e-4);
        let sweep = ((new_e[1] - new_ac[1]).atan2(new_e[0] - new_ac[0])
            - (new_s[1] - new_ac[1]).atan2(new_s[0] - new_ac[0]))
        .rem_euclid(std::f64::consts::TAU)
        .to_degrees();
        assert!((sweep - 147.06).abs() < 1e-2, "sweep was {sweep}");
    }
}
