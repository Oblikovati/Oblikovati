// SPDX-License-Identifier: GPL-2.0-only
//! An arc that leaves a line's end along the line's own direction.
use super::*;
use crate::sketch::{SketchEntityId, SketchError, SketchGeometricConstraintCreation};

/// The line and which of its ends the arc leaves, and where it arrives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SketchTangentArcCreation {
    pub line: SketchEntityId,
    pub vertex: SketchEntityId,
    pub end: [f64; 2],
}
/// A line or arc endpoint that a tangent arc leaves, and where it arrives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SketchCurveTangentArcCreation {
    pub curve: SketchEntityId,
    pub vertex: SketchEntityId,
    pub end: [f64; 2],
    pub end_vertex: Option<SketchEntityId>,
}
/// The arc, its new end vertex and the tangency relation that binds it to the line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SketchTangentArcReport {
    pub sketch: DocumentSketchId,
    pub arc: SketchEntityId,
    pub end: SketchEntityId,
    pub constraint: SketchConstraintId,
}
/// The circle through the vertex and the end, tangent to the curve at the vertex.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TangentCircle {
    pub center: [f64; 2],
    pub counter_clockwise: bool,
}
/// Solve for the circle leaving `vertex` along `along` to `end`.
/// Example: `tangent_circle_from_direction([0., 0.], [1., 0.], [1., 1.])?`.
pub fn tangent_circle_from_direction(
    vertex: [f64; 2],
    along: [f64; 2],
    end: [f64; 2],
) -> Result<TangentCircle, SketchError> {
    let length = along[0].hypot(along[1]);
    let chord = [end[0] - vertex[0], end[1] - vertex[1]];
    let cross = (along[0] * chord[1] - along[1] * chord[0]) / length.max(f64::MIN_POSITIVE);
    if length == 0. || cross == 0. {
        return Err(SketchError::Definition(format!(
            "tangent arc from {vertex:?} along {along:?} to {end:?}: expected an end off the line"
        )));
    }
    let signed_radius = (chord[0] * chord[0] + chord[1] * chord[1]) / (2. * cross);
    let normal = [-along[1] / length, along[0] / length];
    Ok(TangentCircle {
        center: [
            vertex[0] + normal[0] * signed_radius,
            vertex[1] + normal[1] * signed_radius,
        ],
        counter_clockwise: signed_radius > 0.,
    })
}
/// Solve for the circle; an end straight along the line has no finite radius.
#[cfg(test)]
fn tangent_circle(
    from: [f64; 2],
    vertex: [f64; 2],
    end: [f64; 2],
) -> Result<TangentCircle, SketchError> {
    tangent_circle_from_direction(vertex, [vertex[0] - from[0], vertex[1] - from[1]], end)
}
/// Outward tangent direction leaving `curve` (line or arc) at one of its endpoints.
/// Example: `curve_endpoint_tangent(&geometry, curve, vertex)?`.
pub fn curve_endpoint_tangent(
    geometry: &Sketch2D,
    curve: SketchEntityId,
    vertex: SketchEntityId,
) -> Result<[f64; 2], SketchError> {
    if let Ok(line) = geometry.line(curve) {
        let [first, second] = line.endpoints;
        let other = if first == vertex {
            second
        } else if second == vertex {
            first
        } else {
            return Err(SketchError::Definition(format!(
                "tangent arc vertex {vertex:?} on line {curve:?} with ends {first:?} and {second:?}: expected one of its ends"
            )));
        };
        let from = geometry.point(other)?.position;
        let at = geometry.point(vertex)?.position;
        return Ok([at[0] - from[0], at[1] - from[1]]);
    }
    let arc = geometry.arc(curve)?;
    let leaving_end = if arc.end == vertex {
        true
    } else if arc.start == vertex {
        false
    } else {
        return Err(SketchError::Definition(format!(
            "tangent arc vertex {vertex:?} on arc {curve:?} with ends {:?} and {:?}: expected one of its ends",
            arc.start, arc.end
        )));
    };
    let center = geometry.point(arc.center)?.position;
    let at = geometry.point(vertex)?.position;
    let radial = [at[0] - center[0], at[1] - center[1]];
    let ccw_tangent = leaving_end == arc.counter_clockwise;
    Ok(if ccw_tangent {
        [-radial[1], radial[0]]
    } else {
        [radial[1], -radial[0]]
    })
}
impl DocumentSnapshot {
    /// Author one tangent arc against current solved geometry.
    /// Example: `snapshot.create_tangent_arc(sketch, &input, options, ids)?;`.
    pub fn create_tangent_arc(
        &mut self,
        sketch: DocumentSketchId,
        input: &SketchTangentArcCreation,
        solve_options: SolveOptions,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<SketchTangentArcReport, SketchLineCreationError> {
        self.create_curve_tangent_arc(
            sketch,
            &SketchCurveTangentArcCreation {
                curve: input.line,
                vertex: input.vertex,
                end: input.end,
                end_vertex: None,
            },
            solve_options,
            ids,
        )
    }
    /// Author one tangent arc leaving either a line or an arc endpoint.
    /// Example: `snapshot.create_curve_tangent_arc(sketch, &input, options, ids)?;`.
    pub fn create_curve_tangent_arc(
        &mut self,
        sketch: DocumentSketchId,
        input: &SketchCurveTangentArcCreation,
        solve_options: SolveOptions,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<SketchTangentArcReport, SketchLineCreationError> {
        let mut geometry = self
            .current_sketch_authoring_geometry(sketch, solve_options)
            .map_err(SketchLineCreationError::Sketch)?;
        let is_line = geometry.line(input.curve).is_ok();
        let vertex_pos = geometry
            .point(input.vertex)
            .map_err(SketchLineCreationError::Sketch)?
            .position;
        let along = curve_endpoint_tangent(&geometry, input.curve, input.vertex)
            .map_err(SketchLineCreationError::Sketch)?;
        let circle = tangent_circle_from_direction(vertex_pos, along, input.end)
            .map_err(SketchLineCreationError::Sketch)?;
        let end_input = match input.end_vertex {
            Some(id) => SketchPointInput::Owned(id),
            None => SketchPointInput::New(input.end),
        };
        let primitive = SketchPrimitiveCreation::Arc {
            center: SketchPointInput::New(circle.center),
            endpoints: [SketchPointInput::Owned(input.vertex), end_input],
            counter_clockwise: circle.counter_clockwise,
            construction: false,
        };
        let report = append_primitive(&mut geometry, sketch, &primitive, ids)
            .map_err(SketchLineCreationError::Primitive)?;
        let constraint = ids
            .allocate_sketch_constraint(sketch)
            .map_err(SketchLineCreationError::Constraint)?;
        let relation = if is_line {
            SketchGeometricConstraintCreation::LineTangent {
                line: input.curve,
                curve: report.entity,
            }
        } else {
            SketchGeometricConstraintCreation::CircularTangent {
                curves: [input.curve, report.entity],
            }
        };
        relation
            .append(&mut geometry, constraint)
            .map_err(SketchLineCreationError::Sketch)?;
        self.sketches
            .replace_geometry(sketch, geometry)
            .map_err(SketchLineCreationError::Sketch)?;
        Ok(SketchTangentArcReport {
            sketch,
            arc: report.entity,
            end: report.points[2],
            constraint,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_left_turn_is_counter_clockwise_and_its_centre_sits_on_the_normal() {
        let circle = tangent_circle([-1., 0.], [0., 0.], [1., 1.]).unwrap();
        assert!(circle.counter_clockwise);
        assert_eq!(circle.center, [0., 1.]);
    }
    #[test]
    fn a_right_turn_is_clockwise() {
        let circle = tangent_circle([-1., 0.], [0., 0.], [1., -1.]).unwrap();
        assert!(!circle.counter_clockwise);
        assert_eq!(circle.center, [0., -1.]);
    }
    #[test]
    fn an_end_straight_along_the_line_is_refused_with_both_points() {
        let cause = tangent_circle([-1., 0.], [0., 0.], [5., 0.])
            .unwrap_err()
            .to_string();
        assert!(cause.contains("expected an end off the line"), "{cause}");
    }
    #[test]
    fn major_arc_continuation_matches_captured_center_and_radius() {
        let mut sketch = Sketch2D::default();
        let (x, y, r) = (-0.7721_f64, -0.8036_f64, 0.43858027_f64);
        let theta = 272.56_f64.to_radians();
        let [c, s, e, arc_id] = [2, 3, 4, 5].map(SketchEntityId);
        sketch.add_point(c, [x, y]).unwrap();
        sketch.add_point(s, [x, y - r]).unwrap();
        sketch.add_point(e, [x + r, y]).unwrap();
        sketch.add_arc(arc_id, c, [s, e], true).unwrap();
        let along = curve_endpoint_tangent(&sketch, arc_id, e).unwrap();
        let target = [x + r * theta.cos(), y + r * theta.sin()];
        let circle = tangent_circle_from_direction([x + r, y], along, target).unwrap();
        assert!(circle.counter_clockwise);
        assert!((circle.center[0] - x).abs() < 1e-6);
        assert!((circle.center[1] - y).abs() < 1e-6);
    }
    #[test]
    fn editing_major_tangent_continuation_radius_solves_to_five_millimetres() {
        use crate::parameter::ParameterCollection;
        use crate::sketch::{PlanarConstraint, SketchConstraintId};
        let mut sketch = Sketch2D::default();
        let (x, y, r) = (-0.7721_f64, -0.8036_f64, 0.43858027_f64);
        let theta = 272.56_f64.to_radians();
        sketch.add_point(SketchEntityId(2), [x, y]).unwrap();
        sketch.add_point(SketchEntityId(3), [x, y - r]).unwrap();
        sketch.add_point(SketchEntityId(4), [x + r, y]).unwrap();
        sketch
            .add_arc(
                SketchEntityId(5),
                SketchEntityId(2),
                [SketchEntityId(3), SketchEntityId(4)],
                true,
            )
            .unwrap();
        sketch.add_point(SketchEntityId(7), [x, y]).unwrap();
        sketch.add_point(SketchEntityId(8), [x + r, y]).unwrap();
        sketch
            .add_point(
                SketchEntityId(9),
                [x + r * theta.cos(), y + r * theta.sin()],
            )
            .unwrap();
        sketch
            .add_arc(
                SketchEntityId(10),
                SketchEntityId(7),
                [SketchEntityId(8), SketchEntityId(9)],
                true,
            )
            .unwrap();
        sketch
            .add_constraint(
                SketchConstraintId(1),
                PlanarConstraint::Coincident {
                    points: [SketchEntityId(4), SketchEntityId(8)],
                },
            )
            .unwrap();
        sketch
            .add_constraint(
                SketchConstraintId(2),
                PlanarConstraint::CircularTangent {
                    curves: [SketchEntityId(5), SketchEntityId(10)],
                    contact: crate::sketch::CircleContact::FirstContainsSecond,
                },
            )
            .unwrap();
        let mut parameters = ParameterCollection::new(crate::units::UnitsOfMeasure::default());
        let param_id = 1u64;
        parameters.insert_auto_model(param_id, "5 mm").unwrap();
        sketch
            .add_constraint(
                SketchConstraintId(3),
                PlanarConstraint::Radius {
                    curve: SketchEntityId(10),
                    parameter: param_id,
                },
            )
            .unwrap();
        let solved = sketch
            .solve(&parameters, SolveOptions::default(), || false)
            .unwrap();
        assert_eq!(
            solved.numerical().termination,
            oblikovati_solve::nonlinear::SolveTermination::Converged,
        );
        let c = solved
            .candidate()
            .point(SketchEntityId(7))
            .unwrap()
            .position;
        let s = solved
            .candidate()
            .point(SketchEntityId(8))
            .unwrap()
            .position;
        let e = solved
            .candidate()
            .point(SketchEntityId(9))
            .unwrap()
            .position;
        let radius = (s[0] - c[0]).hypot(s[1] - c[1]);
        let a0 = (s[1] - c[1]).atan2(s[0] - c[0]);
        let a1 = (e[1] - c[1]).atan2(e[0] - c[0]);
        let sweep_deg = (a1 - a0).rem_euclid(std::f64::consts::TAU).to_degrees();
        let length = radius * sweep_deg.to_radians();
        assert!((radius - 0.5).abs() < 1e-6, "radius {radius}");
        eprintln!(
            "SOLVED: radius={:.6} mm, sweep={:.4} deg, length={:.6} mm",
            radius * 10.,
            sweep_deg,
            length * 10.
        );
    }
}
