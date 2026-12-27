// SPDX-License-Identifier: GPL-2.0-only
//! The dimensions of a sketch as rows of the API contract (#4308).

use super::{DistanceMeasure, PlanarConstraint, Sketch2D, SketchError};
use oblikovati_api::{types::*, wire::DimensionInfo};

impl Sketch2D {
    /// Each dimension with its kind, value, and text position. `source` gives the name and the
    /// expression of a parameter.
    ///
    /// # Example
    /// ```
    /// let sketch = oblikovati_sketch::Sketch2D::default();
    /// assert!(sketch.dimension_rows(|_| None).unwrap().is_empty());
    /// ```
    pub fn dimension_rows(
        &self,
        source: impl Fn(u64) -> Option<(String, String)>,
    ) -> Result<Vec<DimensionInfo>, SketchError> {
        self.dimensional_constraints()
            .enumerate()
            .map(|(index, (constraint, parameter))| {
                self.build_dimension_row(index, constraint, parameter, &source)
            })
            .collect()
    }

    fn build_dimension_row(
        &self,
        index: usize,
        constraint: &super::SketchConstraint,
        parameter: u64,
        source: &impl Fn(u64) -> Option<(String, String)>,
    ) -> Result<DimensionInfo, SketchError> {
        let (name, expression) = resolve_dimension_param(constraint.id, parameter, source)?;
        let (kind, orientation, linear_diameter) = shape(&constraint.relation);
        let text_point = self.dimension_text_point(constraint.id)?;
        let value = self.measure_dimension(constraint.id)?.value;
        let driven = self.dimension_is_reference(constraint.id)?;
        Ok(pack_dimension_info(
            (index, kind, orientation, linear_diameter),
            (name, expression),
            (value, driven, text_point),
        ))
    }
}

fn resolve_dimension_param(
    id: super::SketchConstraintId,
    parameter: u64,
    source: &impl Fn(u64) -> Option<(String, String)>,
) -> Result<(String, String), SketchError> {
    source(parameter).ok_or_else(|| {
        SketchError::Definition(format!(
            "sketch dimension {id:?} parameter {parameter}: expected a parameter of the document"
        ))
    })
}

type DimShape = (usize, DimensionConstraintKind, &'static str, bool);
type DimMeasured = (f64, bool, Option<[f64; 2]>);

fn pack_dimension_info(
    (index, kind, orientation, linear_diameter): DimShape,
    (name, expression): (String, String),
    (value, driven, text_point): DimMeasured,
) -> DimensionInfo {
    DimensionInfo {
        index: index as i64,
        kind: kind.0.into_owned(),
        name,
        expression,
        value,
        driven,
        orientation: orientation.into(),
        text_point: text_point.map(|at| at.to_vec()),
        linear_diameter,
    }
}

/// The contract kind, the orientation of a distance, and the linear-diameter mark.
fn shape(relation: &PlanarConstraint) -> (DimensionConstraintKind, &'static str, bool) {
    use PlanarConstraint as C;
    match relation {
        C::Distance { measure, .. } => (DIM_CONSTRAINT_DISTANCE, orientation(*measure), false),
        C::Offset {
            linear_diameter, ..
        } => (DIM_CONSTRAINT_OFFSET, "", *linear_diameter),
        C::TangentDistance { options, .. } => {
            (DIM_CONSTRAINT_TANGENT_DISTANCE, "", options.linear_diameter)
        }
        other => (simple_dimension_kind(other), "", false),
    }
}

fn simple_dimension_kind(relation: &PlanarConstraint) -> DimensionConstraintKind {
    use PlanarConstraint as C;
    match relation {
        C::CornerSetback { .. } => DIM_CONSTRAINT_DISTANCE,
        C::EllipseRadius { .. } => DIM_CONSTRAINT_ELLIPSE_RADIUS,
        C::EllipseMinorRadius { .. } => DIM_CONSTRAINT_ELLIPSE_MINOR_RADIUS,
        C::Radius { .. } => DIM_CONSTRAINT_RADIUS,
        C::Diameter { .. } => DIM_CONSTRAINT_DIAMETER,
        C::ArcLength { .. } => DIM_CONSTRAINT_ARC_LENGTH,
        C::OffsetSplineDistance { .. } => DIM_CONSTRAINT_OFFSET_SPLINE,
        C::CircleOffset { .. } => DIM_CONSTRAINT_OFFSET,
        C::ThreePointAngle { .. } => DIM_CONSTRAINT_THREE_POINT_ANGLE,
        // The contract has no own kind for the direction of a line or the sweep of an arc.
        C::Angle { .. } | C::LineAngle { .. } | C::PointAngle { .. } | C::ArcSweep { .. } => {
            DIM_CONSTRAINT_ANGLE
        }
        _ => DIM_CONSTRAINT_UNKNOWN,
    }
}

fn orientation(measure: DistanceMeasure) -> &'static str {
    match measure {
        DistanceMeasure::Aligned => "",
        DistanceMeasure::Horizontal => "horizontal",
        DistanceMeasure::Vertical => "vertical",
    }
}
