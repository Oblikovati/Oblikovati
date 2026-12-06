// SPDX-License-Identifier: GPL-2.0-only
//! Compact inherent constraint and spline authoring helpers on `Sketch2D`.

use super::{
    DistanceMeasure, PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId, SketchError,
    SketchSpline2D, SketchSplineKind,
};

impl Sketch2D {
    /// Add a fixed-point constraint by numeric ID.
    pub fn add_fix_constraint(
        &mut self,
        id: u64,
        point: SketchEntityId,
        position: [f64; 2],
    ) -> Result<(), SketchError> {
        self.add_constraint(
            SketchConstraintId(id),
            PlanarConstraint::Fix { point, position },
        )
    }

    /// Add a horizontal alignment constraint between two points.
    pub fn add_horizontal_constraint(
        &mut self,
        id: u64,
        points: [SketchEntityId; 2],
    ) -> Result<(), SketchError> {
        self.add_constraint(
            SketchConstraintId(id),
            PlanarConstraint::Horizontal { points },
        )
    }

    /// Add a vertical alignment constraint between two points.
    pub fn add_vertical_constraint(
        &mut self,
        id: u64,
        points: [SketchEntityId; 2],
    ) -> Result<(), SketchError> {
        self.add_constraint(
            SketchConstraintId(id),
            PlanarConstraint::Vertical { points },
        )
    }

    /// Add a horizontal (`true`) or vertical (`false`) distance constraint driven by `parameter`.
    pub fn add_axis_distance_constraint(
        &mut self,
        id: u64,
        points: [SketchEntityId; 2],
        parameter: u64,
        horizontal: bool,
    ) -> Result<(), SketchError> {
        let measure = if horizontal {
            DistanceMeasure::Horizontal
        } else {
            DistanceMeasure::Vertical
        };
        self.add_constraint(
            SketchConstraintId(id),
            PlanarConstraint::Distance {
                points,
                parameter,
                measure,
            },
        )
    }

    /// Add a coincident constraint between two points.
    pub fn add_coincident_constraint(
        &mut self,
        id: u64,
        points: [SketchEntityId; 2],
    ) -> Result<(), SketchError> {
        self.add_constraint(
            SketchConstraintId(id),
            PlanarConstraint::Coincident { points },
        )
    }

    /// Add a radius constraint on `curve` driven by `parameter`.
    pub fn add_radius_constraint(
        &mut self,
        id: u64,
        curve: SketchEntityId,
        parameter: u64,
    ) -> Result<(), SketchError> {
        self.add_constraint(
            SketchConstraintId(id),
            PlanarConstraint::Radius { curve, parameter },
        )
    }

    /// Add a control-vertex spline through `points`.
    pub fn add_control_spline(
        &mut self,
        id: u64,
        points: Vec<SketchEntityId>,
        closed: bool,
    ) -> Result<(), SketchError> {
        self.add_spline(SketchSpline2D::new(
            SketchEntityId(id),
            points,
            closed,
            SketchSplineKind::Control,
        )?)
    }

    /// Rebind every distance constraint in this sketch to `parameter`.
    pub fn with_rebound_distance_parameter(&self, parameter: u64) -> Result<Self, SketchError> {
        let mut recipe = self.recipe();
        for constraint in &mut recipe.constraints {
            if let PlanarConstraint::Distance { parameter: p, .. } = &mut constraint.relation {
                *p = parameter;
            }
        }
        Self::from_recipe(&recipe)
    }
}
