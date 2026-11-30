// SPDX-License-Identifier: GPL-2.0-only
//! Document-owned spatial sketch points, lines, arcs, bends, and helical curves.
#[path = "spatial_sketch_arc.rs"]
mod arc;
pub use arc::SpatialSketchArc;
#[path = "spatial_sketch_bend.rs"]
mod bend;
pub use bend::{ComputedBend, compute_corner_bend, infer_line_axis};
#[path = "spatial_sketch_constraints.rs"]
mod constraints;
pub use constraints::{
    SpatialAxis, SpatialSketchAxisConstraint, SpatialSketchCoincident,
    SpatialSketchColinearConstraint, SpatialSketchFixConstraint, SpatialSketchLengthAnnotation,
    SpatialSketchRadiusAnnotation, align_segment_colinear_to_line,
    project_point_onto_supporting_line,
};
#[path = "spatial_sketch_dimension.rs"]
mod dimension;
pub use dimension::{
    SpatialSketchDimension, SpatialSketchDimensionKind, connected_lines_shared_vertex,
    format_rounded_mm, included_angle_deg, parse_spatial_dimension_angle_deg,
    parse_spatial_dimension_length_mm, rotate_connected_endpoint_to_angle,
};
#[path = "spatial_sketch_equal.rs"]
mod equal;
pub use equal::{SpatialSketchEqualConstraint, resize_arc_to_radius, resize_segment_to_length};
#[path = "spatial_sketch_curve_on_face.rs"]
mod curve_on_face;
pub use curve_on_face::{
    SpatialSketchCurveOnFace, has_adjoining_duplicate_points, sample_curve_on_face,
};
#[path = "spatial_sketch_include.rs"]
mod include;
pub use include::SpatialSketchIncludedCurve;
#[path = "spatial_sketch_intersection.rs"]
mod intersection;
pub use intersection::{SpatialSketchIntersectionCurve, intersect_planar_face_with_plane};
#[path = "spatial_sketch_project_to_surface.rs"]
mod project_to_surface;
pub use project_to_surface::{
    SpatialProjectDirection, SpatialProjectFacePlane, SpatialProjectOutputMode,
    SpatialSketchProjectedCurve, project_point_onto_plane_along_vector, project_segment_onto_plane,
};
#[path = "spatial_sketch_on_face.rs"]
mod on_face;
pub use on_face::{SpatialSketchOnFaceConstraint, project_point_onto_plane};
#[path = "spatial_sketch_smooth.rs"]
mod smooth;
pub use smooth::{SpatialSketchSmoothConstraint, align_spline_cv_smooth_g2};
#[path = "spatial_sketch_parallel.rs"]
mod parallel;
pub use parallel::{
    SpatialSketchParallelConstraint, align_segment_parallel_to_axis, align_segment_parallel_to_line,
};
#[path = "spatial_sketch_perpendicular.rs"]
mod perpendicular;
pub use perpendicular::{
    SpatialSketchPerpendicularConstraint, align_segment_perpendicular_to_line,
};
#[path = "spatial_sketch_tangent.rs"]
mod tangent;
pub use tangent::{
    SpatialSketchTangentConstraint, align_line_tangent_to_spline_endpoint,
    align_spline_cv_tangent_to_line, spline_endpoint_tangent,
};
#[path = "spatial_sketch_helix.rs"]
mod helix;
pub use helix::{HelixFrame, SpatialSketchHelix};
#[path = "spatial_sketch_spline.rs"]
mod spline;
pub use spline::SpatialSketchControlVertexSpline;
#[path = "spatial_sketch_extend.rs"]
mod extend;
pub use extend::{SpatialLineExtendOutcome, plan_line_extend, ray_segment_intersection_3d};
#[path = "spatial_sketch_mirror.rs"]
mod mirror;
pub use mirror::{SpatialMirrorPlane, mirror_point_across_plane};
#[path = "spatial_sketch_split.rs"]
mod split;
pub use split::{
    SpatialLineSplitOutcome, SpatialSplitPlane, plan_line_split, plan_line_split_with_planes,
    segment_plane_intersection_3d,
};
#[path = "spatial_sketch_trim.rs"]
mod trim;
pub use trim::{SpatialLineTrimOutcome, plan_line_trim, segment_segment_intersection_3d};
#[path = "spatial_sketch_transform.rs"]
mod transform;
pub use transform::{SpatialTransformFrame, SpatialTransformSpec, transform_point_3d};
#[path = "spatial_sketch_validate.rs"]
mod validate;

use crate::{document_sketch::DocumentSketchId, sketch::SketchEntityId};

fn default_visible() -> bool {
    true
}
fn is_true(value: &bool) -> bool {
    *value
}
fn is_false(value: &bool) -> bool {
    !*value
}

/// A spatial point in the document's working length unit.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchPoint {
    pub id: SketchEntityId,
    pub position: [f64; 3],
}

/// A spatial line references two points in the same sketch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchLine {
    pub id: SketchEntityId,
    pub endpoints: [SketchEntityId; 2],
    #[serde(default, skip_serializing_if = "is_false")]
    pub construction: bool,
}

/// Validated spatial point, line, arc, spline, bend annotation, and helical curve geometry for one document sketch.
#[derive(Clone, Debug, PartialEq)]
pub struct SpatialSketch {
    id: DocumentSketchId,
    name: Option<String>,
    points: Vec<SpatialSketchPoint>,
    lines: Vec<SpatialSketchLine>,
    arcs: Vec<SpatialSketchArc>,
    splines: Vec<SpatialSketchControlVertexSpline>,
    curves_on_face: Vec<SpatialSketchCurveOnFace>,
    included_curves: Vec<SpatialSketchIncludedCurve>,
    intersection_curves: Vec<SpatialSketchIntersectionCurve>,
    projected_curves: Vec<SpatialSketchProjectedCurve>,
    center_points: Vec<SketchEntityId>,
    helices: Vec<SpatialSketchHelix>,
    constraints: Vec<SpatialSketchCoincident>,
    axis_constraints: Vec<SpatialSketchAxisConstraint>,
    fix_constraints: Vec<SpatialSketchFixConstraint>,
    colinear_constraints: Vec<SpatialSketchColinearConstraint>,
    equal_constraints: Vec<SpatialSketchEqualConstraint>,
    parallel_constraints: Vec<SpatialSketchParallelConstraint>,
    perpendicular_constraints: Vec<SpatialSketchPerpendicularConstraint>,
    tangent_constraints: Vec<SpatialSketchTangentConstraint>,
    on_face_constraints: Vec<SpatialSketchOnFaceConstraint>,
    smooth_constraints: Vec<SpatialSketchSmoothConstraint>,
    length_annotations: Vec<SpatialSketchLengthAnnotation>,
    radius_annotations: Vec<SpatialSketchRadiusAnnotation>,
    dimensions: Vec<SpatialSketchDimension>,
    visible: bool,
}

/// Serialized spatial geometry, validated when restored into a document.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchRecipe {
    pub id: DocumentSketchId,
    pub name: Option<String>,
    pub points: Vec<SpatialSketchPoint>,
    pub lines: Vec<SpatialSketchLine>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub arcs: Vec<SpatialSketchArc>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub splines: Vec<SpatialSketchControlVertexSpline>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub curves_on_face: Vec<SpatialSketchCurveOnFace>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub included_curves: Vec<SpatialSketchIncludedCurve>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub intersection_curves: Vec<SpatialSketchIntersectionCurve>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub projected_curves: Vec<SpatialSketchProjectedCurve>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub center_points: Vec<SketchEntityId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub helices: Vec<SpatialSketchHelix>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub constraints: Vec<SpatialSketchCoincident>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub axis_constraints: Vec<SpatialSketchAxisConstraint>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fix_constraints: Vec<SpatialSketchFixConstraint>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub colinear_constraints: Vec<SpatialSketchColinearConstraint>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub equal_constraints: Vec<SpatialSketchEqualConstraint>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parallel_constraints: Vec<SpatialSketchParallelConstraint>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub perpendicular_constraints: Vec<SpatialSketchPerpendicularConstraint>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tangent_constraints: Vec<SpatialSketchTangentConstraint>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_face_constraints: Vec<SpatialSketchOnFaceConstraint>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub smooth_constraints: Vec<SpatialSketchSmoothConstraint>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub length_annotations: Vec<SpatialSketchLengthAnnotation>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub radius_annotations: Vec<SpatialSketchRadiusAnnotation>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dimensions: Vec<SpatialSketchDimension>,
    #[serde(default = "default_visible", skip_serializing_if = "is_true")]
    pub visible: bool,
}

impl SpatialSketch {
    /// Validate a sketch's identity, coordinates, and references.
    /// Example: `SpatialSketch::new(id, Some("Sketch1".into()), points, lines)?`.
    pub fn new(
        id: DocumentSketchId,
        name: Option<String>,
        points: Vec<SpatialSketchPoint>,
        lines: Vec<SpatialSketchLine>,
    ) -> Result<Self, String> {
        Self::with_geometry(id, name, points, lines, Vec::new(), true)
    }
    /// Validate a sketch including helical curves and visibility.
    /// Example: `SpatialSketch::with_geometry(id, Some("3D Sketch1".into()), pts, lines, helices, true)?`.
    pub fn with_geometry(
        id: DocumentSketchId,
        name: Option<String>,
        points: Vec<SpatialSketchPoint>,
        lines: Vec<SpatialSketchLine>,
        helices: Vec<SpatialSketchHelix>,
        visible: bool,
    ) -> Result<Self, String> {
        Self::with_full_geometry(
            id,
            name,
            points,
            lines,
            helices,
            Vec::new(),
            Vec::new(),
            visible,
        )
    }
    /// Validate a sketch including constraints, length annotations, helices, and visibility.
    #[allow(clippy::too_many_arguments)]
    pub fn with_full_geometry(
        id: DocumentSketchId,
        name: Option<String>,
        points: Vec<SpatialSketchPoint>,
        lines: Vec<SpatialSketchLine>,
        helices: Vec<SpatialSketchHelix>,
        constraints: Vec<SpatialSketchCoincident>,
        length_annotations: Vec<SpatialSketchLengthAnnotation>,
        visible: bool,
    ) -> Result<Self, String> {
        Self::with_complete_geometry(
            id,
            name,
            points,
            lines,
            Vec::new(),
            Vec::new(),
            helices,
            constraints,
            length_annotations,
            visible,
        )
    }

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

    #[allow(clippy::too_many_arguments)]
    pub(super) fn build_validated(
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
        fix_constraints: Vec<SpatialSketchFixConstraint>,
        colinear_constraints: Vec<SpatialSketchColinearConstraint>,
        equal_constraints: Vec<SpatialSketchEqualConstraint>,
        parallel_constraints: Vec<SpatialSketchParallelConstraint>,
        perpendicular_constraints: Vec<SpatialSketchPerpendicularConstraint>,
        tangent_constraints: Vec<SpatialSketchTangentConstraint>,
        length_annotations: Vec<SpatialSketchLengthAnnotation>,
        radius_annotations: Vec<SpatialSketchRadiusAnnotation>,
        visible: bool,
    ) -> Result<Self, String> {
        if id.0 == 0 {
            return Err(format!(
                "spatial sketch {id:?}: expected a nonzero identity"
            ));
        }
        validate::validate_geometry(
            &points,
            &lines,
            &arcs,
            &splines,
            &center_points,
            &helices,
            &constraints,
            &axis_constraints,
            &fix_constraints,
            &colinear_constraints,
            &equal_constraints,
            &parallel_constraints,
            &perpendicular_constraints,
            &tangent_constraints,
            &length_annotations,
            &radius_annotations,
        )?;
        Ok(Self {
            id,
            name,
            points,
            lines,
            arcs,
            splines,
            curves_on_face: Vec::new(),
            included_curves: Vec::new(),
            intersection_curves: Vec::new(),
            projected_curves: Vec::new(),
            center_points,
            helices,
            constraints,
            axis_constraints,
            fix_constraints,
            colinear_constraints,
            equal_constraints,
            parallel_constraints,
            perpendicular_constraints,
            tangent_constraints,
            on_face_constraints: Vec::new(),
            smooth_constraints: Vec::new(),
            length_annotations,
            radius_annotations,
            dimensions: Vec::new(),
            visible,
        })
    }

    /// Rename the sketch without modifying geometry.
    pub fn with_name(mut self, name: Option<String>) -> Self {
        self.name = name;
        self
    }
    /// Set visibility without modifying geometry; example: `sketch.with_visible(false)`.
    pub fn with_visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }
    pub fn id(&self) -> DocumentSketchId {
        self.id
    }
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
    pub fn points(&self) -> &[SpatialSketchPoint] {
        &self.points
    }
    pub fn lines(&self) -> &[SpatialSketchLine] {
        &self.lines
    }
    pub fn arcs(&self) -> &[SpatialSketchArc] {
        &self.arcs
    }
    pub fn center_points(&self) -> &[SketchEntityId] {
        &self.center_points
    }
    pub fn is_center_point(&self, id: SketchEntityId) -> bool {
        self.center_points.contains(&id)
    }
    pub fn helices(&self) -> &[SpatialSketchHelix] {
        &self.helices
    }
    pub fn point(&self, id: SketchEntityId) -> Option<&SpatialSketchPoint> {
        self.points.iter().find(|point| point.id == id)
    }
    pub fn line(&self, id: SketchEntityId) -> Option<&SpatialSketchLine> {
        self.lines.iter().find(|line| line.id == id)
    }
    pub fn line_endpoints(&self, line: &SpatialSketchLine) -> Option<([f64; 3], [f64; 3])> {
        let a = self.point(line.endpoints[0])?.position;
        let b = self.point(line.endpoints[1])?.position;
        Some((a, b))
    }
    pub fn constraints(&self) -> &[SpatialSketchCoincident] {
        &self.constraints
    }
    pub fn axis_constraints(&self) -> &[SpatialSketchAxisConstraint] {
        &self.axis_constraints
    }
}
