// SPDX-License-Identifier: GPL-2.0-only
//! Public `u64`-keyed dimension inspection/reference and spline/ellipse helpers on [`Sketch2D`].

use super::{
    PlanarConstraint, Sketch2D, SketchConstraintId, SketchEllipse2D, SketchEntityId, SketchError,
    SketchSpline2D, SketchSplineKind,
};

impl Sketch2D {
    /// Mark or clear a dimensional constraint (`constraint_id`) as a read-only reference dimension.
    ///
    /// # Example
    /// ```no_run
    /// let mut s = oblikovati_sketch::Sketch2D::default(); let _ = s.set_dimension_reference_raw(1, true);
    /// ```
    pub fn set_dimension_reference_raw(
        &mut self,
        constraint_id: u64,
        reference: bool,
    ) -> Result<(), SketchError> {
        self.set_dimension_reference(SketchConstraintId(constraint_id), reference)
    }

    /// Return whether dimensional constraint `constraint_id` is a read-only reference dimension.
    ///
    /// # Example
    /// ```no_run
    /// let s = oblikovati_sketch::Sketch2D::default(); assert!(!s.dimension_is_reference_raw(1));
    /// ```
    pub fn dimension_is_reference_raw(&self, constraint_id: u64) -> bool {
        self.dimension_is_reference(SketchConstraintId(constraint_id))
            .unwrap_or(false)
    }

    /// Add an interpolation spline through `points`.
    ///
    /// # Example
    /// ```no_run
    /// let mut s = oblikovati_sketch::Sketch2D::default(); let _ = s.add_interpolation_spline(10, vec![], false);
    /// ```
    pub fn add_interpolation_spline(
        &mut self,
        id: u64,
        points: Vec<SketchEntityId>,
        closed: bool,
    ) -> Result<(), SketchError> {
        let kind = SketchSplineKind::Fit {
            method: oblikovati_api::types::SPLINE_FIT_SMOOTH,
        };
        self.add_spline(SketchSpline2D::new(
            SketchEntityId(id),
            points,
            closed,
            kind,
        )?)
    }

    /// Add a 2D ellipse centered on `center` with major `axis` and `[major_cm, minor_cm]` radii.
    ///
    /// # Example
    /// ```no_run
    /// let mut s = oblikovati_sketch::Sketch2D::default(); let _ = s.add_ellipse_raw(2, oblikovati_sketch::SketchEntityId(1), [1.0, 0.0], [2.0, 1.0]);
    /// ```
    pub fn add_ellipse_raw(
        &mut self,
        id: u64,
        center: SketchEntityId,
        axis: [f64; 2],
        radii: [f64; 2],
    ) -> Result<(), SketchError> {
        self.add_ellipse(SketchEllipse2D::new(
            SketchEntityId(id),
            center,
            axis,
            radii,
        )?)
    }
}

pub(super) fn dimension_relation_kind(relation: &PlanarConstraint) -> &'static str {
    match relation {
        PlanarConstraint::Radius { .. } => "radius",
        PlanarConstraint::Diameter { .. } => "diameter",
        PlanarConstraint::Angle { .. }
        | PlanarConstraint::LineAngle { .. }
        | PlanarConstraint::PointAngle { .. }
        | PlanarConstraint::ThreePointAngle { .. } => "angle",
        PlanarConstraint::ArcLength { .. } => "arcLength",
        PlanarConstraint::ArcSweep { .. } => "arcSweep",
        _ => "distance",
    }
}
