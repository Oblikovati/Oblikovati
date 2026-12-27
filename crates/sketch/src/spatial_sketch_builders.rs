// SPDX-License-Identifier: GPL-2.0-only
//! Convenience constructors for `SpatialSketch` with progressive geometry sets.
use super::{
    SpatialSketch, SpatialSketchArc, SpatialSketchAxisConstraint, SpatialSketchCoincident,
    SpatialSketchControlVertexSpline, SpatialSketchHelix, SpatialSketchLengthAnnotation,
    SpatialSketchLine, SpatialSketchPoint, SpatialSketchRadiusAnnotation,
};
use crate::{document_sketch::DocumentSketchId, sketch::SketchEntityId};

impl SpatialSketch {
    /// Validate a sketch including arcs, center-point flags, helices, constraints, and visibility.
    #[allow(clippy::too_many_arguments)]
    pub fn with_complete_geometry(
        id: DocumentSketchId,
        name: Option<String>,
        points: Vec<SpatialSketchPoint>,
        lines: Vec<SpatialSketchLine>,
        arcs: Vec<SpatialSketchArc>,
        center_points: Vec<SketchEntityId>,
        helices: Vec<SpatialSketchHelix>,
        constraints: Vec<SpatialSketchCoincident>,
        length_annotations: Vec<SpatialSketchLengthAnnotation>,
        visible: bool,
    ) -> Result<Self, String> {
        let mut core =
            super::edit_helpers::SpatialSketchCoreInput::minimal(id, name, points, lines, visible);
        (core.arcs, core.center_points, core.helices) = (arcs, center_points, helices);
        (core.constraints, core.length_annotations) = (constraints, length_annotations);
        Self::build_validated(core)
    }

    /// Validate a sketch including bend radius annotations and axis-alignment constraints.
    #[allow(clippy::too_many_arguments)]
    pub fn with_all_geometry(
        id: DocumentSketchId,
        name: Option<String>,
        points: Vec<SpatialSketchPoint>,
        lines: Vec<SpatialSketchLine>,
        arcs: Vec<SpatialSketchArc>,
        center_points: Vec<SketchEntityId>,
        helices: Vec<SpatialSketchHelix>,
        constraints: Vec<SpatialSketchCoincident>,
        axis_constraints: Vec<SpatialSketchAxisConstraint>,
        length_annotations: Vec<SpatialSketchLengthAnnotation>,
        radius_annotations: Vec<SpatialSketchRadiusAnnotation>,
        visible: bool,
    ) -> Result<Self, String> {
        let mut core =
            super::edit_helpers::SpatialSketchCoreInput::minimal(id, name, points, lines, visible);
        (
            core.arcs,
            core.center_points,
            core.helices,
            core.constraints,
        ) = (arcs, center_points, helices, constraints);
        (
            core.axis_constraints,
            core.length_annotations,
            core.radius_annotations,
        ) = (axis_constraints, length_annotations, radius_annotations);
        Self::build_validated(core)
    }

    /// Validate a sketch including splines, arcs, bends, helices, and constraints.
    ///
    /// # Example
    /// ```no_run
    /// let s = oblikovati_sketch::Sketch3D::with_complete_spatial_geometry(oblikovati_sketch::DocumentSketchId(1), None, vec![], vec![], vec![], vec![], vec![], vec![], vec![], vec![], vec![], vec![], true).unwrap(); assert!(s.points().is_empty());
    /// ```
    #[allow(clippy::too_many_arguments)]
    pub fn with_complete_spatial_geometry(
        id: DocumentSketchId,
        name: Option<String>,
        points: Vec<SpatialSketchPoint>,
        lines: Vec<SpatialSketchLine>,
        arcs: Vec<SpatialSketchArc>,
        splines: Vec<SpatialSketchControlVertexSpline>,
        center_points: Vec<SketchEntityId>,
        helices: Vec<SpatialSketchHelix>,
        coincident: Vec<SpatialSketchCoincident>,
        axes: Vec<SpatialSketchAxisConstraint>,
        lengths: Vec<SpatialSketchLengthAnnotation>,
        radii: Vec<SpatialSketchRadiusAnnotation>,
        visible: bool,
    ) -> Result<Self, String> {
        let geom = (points, lines, arcs, splines, center_points, helices);
        let rules = (coincident, axes, lengths, radii);
        Self::build_spatial_parts(id, name, geom, rules, visible)
    }

    fn build_spatial_parts(
        id: DocumentSketchId,
        name: Option<String>,
        geom: SpatialGeomBundle,
        rules: SpatialRulesBundle,
        visible: bool,
    ) -> Result<Self, String> {
        let mut input = core_input_with_geom(id, name, geom, visible);
        let (constraints, axis_constraints, length_annotations, radius_annotations) = rules;
        input.constraints = constraints;
        input.axis_constraints = axis_constraints;
        input.length_annotations = length_annotations;
        input.radius_annotations = radius_annotations;
        Self::build_validated(input)
    }

    /// Replace points and perpendicular constraints while preserving all other sketch geometry.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: oblikovati_sketch::Sketch3D) { let _ = s.with_points_and_perpendicular_constraints(vec![], vec![]); }
    /// ```
    pub fn with_points_and_perpendicular_constraints(
        mut self,
        points: Vec<SpatialSketchPoint>,
        perpendicular_constraints: Vec<super::SpatialSketchPerpendicularConstraint>,
    ) -> Result<Self, String> {
        self.points = points;
        self.extra_constraints.perpendicular_constraints = perpendicular_constraints;
        self.rebuild_core_validated()
    }
}

type SpatialGeomBundle = (
    Vec<SpatialSketchPoint>,
    Vec<SpatialSketchLine>,
    Vec<SpatialSketchArc>,
    Vec<SpatialSketchControlVertexSpline>,
    Vec<SketchEntityId>,
    Vec<SpatialSketchHelix>,
);

type SpatialRulesBundle = (
    Vec<SpatialSketchCoincident>,
    Vec<SpatialSketchAxisConstraint>,
    Vec<SpatialSketchLengthAnnotation>,
    Vec<SpatialSketchRadiusAnnotation>,
);

fn core_input_with_geom(
    id: DocumentSketchId,
    name: Option<String>,
    geom: SpatialGeomBundle,
    visible: bool,
) -> super::edit_helpers::SpatialSketchCoreInput {
    let (points, lines, arcs, splines, center_points, helices) = geom;
    super::edit_helpers::SpatialSketchCoreInput {
        id,
        name,
        points,
        lines,
        arcs,
        splines,
        center_points,
        helices,
        visible,
        ..Default::default()
    }
}
