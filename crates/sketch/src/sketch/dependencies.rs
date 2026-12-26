// SPDX-License-Identifier: GPL-2.0-only
use super::{PlanarConstraint, Sketch2D};
impl Sketch2D {
    /// Enumerate owned dimensional relations with their backing parameter IDs in authored order.
    /// Example: `sketch.dimensional_constraints().map(|(constraint, parameter)| (constraint.id, parameter))`.
    pub fn dimensional_constraints(&self) -> impl Iterator<Item = (&super::SketchConstraint, u64)> {
        self.constraints.iter().filter_map(|constraint| {
            dimension_parameter(&constraint.relation).map(|parameter| (constraint, parameter))
        })
    }
    /// Resolve an owned dimension's target identity and numeric category without measuring geometry.
    /// Example: `let (parameter, category) = sketch.dimension_source(dimension.id)?;`.
    pub fn dimension_source(
        &self,
        id: super::SketchConstraintId,
    ) -> Result<(u64, crate::quantity::Dimension), super::SketchError> {
        let (row, parameter) = self
            .dimensional_constraints()
            .find(|(row, _)| row.id == id)
            .ok_or_else(|| {
                super::SketchError::Definition(format!(
                    "sketch constraint {id:?}: expected an owned dimensional source"
                ))
            })?;
        let category = dimension_category(&row.relation);
        Ok((parameter, category))
    }
    /// True when another dimension measures the same geometry in the same way as dimension `id`.
    ///
    /// # Example
    /// ```
    /// assert!(!oblikovati_sketch::Sketch2D::default().has_equal_dimension(1));
    /// ```
    pub fn has_equal_dimension(&self, id: u64) -> bool {
        let mut rows = self.dimensional_constraints();
        let Some((own, _)) = rows.find(|(row, _)| row.id.0 == id) else {
            return false;
        };
        let own = measured_relation(&own.relation);
        self.dimensional_constraints()
            .any(|(row, _)| row.id.0 != id && measured_relation(&row.relation) == own)
    }
    /// Refuse a driving dimension whose parameter has a value that the dimension cannot have, such
    /// as a radius of zero. A parameter without a value is not a fault of the dimension.
    ///
    /// # Errors
    /// Names the dimension, its value, and the expected value.
    ///
    /// # Example
    /// ```
    /// use oblikovati_parameters::ParameterCollection;
    /// let units = oblikovati_foundation::UnitsOfMeasure::default();
    /// let parameters = ParameterCollection::<u64>::new(units);
    /// let sketch = oblikovati_sketch::Sketch2D::default();
    /// assert!(sketch.require_dimension_values(&parameters).is_ok());
    /// ```
    pub fn require_dimension_values(
        &self,
        parameters: &crate::parameter::ParameterCollection<u64>,
    ) -> Result<(), super::SketchError> {
        let has_value = |parameter| {
            let state = parameters.get(parameter);
            state.is_some_and(|state| state.current_value().is_some())
        };
        self.dimensional_constraints()
            .filter(|(row, parameter)| {
                !self.reference_dimensions.contains(&row.id) && has_value(*parameter)
            })
            .try_for_each(|(row, _)| super::compile::require_target(self, row, parameters))
    }
    /// Remove a dimensional relation while retaining its parameter for the document owner cascade.
    /// Example: `sketch.remove_dimensional_constraint(selected.id)?;` on an isolated candidate.
    pub fn remove_dimensional_constraint(
        &mut self,
        id: super::SketchConstraintId,
    ) -> Result<super::SketchConstraint, super::SketchError> {
        self.remove_authored_relation(id, true)
    }
    /// Inspect driving target IDs even when resolution fails; example: `sketch.parameter_dependencies()`.
    pub fn parameter_dependencies(&self) -> Vec<u64> {
        let mut dependencies = Vec::new();
        for (constraint, parameter) in self.dimensional_constraints() {
            if self.reference_dimensions.contains(&constraint.id) {
                continue;
            }
            if !dependencies.contains(&parameter) {
                dependencies.push(parameter);
            }
        }
        for term in self.pattern_offsets.iter().flat_map(|offset| &offset.terms) {
            if !dependencies.contains(&term.parameter) {
                dependencies.push(term.parameter);
            }
        }
        for parameter in self
            .rectangular_patterns
            .iter()
            .flat_map(|pattern| pattern.definition.spacing)
        {
            if !dependencies.contains(&parameter) {
                dependencies.push(parameter);
            }
        }
        dependencies
    }
}
pub(super) fn dimension_parameter(relation: &PlanarConstraint) -> Option<u64> {
    match *relation {
        PlanarConstraint::OffsetSplineDistance { parameter, .. }
        | PlanarConstraint::CircleOffset { parameter, .. }
        | PlanarConstraint::CornerSetback { parameter, .. }
        | PlanarConstraint::Distance { parameter, .. }
        | PlanarConstraint::Radius { parameter, .. }
        | PlanarConstraint::EllipseRadius { parameter, .. }
        | PlanarConstraint::EllipseMinorRadius { parameter, .. }
        | PlanarConstraint::Diameter { parameter, .. }
        | PlanarConstraint::Offset { parameter, .. }
        | PlanarConstraint::TangentDistance { parameter, .. }
        | PlanarConstraint::ArcLength { parameter, .. }
        | PlanarConstraint::ArcSweep { parameter, .. }
        | PlanarConstraint::Angle { parameter, .. }
        | PlanarConstraint::PointAngle { parameter, .. }
        | PlanarConstraint::LineAngle { parameter, .. }
        | PlanarConstraint::ThreePointAngle { parameter, .. } => Some(parameter),
        _ => None,
    }
}

/// The relation without its parameter, so that two dimensions of the same geometry are equal.
fn measured_relation(relation: &PlanarConstraint) -> PlanarConstraint {
    let mut measured = relation.clone();
    if let Some(parameter) = dimension_parameter_mut(&mut measured) {
        *parameter = 0;
    }
    measured
}

fn dimension_parameter_mut(relation: &mut PlanarConstraint) -> Option<&mut u64> {
    match relation {
        PlanarConstraint::OffsetSplineDistance { parameter, .. }
        | PlanarConstraint::CircleOffset { parameter, .. }
        | PlanarConstraint::CornerSetback { parameter, .. }
        | PlanarConstraint::Distance { parameter, .. }
        | PlanarConstraint::Radius { parameter, .. }
        | PlanarConstraint::EllipseRadius { parameter, .. }
        | PlanarConstraint::EllipseMinorRadius { parameter, .. }
        | PlanarConstraint::Diameter { parameter, .. }
        | PlanarConstraint::Offset { parameter, .. }
        | PlanarConstraint::TangentDistance { parameter, .. }
        | PlanarConstraint::ArcLength { parameter, .. }
        | PlanarConstraint::ArcSweep { parameter, .. }
        | PlanarConstraint::Angle { parameter, .. }
        | PlanarConstraint::PointAngle { parameter, .. }
        | PlanarConstraint::LineAngle { parameter, .. }
        | PlanarConstraint::ThreePointAngle { parameter, .. } => Some(parameter),
        _ => None,
    }
}

pub(super) fn dimension_category(relation: &PlanarConstraint) -> crate::quantity::Dimension {
    if matches!(
        relation,
        PlanarConstraint::Angle { .. }
            | PlanarConstraint::PointAngle { .. }
            | PlanarConstraint::LineAngle { .. }
            | PlanarConstraint::ArcSweep { .. }
            | PlanarConstraint::ThreePointAngle { .. }
    ) {
        return crate::quantity::Dimension::Angle;
    }
    crate::quantity::Dimension::Length
}
