// SPDX-License-Identifier: GPL-2.0-only
//! Compact inherent constraint and spline authoring helpers on `Sketch2D`.

use super::{
    DistanceMeasure, PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId, SketchError,
    SketchFrameAxis, SketchPlane, SketchSpline2D, SketchSplineKind,
};
use crate::document_sketch::{
    DocumentSketchId, DocumentSketches, SketchOrientationDefinition, SketchPointProjection,
};
use oblikovati_foundation::{WorkAxisReference, WorkPointReference};

impl Sketch2D {
    /// Add a fixed-point constraint by numeric ID.
    ///
    /// # Example
    /// ```no_run
    /// let mut s = oblikovati_sketch::Sketch2D::default(); let _ = s.add_fix_constraint(1, oblikovati_sketch::SketchEntityId(1), [0.0, 0.0]);
    /// ```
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
    ///
    /// # Example
    /// ```no_run
    /// let mut s = oblikovati_sketch::Sketch2D::default(); let _ = s.add_horizontal_constraint(1, [oblikovati_sketch::SketchEntityId(1), oblikovati_sketch::SketchEntityId(2)]);
    /// ```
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
    ///
    /// # Example
    /// ```no_run
    /// let mut s = oblikovati_sketch::Sketch2D::default(); let _ = s.add_vertical_constraint(1, [oblikovati_sketch::SketchEntityId(1), oblikovati_sketch::SketchEntityId(2)]);
    /// ```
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
    ///
    /// # Example
    /// ```no_run
    /// let mut s = oblikovati_sketch::Sketch2D::default(); let _ = s.add_axis_distance_constraint(1, [oblikovati_sketch::SketchEntityId(1), oblikovati_sketch::SketchEntityId(2)], 10, true);
    /// ```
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

    /// Add an aligned Euclidean distance constraint between two points driven by `parameter`.
    ///
    /// # Example
    /// ```no_run
    /// let mut s = oblikovati_sketch::Sketch2D::default(); let _ = s.add_aligned_distance_constraint(1, [oblikovati_sketch::SketchEntityId(1), oblikovati_sketch::SketchEntityId(2)], 10);
    /// ```
    pub fn add_aligned_distance_constraint(
        &mut self,
        id: u64,
        points: [SketchEntityId; 2],
        parameter: u64,
    ) -> Result<(), SketchError> {
        self.add_constraint(
            SketchConstraintId(id),
            PlanarConstraint::Distance {
                points,
                parameter,
                measure: DistanceMeasure::Aligned,
            },
        )
    }

    /// Add a coincident constraint between two points.
    ///
    /// # Example
    /// ```no_run
    /// let mut s = oblikovati_sketch::Sketch2D::default(); let _ = s.add_coincident_constraint(1, [oblikovati_sketch::SketchEntityId(1), oblikovati_sketch::SketchEntityId(2)]);
    /// ```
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
    ///
    /// # Example
    /// ```no_run
    /// let mut s = oblikovati_sketch::Sketch2D::default(); let _ = s.add_radius_constraint(1, oblikovati_sketch::SketchEntityId(10), 10);
    /// ```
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

    /// List `(constraint_id, kind, parameter_id)` tuples for all dimensional constraints.
    ///
    /// # Example
    /// ```no_run
    /// let s = oblikovati_sketch::Sketch2D::default(); assert!(s.dimension_parameters().is_empty());
    /// ```
    pub fn dimension_parameters(&self) -> Vec<(u64, &'static str, u64)> {
        self.constraints()
            .iter()
            .filter_map(|c| match c.relation {
                PlanarConstraint::Radius { parameter, .. } => Some((c.id.0, "radius", parameter)),
                PlanarConstraint::Distance { parameter, .. } => {
                    Some((c.id.0, "distance", parameter))
                }
                _ => None,
            })
            .collect()
    }

    /// List `(constraint_id, parameter_id)` pairs for all radius dimensions on this sketch.
    ///
    /// # Example
    /// ```no_run
    /// let s = oblikovati_sketch::Sketch2D::default(); assert!(s.radius_dimension_parameters().is_empty());
    /// ```
    pub fn radius_dimension_parameters(&self) -> Vec<(u64, u64)> {
        self.constraints()
            .iter()
            .filter_map(|c| match c.relation {
                PlanarConstraint::Radius { parameter, .. } => Some((c.id.0, parameter)),
                _ => None,
            })
            .collect()
    }

    /// Add a control-vertex spline through `points`.
    ///
    /// # Example
    /// ```no_run
    /// let mut s = oblikovati_sketch::Sketch2D::default(); let _ = s.add_control_spline(10, vec![oblikovati_sketch::SketchEntityId(1), oblikovati_sketch::SketchEntityId(2)], false);
    /// ```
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
    ///
    /// # Example
    /// ```no_run
    /// let s = oblikovati_sketch::Sketch2D::default(); let _ = s.with_rebound_distance_parameter(10);
    /// ```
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

impl SketchPlane {
    /// Align this plane's X (`y_axis = false`) or Y (`y_axis = true`) axis to `direction`.
    ///
    /// # Example
    /// ```no_run
    /// let p = oblikovati_sketch::SketchPlane::xy(); let _ = p.with_axis_orientation([1.0, 0.0, 0.0], false, false, None);
    /// ```
    pub fn with_axis_orientation(
        &self,
        direction: [f64; 3],
        y_axis: bool,
        reverse: bool,
        origin: Option<[f64; 3]>,
    ) -> Result<Self, SketchError> {
        let axis = if y_axis {
            SketchFrameAxis::Y
        } else {
            SketchFrameAxis::X
        };
        self.with_orientation(direction, axis, reverse, origin)
    }
}

impl DocumentSketches {
    /// Attach an associative X (`y_axis = false`) or Y (`y_axis = true`) orientation axis to `id`.
    ///
    /// # Example
    /// ```no_run
    /// let mut ds = oblikovati_sketch::DocumentSketches::default(); let _ = ds.set_axis_orientation(oblikovati_sketch::DocumentSketchId(1), oblikovati_foundation::WorkAxisReference::OriginX, false);
    /// ```
    pub fn set_axis_orientation(
        &mut self,
        id: DocumentSketchId,
        reference: WorkAxisReference,
        y_axis: bool,
    ) -> Result<(), SketchError> {
        let sketch_axis = if y_axis {
            SketchFrameAxis::Y
        } else {
            SketchFrameAxis::X
        };
        self.set_orientation(
            id,
            Some(SketchOrientationDefinition {
                reference,
                sketch_axis,
                reverse: false,
                origin: None,
            }),
        )
    }

    /// Attach an associative origin point projection on `id` anchored at `anchor`.
    ///
    /// # Example
    /// ```no_run
    /// let mut ds = oblikovati_sketch::DocumentSketches::default(); let _ = ds.set_origin_point_projection(oblikovati_sketch::DocumentSketchId(1), oblikovati_sketch::SketchEntityId(1));
    /// ```
    pub fn set_origin_point_projection(
        &mut self,
        id: DocumentSketchId,
        anchor: SketchEntityId,
    ) -> Result<(), SketchError> {
        self.set_point_projections(
            id,
            vec![SketchPointProjection {
                anchor,
                reference: WorkPointReference::Origin,
            }],
        )
    }
}
