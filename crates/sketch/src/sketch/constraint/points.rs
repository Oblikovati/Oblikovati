// SPDX-License-Identifier: GPL-2.0-only
//! Point extraction and operand validation for authored planar constraints.

use super::{PlanarConstraint, Sketch2D, SketchEntityId, SketchError};

impl Sketch2D {
    pub(crate) fn constraint_points(
        &self,
        relation: &PlanarConstraint,
    ) -> Result<Vec<SketchEntityId>, SketchError> {
        if let Some(pts) = self.point_or_line_points(relation)? {
            return Ok(pts);
        }
        if let Some(pts) = self.circular_or_empty_points(relation)? {
            return Ok(pts);
        }
        self.compound_constraint_points(relation)
    }

    fn point_or_line_points(
        &self,
        relation: &PlanarConstraint,
    ) -> Result<Option<Vec<SketchEntityId>>, SketchError> {
        if let Some(pts) = self.point_only_points(relation)? {
            return Ok(Some(pts));
        }
        self.line_only_points(relation)
    }

    fn point_only_points(
        &self,
        relation: &PlanarConstraint,
    ) -> Result<Option<Vec<SketchEntityId>>, SketchError> {
        use PlanarConstraint as C;
        Ok(Some(match relation {
            C::Coincident { points }
            | C::Horizontal { points }
            | C::Vertical { points }
            | C::Distance { points, .. }
            | C::PointAngle { points, .. } => points.to_vec(),
            C::CornerSetback { points, .. } => points.to_vec(),
            C::Fix { point, .. } => vec![*point],
            C::FixCircle { circle, .. } => vec![self.circle(*circle)?.center],
            C::Ground { points } => points.iter().map(|point| point.id).collect(),
            _ => return Ok(None),
        }))
    }

    fn line_only_points(
        &self,
        relation: &PlanarConstraint,
    ) -> Result<Option<Vec<SketchEntityId>>, SketchError> {
        use PlanarConstraint as C;
        Ok(Some(match relation {
            C::LineHorizontal { line } | C::LineVertical { line } | C::LineAngle { line, .. } => {
                self.line(*line)?.endpoints.to_vec()
            }
            C::Midpoint { point, line }
            | C::PointOnLine { point, line }
            | C::Offset { point, line, .. } => self.point_and_line_ends(*point, *line)?,
            C::EqualOffset {
                reference, pair, ..
            } => self.equal_offset_points([*reference, *pair])?,
            _ => return Ok(None),
        }))
    }

    fn point_and_line_ends(
        &self,
        point: SketchEntityId,
        line: SketchEntityId,
    ) -> Result<Vec<SketchEntityId>, SketchError> {
        let [a, b] = self.line(line)?.endpoints;
        Ok(vec![point, a, b])
    }

    fn circular_or_empty_points(
        &self,
        relation: &PlanarConstraint,
    ) -> Result<Option<Vec<SketchEntityId>>, SketchError> {
        if let Some(pts) = self.circular_points(relation)? {
            return Ok(Some(pts));
        }
        if self.validate_circular_or_axis(relation)? || self.validate_offset_or_ellipse(relation)? {
            return Ok(Some(Vec::new()));
        }
        Ok(None)
    }

    fn circular_points(
        &self,
        relation: &PlanarConstraint,
    ) -> Result<Option<Vec<SketchEntityId>>, SketchError> {
        use PlanarConstraint as C;
        Ok(Some(match relation {
            C::ArcMidpoint { point, arc } => self.arc_points(Some(*point), *arc)?,
            C::ArcLength { arc, .. } | C::ArcSweep { arc, .. } => self.arc_points(None, *arc)?,
            C::PointOnCircularCurve { point, curve } => {
                self.circular_frame(*curve)?;
                vec![*point]
            }
            C::Concentric { curves } => curves
                .iter()
                .map(|c| self.centered_curve_center(*c))
                .collect::<Result<Vec<_>, _>>()?,
            _ => return Ok(None),
        }))
    }

    fn arc_points(
        &self,
        extra: Option<SketchEntityId>,
        arc: SketchEntityId,
    ) -> Result<Vec<SketchEntityId>, SketchError> {
        let a = self.arc(arc)?;
        Ok(extra
            .into_iter()
            .chain([a.center, a.start, a.end])
            .collect())
    }

    fn validate_circular_or_axis(&self, relation: &PlanarConstraint) -> Result<bool, SketchError> {
        use PlanarConstraint as C;
        match relation {
            C::EqualRadius { curves } | C::CircularTangent { curves, .. } => {
                for curve in curves {
                    self.circular_frame(*curve)?;
                }
            }
            C::AxisRelation { axes, .. } | C::AxisCollinear { axes } => {
                for axis in axes {
                    axis.columns(self)?;
                }
            }
            C::Radius { curve, .. } | C::Diameter { curve, .. } => {
                self.circular_frame(*curve)?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn validate_offset_or_ellipse(&self, relation: &PlanarConstraint) -> Result<bool, SketchError> {
        use PlanarConstraint as C;
        match relation {
            C::OffsetSplineDistance { offset, .. } => {
                self.offset_spline(*offset)?;
            }
            C::CircleOffset { source, offset, .. } => {
                self.circle(*source)?;
                self.circle(*offset)?;
            }
            C::EllipseRadius { ellipse, .. }
            | C::EllipseMinorRadius { ellipse, .. }
            | C::EllipseAxisAlignment { ellipse, .. } => {
                self.ellipse(*ellipse)?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn compound_constraint_points(
        &self,
        relation: &PlanarConstraint,
    ) -> Result<Vec<SketchEntityId>, SketchError> {
        use PlanarConstraint as C;
        match relation {
            C::LineTangent { line, curve, .. } => self.line_tangent_points(*line, *curve),
            C::TangentDistance { line, curve, .. } => self.tangent_distance_points(*line, *curve),
            C::ThreePointAngle { vertex, points, .. } => {
                Ok(vec![*vertex, points[0], *vertex, points[1]])
            }
            C::Angle {
                lines, supplement, ..
            } => self.angle_points(*lines, *supplement).map(Into::into),
            C::Lines { lines, .. } => self.two_line_points(*lines),
            C::Symmetric { elements, axis } => self.symmetric_points(*elements, *axis),
            C::Smooth { curves } => super::super::smooth::smooth_points(self, *curves),
            _ => unreachable!("all PlanarConstraint variants handled"),
        }
    }

    fn tangent_distance_points(
        &self,
        line: SketchEntityId,
        curve: SketchEntityId,
    ) -> Result<Vec<SketchEntityId>, SketchError> {
        self.circular_frame(curve)?;
        Ok(self.line(line)?.endpoints.to_vec())
    }

    fn two_line_points(
        &self,
        lines: [SketchEntityId; 2],
    ) -> Result<Vec<SketchEntityId>, SketchError> {
        Ok([
            self.line(lines[0])?.endpoints,
            self.line(lines[1])?.endpoints,
        ]
        .concat())
    }

    fn line_tangent_points(
        &self,
        line: SketchEntityId,
        curve: SketchEntityId,
    ) -> Result<Vec<SketchEntityId>, SketchError> {
        if let Ok(ellipse) = self.ellipse(curve) {
            let [a, b] = self.line(line)?.endpoints;
            return Ok(vec![a, b, ellipse.center()]);
        }
        self.circular_frame(curve)?;
        Ok(self.line(line)?.endpoints.to_vec())
    }

    fn symmetric_points(
        &self,
        elements: [SketchEntityId; 2],
        axis: SketchEntityId,
    ) -> Result<Vec<SketchEntityId>, SketchError> {
        let axis_ends = self.line(axis)?.endpoints;
        if let Some(pts) = self.symmetric_pair_points(elements, axis_ends) {
            return Ok(pts);
        }
        if let Some(pts) = self.symmetric_point_line_points(elements, axis_ends) {
            return Ok(pts);
        }
        Err(SketchError::Definition(format!(
            "symmetric elements {elements:?} about axis {axis:?}: expected two points, two lines, two circular curves, or a point and a line"
        )))
    }

    fn symmetric_pair_points(
        &self,
        [a, b]: [SketchEntityId; 2],
        [ax0, ax1]: [SketchEntityId; 2],
    ) -> Option<Vec<SketchEntityId>> {
        if self.point(a).is_ok() && self.point(b).is_ok() {
            return Some(vec![a, b, ax0, ax1]);
        }
        if let (Ok(c1), Ok(c2)) = (self.circular_frame(a), self.circular_frame(b)) {
            return Some(vec![c1.center, c2.center, ax0, ax1]);
        }
        if let (Ok(l1), Ok(l2)) = (self.line(a), self.line(b)) {
            let ([p0, p1], [q0, q1]) = (l1.endpoints, l2.endpoints);
            return Some(vec![p0, p1, q0, q1, ax0, ax1]);
        }
        None
    }

    fn symmetric_point_line_points(
        &self,
        [a, b]: [SketchEntityId; 2],
        [ax0, ax1]: [SketchEntityId; 2],
    ) -> Option<Vec<SketchEntityId>> {
        let (pt, line) = if self.point(a).is_ok() && self.line(b).is_ok() {
            (a, self.line(b).ok()?)
        } else if self.point(b).is_ok() && self.line(a).is_ok() {
            (b, self.line(a).ok()?)
        } else {
            return None;
        };
        let [l0, l1] = line.endpoints;
        Some(vec![pt, l0, l1, ax0, ax1])
    }
}
