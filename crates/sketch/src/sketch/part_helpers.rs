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

    /// List `(dim_index, constraint_id, parameter_id)` for driving dimensions touching `points`.
    ///
    /// # Example
    /// ```no_run
    /// let s = oblikovati_sketch::Sketch2D::default(); assert!(s.driving_dimensions_touching(&[]).is_empty());
    /// ```
    pub fn driving_dimensions_touching(&self, points: &[SketchEntityId]) -> Vec<(usize, u64, u64)> {
        self.dimensional_constraints()
            .enumerate()
            .filter(|(_, (c, _))| !self.dimension_is_reference(c.id).unwrap_or(false))
            .filter(|(_, (c, _))| self.relation_touches_points(&c.relation, points))
            .map(|(idx, (c, pid))| (idx, c.id.0, pid))
            .collect()
    }

    /// List `(geom_index, constraint_id, kind, entity_ids)` for owned geometric constraints touching `points`.
    ///
    /// # Example
    /// ```no_run
    /// let s = oblikovati_sketch::Sketch2D::default(); assert!(s.geometric_constraints_touching(&[]).is_empty());
    /// ```
    pub fn geometric_constraints_touching(
        &self,
        points: &[SketchEntityId],
    ) -> Vec<(usize, u64, &'static str, Vec<u64>)> {
        self.geometric_constraints()
            .enumerate()
            .filter(|(_, c)| self.relation_touches_points(&c.relation, points))
            .map(|(idx, c)| {
                let ids = self
                    .constraint_points(&c.relation)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|id| id.0)
                    .collect();
                (idx, c.id.0, constraint_kind_label(&c.relation), ids)
            })
            .collect()
    }

    /// Measure one owned dimensional constraint by raw ID, returning `(value, dimension)`.
    ///
    /// # Example
    /// ```no_run
    /// let s = oblikovati_sketch::Sketch2D::default(); let _ = s.measure_dimension_raw(1);
    /// ```
    pub fn measure_dimension_raw(
        &self,
        constraint_id: u64,
    ) -> Result<(f64, crate::quantity::Dimension), SketchError> {
        let q = self.measure_dimension(SketchConstraintId(constraint_id))?;
        Ok((q.value, q.dimension))
    }

    /// Remove one owned geometric (`dimensional == false`) or dimensional constraint by raw ID.
    ///
    /// # Example
    /// ```no_run
    /// let mut s = oblikovati_sketch::Sketch2D::default(); let _ = s.remove_constraint_raw(1, false);
    /// ```
    pub fn remove_constraint_raw(
        &mut self,
        constraint_id: u64,
        dimensional: bool,
    ) -> Result<(), SketchError> {
        let id = SketchConstraintId(constraint_id);
        if dimensional {
            self.remove_dimensional_constraint(id).map(|_| ())
        } else {
            self.remove_geometric_constraint(id).map(|_| ())
        }
    }

    /// Clone this sketch with point coordinates updated from `source` while retaining all constraints.
    ///
    /// # Example
    /// ```no_run
    /// let s = oblikovati_sketch::Sketch2D::default(); let _ = s.with_point_positions_from(&s);
    /// ```
    pub fn with_point_positions_from(&self, source: &Self) -> Result<Self, SketchError> {
        let mut recipe = self.recipe();
        for pt in &mut recipe.points {
            if let Ok(updated) = source.point(pt.id) {
                pt.position = updated.position;
            }
        }
        Self::from_recipe(&recipe)
    }

    fn relation_touches_points(
        &self,
        relation: &PlanarConstraint,
        targets: &[SketchEntityId],
    ) -> bool {
        if let Ok(pts) = self.constraint_points(relation)
            && pts.iter().any(|p| targets.contains(p))
        {
            return true;
        }
        match *relation {
            PlanarConstraint::Radius { curve, .. } | PlanarConstraint::Diameter { curve, .. } => {
                self.circle(curve)
                    .is_ok_and(|c| targets.contains(&c.center))
                    || targets.contains(&curve)
            }
            _ => false,
        }
    }
}

fn constraint_kind_label(relation: &PlanarConstraint) -> &'static str {
    use PlanarConstraint as C;
    match relation {
        C::Coincident { .. } => "coincident",
        C::Horizontal { .. } | C::LineHorizontal { .. } => "horizontal",
        C::Vertical { .. } | C::LineVertical { .. } => "vertical",
        C::Fix { .. } | C::FixCircle { .. } => "fix",
        C::Ground { .. } => "ground",
        C::Midpoint { .. } | C::ArcMidpoint { .. } => "midpoint",
        C::PointOnLine { .. } => "pointOnLine",
        C::PointOnCircularCurve { .. } => "pointOnCircle",
        C::Concentric { .. } => "concentric",
        C::EqualRadius { .. } => "equalRadius",
        C::Symmetric { .. } => "symmetric",
        C::Smooth { .. } => "smooth",
        C::Lines { relation, .. } => line_relation_label(*relation),
        _ => "geometric",
    }
}

fn line_relation_label(relation: super::LineRelation) -> &'static str {
    match relation {
        super::LineRelation::Parallel => "parallel",
        super::LineRelation::Perpendicular => "perpendicular",
        super::LineRelation::Collinear => "collinear",
        super::LineRelation::EqualLength => "equal",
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
