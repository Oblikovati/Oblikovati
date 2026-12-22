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
#[path = "spatial_sketch_accessors.rs"]
mod accessors;
#[path = "spatial_sketch_edit_helpers.rs"]
mod edit_helpers;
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
#[path = "spatial_sketch_projected_2d.rs"]
mod projected_2d;
pub use projected_2d::{
    SpatialSketchCircle, SpatialSketchProjectedFrom2d, project_2d_circle_onto_plane,
};
#[path = "spatial_sketch_planar_link.rs"]
mod planar_link;
pub use planar_link::SpatialSketchPlanarPointLink;
#[path = "spatial_sketch_silhouette.rs"]
mod silhouette;
pub use silhouette::{
    SilhouetteFaceInput, SpatialSketchSilhouetteCurve, compute_silhouette_segments,
};
#[path = "spatial_sketch_equation_curve.rs"]
mod equation_curve;
pub use equation_curve::{
    SpatialEquationCoordinateSystem, SpatialSketchEquationCurve, eval_parametric_expr,
    sample_equation_curve,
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
pub use spline::*;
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
#[path = "spatial_sketch_solve.rs"]
pub(crate) mod solve;
pub(crate) use solve::solve_spatial_recipe;
#[path = "spatial_sketch_builders.rs"]
mod builders;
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
    center_points: Vec<SketchEntityId>,
    helices: Vec<SpatialSketchHelix>,
    constraints: Vec<SpatialSketchCoincident>,
    axis_constraints: Vec<SpatialSketchAxisConstraint>,
    extra_constraints: edit_helpers::SpatialSketchExtraConstraints,
    length_annotations: Vec<SpatialSketchLengthAnnotation>,
    radius_annotations: Vec<SpatialSketchRadiusAnnotation>,
    extended: edit_helpers::SpatialSketchExtended,
    visible: bool,
}

/// Serialized spatial geometry, validated when restored into a document.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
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
    pub circles: Vec<SpatialSketchCircle>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub projected_from_2d: Vec<SpatialSketchProjectedFrom2d>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub planar_point_links: Vec<SpatialSketchPlanarPointLink>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub silhouette_curves: Vec<SpatialSketchSilhouetteCurve>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub equation_curves: Vec<SpatialSketchEquationCurve>,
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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub spline_handles: Vec<SpatialSplineHandle>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub editing: bool,
    #[serde(default = "default_visible", skip_serializing_if = "is_true")]
    pub dimensions_visible: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub color: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub defer_updates: bool,
    #[serde(default = "default_visible", skip_serializing_if = "is_true")]
    pub visible: bool,
}

impl SpatialSketch {
    /// Construct a validated spatial sketch from raw point `(id, xyz)` and line `(id, [p0, p1])` tuples.
    ///
    /// # Example
    /// ```no_run
    /// let s = oblikovati_sketch::Sketch3D::from_point_line_coords(oblikovati_sketch::DocumentSketchId(1), None, [(oblikovati_sketch::SketchEntityId(1), [0.0; 3])], []).unwrap(); assert_eq!(s.points().len(), 1);
    /// ```
    pub fn from_point_line_coords(
        id: DocumentSketchId,
        name: Option<String>,
        points: impl IntoIterator<Item = (SketchEntityId, [f64; 3])>,
        lines: impl IntoIterator<Item = (SketchEntityId, [SketchEntityId; 2])>,
    ) -> Result<Self, String> {
        let pts = points
            .into_iter()
            .map(|(id, position)| SpatialSketchPoint { id, position })
            .collect();
        let lns = lines
            .into_iter()
            .map(|(id, endpoints)| SpatialSketchLine {
                id,
                endpoints,
                construction: false,
            })
            .collect();
        Self::new(id, name, pts, lns)
    }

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
        Self::with_full_geometry(id, name, points, lines, helices, vec![], vec![], visible)
    }
    /// Validate a sketch including constraints, length annotations, helices, and visibility.
    ///
    /// # Example
    /// ```no_run
    /// let s = oblikovati_sketch::Sketch3D::with_full_geometry(oblikovati_sketch::DocumentSketchId(1), None, vec![], vec![], vec![], vec![], vec![], true).unwrap(); assert!(s.points().is_empty());
    /// ```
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
            vec![],
            vec![],
            helices,
            constraints,
            length_annotations,
            visible,
        )
    }

    fn build_validated(core: edit_helpers::SpatialSketchCoreInput) -> Result<Self, String> {
        validate_sketch_id(core.id)?;
        validate::validate_core_geometry(&core)?;
        Ok(Self::from_validated_core(core))
    }

    fn from_validated_core(core: edit_helpers::SpatialSketchCoreInput) -> Self {
        Self {
            id: core.id,
            name: core.name,
            points: core.points,
            lines: core.lines,
            arcs: core.arcs,
            splines: core.splines,
            center_points: core.center_points,
            helices: core.helices,
            constraints: core.constraints,
            axis_constraints: core.axis_constraints,
            extra_constraints: core.extra_constraints,
            length_annotations: core.length_annotations,
            radius_annotations: core.radius_annotations,
            extended: edit_helpers::SpatialSketchExtended::default(),
            visible: core.visible,
        }
    }

    /// Capture validated geometry into a serializable [`SpatialSketchRecipe`].
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_sketch::Sketch3D;
    /// fn snapshot(sketch: &Sketch3D) {
    ///     let _ = sketch.recipe();
    /// }
    /// ```
    pub fn recipe(&self) -> SpatialSketchRecipe {
        let mut recipe = self.core_recipe();
        self.fill_extra_constraint_recipe(&mut recipe);
        self.fill_extended_recipe(&mut recipe);
        recipe
    }

    fn core_recipe(&self) -> SpatialSketchRecipe {
        SpatialSketchRecipe {
            id: self.id,
            name: self.name.clone(),
            points: self.points.clone(),
            lines: self.lines.clone(),
            arcs: self.arcs.clone(),
            splines: self.splines.clone(),
            center_points: self.center_points.clone(),
            helices: self.helices.clone(),
            constraints: self.constraints.clone(),
            axis_constraints: self.axis_constraints.clone(),
            length_annotations: self.length_annotations.clone(),
            radius_annotations: self.radius_annotations.clone(),
            visible: self.visible,
            ..SpatialSketchRecipe::default()
        }
    }

    fn fill_extra_constraint_recipe(&self, recipe: &mut SpatialSketchRecipe) {
        let extra = &self.extra_constraints;
        recipe.fix_constraints = extra.fix_constraints.clone();
        recipe.colinear_constraints = extra.colinear_constraints.clone();
        recipe.equal_constraints = extra.equal_constraints.clone();
        recipe.parallel_constraints = extra.parallel_constraints.clone();
        recipe.perpendicular_constraints = extra.perpendicular_constraints.clone();
        recipe.tangent_constraints = extra.tangent_constraints.clone();
    }

    fn fill_extended_recipe(&self, recipe: &mut SpatialSketchRecipe) {
        let ext = &self.extended;
        recipe.curves_on_face = ext.curves_on_face.clone();
        recipe.included_curves = ext.included_curves.clone();
        recipe.intersection_curves = ext.intersection_curves.clone();
        recipe.projected_curves = ext.projected_curves.clone();
        recipe.circles = ext.circles.clone();
        recipe.projected_from_2d = ext.projected_from_2d.clone();
        recipe.planar_point_links = ext.planar_point_links.clone();
        recipe.silhouette_curves = ext.silhouette_curves.clone();
        recipe.equation_curves = ext.equation_curves.clone();
        recipe.on_face_constraints = ext.on_face_constraints.clone();
        recipe.smooth_constraints = ext.smooth_constraints.clone();
        recipe.dimensions = ext.dimensions.clone();
        recipe.spline_handles = ext.spline_handles.clone();
        recipe.editing = ext.display.editing;
        recipe.dimensions_visible = ext.display.dimensions_visible;
        recipe.color = ext.display.color.clone();
        recipe.defer_updates = ext.display.defer_updates;
    }

    /// Validate saved geometry and construct a [`SpatialSketch`].
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_sketch::Sketch3D;
    /// fn roundtrip(sketch: &Sketch3D) -> Result<Sketch3D, String> {
    ///     let recipe = sketch.recipe();
    ///     Sketch3D::from_recipe(&recipe)
    /// }
    /// ```
    pub fn from_recipe(recipe: &SpatialSketchRecipe) -> Result<Self, String> {
        let core = edit_helpers::SpatialSketchCoreInput::from_recipe(recipe);
        let mut built = Self::build_validated(core)?;
        built.apply_validated_extended(edit_helpers::SpatialSketchExtended::from_recipe(recipe))?;
        Ok(built)
    }
}

fn validate_sketch_id(id: DocumentSketchId) -> Result<(), String> {
    if id.0 == 0 {
        return Err(format!(
            "spatial sketch {id:?}: expected a nonzero identity"
        ));
    }
    Ok(())
}

/// Geometry creation mode when importing tabular point data into a 3D sketch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(clippy::enum_variant_names)]
pub enum SpatialPointImportMode {
    #[default]
    CreatePoints,
    CreateLines,
    CreateSpline,
}

impl SpatialPointImportMode {
    /// Ordered radio choices displayed in File Open Options -> Import Options.
    pub const ALL: [Self; 3] = [Self::CreatePoints, Self::CreateLines, Self::CreateSpline];

    /// User-facing radio label for this import mode.
    ///
    /// # Example
    /// ```ignore
    /// let label = oblikovati_sketch::legacy::spatial_sketch::SpatialPointImportMode::CreatePoints.label(); assert!(!label.is_empty());
    /// ```
    pub fn label(self) -> &'static str {
        match self {
            Self::CreatePoints => "Create points",
            Self::CreateLines => "Create lines",
            Self::CreateSpline => "Create spline",
        }
    }
}
