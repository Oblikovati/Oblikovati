// SPDX-License-Identifier: GPL-2.0-only
mod points;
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
    /// The second pair keeps the distance of the first one. Each pair is a source and its offset.
    EqualOffset {
        reference: [SketchEntityId; 2],
        pair: [SketchEntityId; 2],
        /// The two offsets are on different sides of their sources.
        opposite: bool,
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
        match relation {
            PlanarConstraint::Ground { points } => {
                super::ground_constraint::validate_anchors(points)
            }
            PlanarConstraint::Fix { position, .. } => require_position(*position),
            PlanarConstraint::FixCircle { center, radius, .. } => {
                validate_fix_circle(*center, *radius)
            }
            _ => Ok(()),
        }
    }
}

fn validate_fix_circle(center: [f64; 2], radius: f64) -> Result<(), SketchError> {
    require_position(center)?;
    if !radius.is_finite() || radius <= 0.0 {
        return Err(SketchError::Definition(format!(
            "fixed circle radius {radius:?}: expected a finite positive value"
        )));
    }
    Ok(())
}
