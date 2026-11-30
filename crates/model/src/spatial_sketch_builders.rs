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
        Self::with_all_geometry(
            id,
            name,
            points,
            lines,
            arcs,
            center_points,
            helices,
            constraints,
            Vec::new(),
            length_annotations,
            Vec::new(),
            visible,
        )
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
        Self::with_complete_spatial_geometry(
            id,
            name,
            points,
            lines,
            arcs,
            Vec::new(),
            center_points,
            helices,
            constraints,
            axis_constraints,
            length_annotations,
            radius_annotations,
            visible,
        )
    }

    /// Validate a sketch including splines, arcs, bends, helices, and constraints.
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
        constraints: Vec<SpatialSketchCoincident>,
        axis_constraints: Vec<SpatialSketchAxisConstraint>,
        length_annotations: Vec<SpatialSketchLengthAnnotation>,
        radius_annotations: Vec<SpatialSketchRadiusAnnotation>,
        visible: bool,
    ) -> Result<Self, String> {
        Self::build_validated(
            id,
            name,
            points,
            lines,
            arcs,
            splines,
            center_points,
            helices,
            constraints,
            axis_constraints,
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            length_annotations,
            radius_annotations,
            visible,
        )
    }

    /// Replace points and perpendicular constraints while preserving all other sketch geometry.
    pub fn with_points_and_perpendicular_constraints(
        self,
        points: Vec<SpatialSketchPoint>,
        perpendicular_constraints: Vec<super::SpatialSketchPerpendicularConstraint>,
    ) -> Result<Self, String> {
        Self::build_validated(
            self.id,
            self.name,
            points,
            self.lines,
            self.arcs,
            self.splines,
            self.center_points,
            self.helices,
            self.constraints,
            self.axis_constraints,
            self.fix_constraints,
            self.colinear_constraints,
            self.equal_constraints,
            self.parallel_constraints,
            perpendicular_constraints,
            self.tangent_constraints,
            self.length_annotations,
            self.radius_annotations,
            self.visible,
        )
    }
}
