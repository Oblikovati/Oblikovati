// SPDX-License-Identifier: GPL-2.0-only
use super::{
    AngleTurn, CircleContact, LineContactSide, Sketch2D, SketchEntityId, SketchError,
    geometry::require_position,
};

/// Stable constraint identity, separate from the point/curve identity namespace.
pub use oblikovati_foundation::SketchConstraintId;
/// Application distance measure; this is not a wire DTO or API enum replacement.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum DistanceMeasure {
    Aligned,
    Horizontal,
    Vertical,
}
/// Application-owned relation between two analytic planar lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum LineRelation {
    Parallel,
    Perpendicular,
    Collinear,
    EqualLength,
}
/// Authored references remain intact when numerical values change.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum PlanarConstraint {
    Coincident {
        points: [SketchEntityId; 2],
    },
    Horizontal {
        points: [SketchEntityId; 2],
    },
    Vertical {
        points: [SketchEntityId; 2],
    },
    EllipseAxisAlignment {
        ellipse: SketchEntityId,
        major_axis: bool,
        vertical: bool,
    },
    LineHorizontal {
        line: SketchEntityId,
    },
    LineVertical {
        line: SketchEntityId,
    },
    Fix {
        point: SketchEntityId,
        position: [f64; 2],
    },
    FixCircle {
        circle: SketchEntityId,
        center: [f64; 2],
        radius: f64,
    },
    Ground {
        points: Vec<super::SketchPoint2D>,
    },
    ArcMidpoint {
        point: SketchEntityId,
        arc: SketchEntityId,
    },
    Midpoint {
        point: SketchEntityId,
        line: SketchEntityId,
    },
    PointOnLine {
        point: SketchEntityId,
        line: SketchEntityId,
    },
    Offset {
        point: SketchEntityId,
        line: SketchEntityId,
        parameter: u64,
        side: LineContactSide,
        linear_diameter: bool,
    },
    Angle {
        lines: [SketchEntityId; 2],
        parameter: u64,
        turn: AngleTurn,
        /// The angle is in the sector between the first line and the other way of the second one.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        supplement: bool,
    },
    ThreePointAngle {
        vertex: SketchEntityId,
        points: [SketchEntityId; 2],
        parameter: u64,
        turn: AngleTurn,
    },
    /// Direction from the first point to the second relative to the sketch +x axis.
    PointAngle {
        points: [SketchEntityId; 2],
        parameter: u64,
    },
    /// The line's direction from the sketch +x axis, the angle a numeric Line input retains.
    LineAngle {
        line: SketchEntityId,
        parameter: u64,
    },
    AxisCollinear {
        axes: [super::SketchAxisOperand; 2],
    },
    AxisRelation {
        axes: [super::SketchAxisOperand; 2],
        perpendicular: bool,
    },
    Lines {
        lines: [SketchEntityId; 2],
        relation: LineRelation,
    },
    PointOnCircularCurve {
        point: SketchEntityId,
        curve: SketchEntityId,
    },
    Concentric {
        curves: [SketchEntityId; 2],
    },
    EqualRadius {
        curves: [SketchEntityId; 2],
    },
    Diameter {
        curve: SketchEntityId,
        parameter: u64,
    },
    /// The turn an arc spans, whichever way it runs.
    ArcSweep {
        arc: SketchEntityId,
        parameter: u64,
    },
    ArcLength {
        arc: SketchEntityId,
        parameter: u64,
    },
    EllipseRadius {
        ellipse: SketchEntityId,
        parameter: u64,
    },
    OffsetSplineDistance {
        offset: SketchEntityId,
        parameter: u64,
        side: super::LineContactSide,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        signed: bool,
    },
    CircleOffset {
        source: SketchEntityId,
        offset: SketchEntityId,
        parameter: u64,
        inward: bool,
    },
    CornerSetback {
        points: [SketchEntityId; 3],
        parameter: u64,
    },
    EllipseMinorRadius {
        ellipse: SketchEntityId,
        parameter: u64,
    },
    Radius {
        curve: SketchEntityId,
        parameter: u64,
    },
    LineTangent {
        line: SketchEntityId,
        curve: SketchEntityId,
        side: LineContactSide,
    },
    TangentDistance {
        line: SketchEntityId,
        curve: SketchEntityId,
        parameter: u64,
        options: super::TangentDistanceOptions,
        contact: super::TangentDistanceContact,
    },
    CircularTangent {
        curves: [SketchEntityId; 2],
        contact: CircleContact,
    },
    Distance {
        points: [SketchEntityId; 2],
        measure: DistanceMeasure,
        parameter: u64,
    },
    Symmetric {
        elements: [SketchEntityId; 2],
        axis: SketchEntityId,
    },
    Smooth {
        curves: [SketchEntityId; 2],
    },
}
/// One ordered constraint with identity for diagnostics and later persistence.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchConstraint {
    pub id: SketchConstraintId,
    pub relation: PlanarConstraint,
}
impl Sketch2D {
    /// Add a validated relation; example: `sketch.add_constraint(id, PlanarConstraint::Horizontal { points: [a, b] })?`.
    pub fn add_constraint(
        &mut self,
        id: SketchConstraintId,
        relation: PlanarConstraint,
    ) -> Result<(), SketchError> {
        if id.0 == 0
            || self
                .constraints
                .iter()
                .any(|constraint| constraint.id == id)
        {
            return Err(SketchError::Definition(format!(
                "sketch constraint {id:?}: expected a unique nonzero identity"
            )));
        }
        self.validate_constraint_relation(&relation)?;
        self.constraints.push(SketchConstraint { id, relation });
        Ok(())
    }
    pub(crate) fn validate_constraint_relation(
        &self,
        relation: &PlanarConstraint,
    ) -> Result<(), SketchError> {
        for point in self.constraint_points(relation)? {
            self.point(point)?;
        }
        self.validate_contact_ownership(relation)?;
        if let PlanarConstraint::Ground { points } = relation {
            super::ground_constraint::validate_anchors(points)?;
        }
        if let PlanarConstraint::Fix { position, .. } = relation {
            require_position(*position)?;
        }
        if let PlanarConstraint::FixCircle { center, radius, .. } = relation {
            require_position(*center)?;
            if !radius.is_finite() || *radius <= 0.0 {
                return Err(SketchError::Definition(format!(
                    "fixed circle radius {radius:?}: expected a finite positive value"
                )));
            }
        }
        Ok(())
    }
    pub(super) fn constraint_points(
        &self,
        relation: &PlanarConstraint,
    ) -> Result<Vec<SketchEntityId>, SketchError> {
        Ok(match relation {
            PlanarConstraint::Coincident { points }
            | PlanarConstraint::Horizontal { points }
            | PlanarConstraint::Vertical { points }
            | PlanarConstraint::Distance { points, .. }
            | PlanarConstraint::PointAngle { points, .. } => points.to_vec(),
            PlanarConstraint::CornerSetback { points, .. } => points.to_vec(),
            PlanarConstraint::Fix { point, .. } => vec![*point],
            PlanarConstraint::FixCircle { circle, .. } => vec![self.circle(*circle)?.center],
            PlanarConstraint::Ground { points } => points.iter().map(|point| point.id).collect(),
            PlanarConstraint::LineHorizontal { line } | PlanarConstraint::LineVertical { line } => {
                self.line(*line)?.endpoints.to_vec()
            }
            PlanarConstraint::ArcMidpoint { point, arc } => {
                let arc = self.arc(*arc)?;
                vec![*point, arc.center, arc.start, arc.end]
            }
            PlanarConstraint::Midpoint { point, line }
            | PlanarConstraint::PointOnLine { point, line }
            | PlanarConstraint::Offset { point, line, .. } => {
                let endpoints = self.line(*line)?.endpoints;
                vec![*point, endpoints[0], endpoints[1]]
            }
            PlanarConstraint::PointOnCircularCurve { point, curve } => {
                self.circular_frame(*curve)?;
                vec![*point]
            }
            PlanarConstraint::Concentric { curves } => curves
                .iter()
                .map(|curve| self.centered_curve_center(*curve))
                .collect::<Result<Vec<_>, _>>()?,
            PlanarConstraint::EqualRadius { curves }
            | PlanarConstraint::CircularTangent { curves, .. } => {
                for curve in curves {
                    self.circular_frame(*curve)?;
                }
                Vec::new()
            }
            PlanarConstraint::LineTangent { line, curve, .. } => {
                if let Ok(ellipse) = self.ellipse(*curve) {
                    let endpoints = self.line(*line)?.endpoints;
                    vec![endpoints[0], endpoints[1], ellipse.center()]
                } else {
                    self.circular_frame(*curve)?;
                    self.line(*line)?.endpoints.to_vec()
                }
            }
            PlanarConstraint::TangentDistance { line, curve, .. } => {
                self.circular_frame(*curve)?;
                self.line(*line)?.endpoints.to_vec()
            }
            PlanarConstraint::AxisRelation { axes, .. }
            | PlanarConstraint::AxisCollinear { axes } => {
                for axis in axes {
                    axis.columns(self)?;
                }
                Vec::new()
            }
            PlanarConstraint::OffsetSplineDistance { offset, .. } => {
                self.offset_spline(*offset)?;
                Vec::new()
            }
            PlanarConstraint::CircleOffset { source, offset, .. } => {
                self.circle(*source)?;
                self.circle(*offset)?;
                Vec::new()
            }
            PlanarConstraint::EllipseRadius { ellipse, .. }
            | PlanarConstraint::EllipseMinorRadius { ellipse, .. }
            | PlanarConstraint::EllipseAxisAlignment { ellipse, .. } => {
                self.ellipse(*ellipse)?;
                Vec::new()
            }
            PlanarConstraint::ArcLength { arc, .. } | PlanarConstraint::ArcSweep { arc, .. } => {
                let arc = self.arc(*arc)?;
                vec![arc.center, arc.start, arc.end]
            }
            PlanarConstraint::Radius { curve, .. } | PlanarConstraint::Diameter { curve, .. } => {
                self.circular_frame(*curve)?;
                Vec::new()
            }
            PlanarConstraint::ThreePointAngle { vertex, points, .. } => {
                vec![*vertex, points[0], *vertex, points[1]]
            }
            PlanarConstraint::LineAngle { line, .. } => self.line(*line)?.endpoints.to_vec(),
            PlanarConstraint::Angle {
                lines, supplement, ..
            } => self.angle_points(*lines, *supplement)?.to_vec(),
            PlanarConstraint::Lines { lines, .. } => {
                let first = self.line(lines[0])?.endpoints;
                let second = self.line(lines[1])?.endpoints;
                [first, second].concat()
            }
            PlanarConstraint::Symmetric { elements, axis } => {
                self.symmetric_points(*elements, *axis)?
            }
            PlanarConstraint::Smooth { curves } => super::smooth::smooth_points(self, *curves)?,
        })
    }
    fn symmetric_points(
        &self,
        elements: [SketchEntityId; 2],
        axis: SketchEntityId,
    ) -> Result<Vec<SketchEntityId>, SketchError> {
        let axis_ends = self.line(axis)?.endpoints;
        let [a, b] = elements;
        if self.point(a).is_ok() && self.point(b).is_ok() {
            return Ok(vec![a, b, axis_ends[0], axis_ends[1]]);
        }
        if let (Ok(c1), Ok(c2)) = (self.circular_frame(a), self.circular_frame(b)) {
            return Ok(vec![c1.center, c2.center, axis_ends[0], axis_ends[1]]);
        }
        if let (Ok(l1), Ok(l2)) = (self.line(a), self.line(b)) {
            return Ok(vec![
                l1.endpoints[0],
                l1.endpoints[1],
                l2.endpoints[0],
                l2.endpoints[1],
                axis_ends[0],
                axis_ends[1],
            ]);
        }
        if self.point(a).is_ok()
            && let Ok(line) = self.line(b)
        {
            return Ok(vec![
                a,
                line.endpoints[0],
                line.endpoints[1],
                axis_ends[0],
                axis_ends[1],
            ]);
        }
        if self.point(b).is_ok()
            && let Ok(line) = self.line(a)
        {
            return Ok(vec![
                b,
                line.endpoints[0],
                line.endpoints[1],
                axis_ends[0],
                axis_ends[1],
            ]);
        }
        Err(SketchError::Definition(format!(
            "symmetric elements {elements:?} about axis {axis:?}: expected two points, two lines, two circular curves, or a point and a line"
        )))
    }
}
