// SPDX-License-Identifier: GPL-2.0-only
//! Shared validation rebuild and 3D geometry helpers for spatial sketch editing.

use super::{
    DocumentSketchId, SketchEntityId, SpatialSketch, SpatialSketchArc, SpatialSketchAxisConstraint,
    SpatialSketchCircle, SpatialSketchCoincident, SpatialSketchColinearConstraint,
    SpatialSketchControlVertexSpline, SpatialSketchCurveOnFace, SpatialSketchDimension,
    SpatialSketchEqualConstraint, SpatialSketchEquationCurve, SpatialSketchFixConstraint,
    SpatialSketchHelix, SpatialSketchIncludedCurve, SpatialSketchIntersectionCurve,
    SpatialSketchLengthAnnotation, SpatialSketchLine, SpatialSketchOnFaceConstraint,
    SpatialSketchParallelConstraint, SpatialSketchPerpendicularConstraint,
    SpatialSketchPlanarPointLink, SpatialSketchPoint, SpatialSketchProjectedCurve,
    SpatialSketchProjectedFrom2d, SpatialSketchRadiusAnnotation, SpatialSketchRecipe,
    SpatialSketchSilhouetteCurve, SpatialSketchSmoothConstraint, SpatialSketchTangentConstraint,
    SpatialSplineHandle,
};

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct SpatialSketchExtraConstraints {
    pub(super) fix_constraints: Vec<SpatialSketchFixConstraint>,
    pub(super) colinear_constraints: Vec<SpatialSketchColinearConstraint>,
    pub(super) equal_constraints: Vec<SpatialSketchEqualConstraint>,
    pub(super) parallel_constraints: Vec<SpatialSketchParallelConstraint>,
    pub(super) perpendicular_constraints: Vec<SpatialSketchPerpendicularConstraint>,
    pub(super) tangent_constraints: Vec<SpatialSketchTangentConstraint>,
}

impl SpatialSketchExtraConstraints {
    pub(super) fn from_recipe(recipe: &SpatialSketchRecipe) -> Self {
        Self {
            fix_constraints: recipe.fix_constraints.clone(),
            colinear_constraints: recipe.colinear_constraints.clone(),
            equal_constraints: recipe.equal_constraints.clone(),
            parallel_constraints: recipe.parallel_constraints.clone(),
            perpendicular_constraints: recipe.perpendicular_constraints.clone(),
            tangent_constraints: recipe.tangent_constraints.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct SpatialSketchDisplayState {
    pub(super) editing: bool,
    pub(super) dimensions_visible: bool,
    pub(super) color: String,
    pub(super) defer_updates: bool,
}

impl Default for SpatialSketchDisplayState {
    fn default() -> Self {
        Self {
            editing: false,
            dimensions_visible: true,
            color: String::new(),
            defer_updates: false,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct SpatialSketchExtended {
    pub(super) curves_on_face: Vec<SpatialSketchCurveOnFace>,
    pub(super) included_curves: Vec<SpatialSketchIncludedCurve>,
    pub(super) intersection_curves: Vec<SpatialSketchIntersectionCurve>,
    pub(super) projected_curves: Vec<SpatialSketchProjectedCurve>,
    pub(super) circles: Vec<SpatialSketchCircle>,
    pub(super) projected_from_2d: Vec<SpatialSketchProjectedFrom2d>,
    pub(super) planar_point_links: Vec<SpatialSketchPlanarPointLink>,
    pub(super) silhouette_curves: Vec<SpatialSketchSilhouetteCurve>,
    pub(super) equation_curves: Vec<SpatialSketchEquationCurve>,
    pub(super) on_face_constraints: Vec<SpatialSketchOnFaceConstraint>,
    pub(super) smooth_constraints: Vec<SpatialSketchSmoothConstraint>,
    pub(super) dimensions: Vec<SpatialSketchDimension>,
    pub(super) spline_handles: Vec<SpatialSplineHandle>,
    pub(super) curve_formats: Vec<super::SpatialCurveFormat>,
    pub(super) display: SpatialSketchDisplayState,
}

impl SpatialSketchExtended {
    pub(super) fn from_recipe(recipe: &SpatialSketchRecipe) -> Self {
        Self {
            curves_on_face: recipe.curves_on_face.clone(),
            included_curves: recipe.included_curves.clone(),
            intersection_curves: recipe.intersection_curves.clone(),
            projected_curves: recipe.projected_curves.clone(),
            circles: recipe.circles.clone(),
            projected_from_2d: recipe.projected_from_2d.clone(),
            planar_point_links: recipe.planar_point_links.clone(),
            silhouette_curves: recipe.silhouette_curves.clone(),
            equation_curves: recipe.equation_curves.clone(),
            on_face_constraints: recipe.on_face_constraints.clone(),
            smooth_constraints: recipe.smooth_constraints.clone(),
            dimensions: recipe.dimensions.clone(),
            spline_handles: recipe.spline_handles.clone(),
            curve_formats: super::curve_style::formats_of_curves(recipe),
            display: display_state_from_recipe(recipe),
        }
    }
}

fn display_state_from_recipe(recipe: &SpatialSketchRecipe) -> SpatialSketchDisplayState {
    SpatialSketchDisplayState {
        editing: recipe.editing,
        dimensions_visible: recipe.dimensions_visible,
        color: recipe.color.clone(),
        defer_updates: recipe.defer_updates,
    }
}

#[derive(Default)]
pub(super) struct SpatialSketchCoreInput {
    pub(super) id: DocumentSketchId,
    pub(super) name: Option<String>,
    pub(super) points: Vec<SpatialSketchPoint>,
    pub(super) lines: Vec<SpatialSketchLine>,
    pub(super) arcs: Vec<SpatialSketchArc>,
    pub(super) splines: Vec<SpatialSketchControlVertexSpline>,
    pub(super) center_points: Vec<SketchEntityId>,
    pub(super) helices: Vec<SpatialSketchHelix>,
    pub(super) constraints: Vec<SpatialSketchCoincident>,
    pub(super) axis_constraints: Vec<SpatialSketchAxisConstraint>,
    pub(super) extra_constraints: SpatialSketchExtraConstraints,
    pub(super) length_annotations: Vec<SpatialSketchLengthAnnotation>,
    pub(super) radius_annotations: Vec<SpatialSketchRadiusAnnotation>,
    pub(super) visible: bool,
}

impl SpatialSketchCoreInput {
    pub(super) fn minimal(
        id: DocumentSketchId,
        name: Option<String>,
        points: Vec<SpatialSketchPoint>,
        lines: Vec<SpatialSketchLine>,
        visible: bool,
    ) -> Self {
        Self {
            id,
            name,
            points,
            lines,
            visible,
            ..Self::default()
        }
    }

    pub(super) fn from_recipe(recipe: &SpatialSketchRecipe) -> Self {
        Self {
            id: recipe.id,
            name: recipe.name.clone(),
            points: recipe.points.clone(),
            lines: recipe.lines.clone(),
            arcs: recipe.arcs.clone(),
            splines: recipe.splines.clone(),
            center_points: recipe.center_points.clone(),
            helices: recipe.helices.clone(),
            constraints: recipe.constraints.clone(),
            axis_constraints: recipe.axis_constraints.clone(),
            extra_constraints: SpatialSketchExtraConstraints::from_recipe(recipe),
            length_annotations: recipe.length_annotations.clone(),
            radius_annotations: recipe.radius_annotations.clone(),
            visible: recipe.visible,
        }
    }
}

pub(super) const POINT_MERGE_TOL: f64 = 1e-5; // tol:geometric 3D sketch point weld window (cm)
pub(super) const PARALLEL_DENOM_EPS: f64 = 1e-12; // tol:numerical cross-product parallel denominator floor
const PARAM_EPS: f64 = 1e-5; // tol:parametric segment parameter interior margin
const BOUND_EPS: f64 = 1e-6; // tol:parametric segment endpoint clamp margin

pub(super) fn line_segment_intersection_3d(
    a0: [f64; 3],
    a1: [f64; 3],
    b0: [f64; 3],
    b1: [f64; 3],
    tol: f64,
    forward_ray: bool,
) -> Option<(f64, f64, [f64; 3])> {
    let (s_raw, u_raw) = segment_closest_params(a0, a1, b0, b1)?;
    if !(-BOUND_EPS..=1.0 + BOUND_EPS).contains(&u_raw) {
        return None;
    }
    let (s, u) = (
        filter_first_param(s_raw, forward_ray)?,
        u_raw.clamp(0.0, 1.0),
    );
    let (p, q) = (crate::vec3::lerp(a0, a1, s), crate::vec3::lerp(b0, b1, u));
    (crate::vec3::dist(p, q) <= tol).then_some((s, u, crate::vec3::lerp(p, q, 0.5)))
}

fn segment_closest_params(
    a0: [f64; 3],
    a1: [f64; 3],
    b0: [f64; 3],
    b1: [f64; 3],
) -> Option<(f64, f64)> {
    use crate::vec3::{dot as dot3, sub as sub3};
    let (d1, d2, r) = (sub3(a1, a0), sub3(b1, b0), sub3(a0, b0));
    let (a, e) = (dot3(d1, d1), dot3(d2, d2));
    if a <= PARALLEL_DENOM_EPS || e <= PARALLEL_DENOM_EPS {
        return None;
    }
    let (b, c, f) = (dot3(d1, d2), dot3(d1, r), dot3(d2, r));
    let denom = a * e - b * b;
    (denom > PARALLEL_DENOM_EPS).then_some(((b * f - c * e) / denom, (a * f - b * c) / denom))
}

fn filter_first_param(s: f64, forward_ray: bool) -> Option<f64> {
    if forward_ray {
        (s > 1.0 + PARAM_EPS).then_some(s)
    } else {
        (-BOUND_EPS..=1.0 + BOUND_EPS)
            .contains(&s)
            .then(|| s.clamp(0.0, 1.0))
    }
}

pub(super) fn interior_line_hits(
    sketch: &SpatialSketch,
    line_id: SketchEntityId,
    a: [f64; 3],
    b: [f64; 3],
    tol: f64,
) -> Vec<(f64, [f64; 3])> {
    sketch
        .lines()
        .iter()
        .filter(|other| other.id != line_id)
        .filter_map(|other| {
            let (c, d) = sketch.line_endpoints(other)?;
            let (s, _, pt) = line_segment_intersection_3d(a, b, c, d, tol, false)?;
            (s > PARAM_EPS && s < 1.0 - PARAM_EPS).then_some((s, pt))
        })
        .collect()
}

pub(super) fn dedup_param_hits(mut hits: Vec<(f64, [f64; 3])>) -> Vec<(f64, [f64; 3])> {
    hits.sort_by(|lhs, rhs| lhs.0.total_cmp(&rhs.0));
    let mut deduped: Vec<(f64, [f64; 3])> = Vec::with_capacity(hits.len());
    for hit in hits {
        if deduped
            .last()
            .is_none_or(|prev| (hit.0 - prev.0).abs() > PARAM_EPS)
        {
            deduped.push(hit);
        }
    }
    deduped
}

impl SpatialSketch {
    /// Re-validate core geometry and constraint fields, leaving extended curve/constraint lists empty.
    pub(super) fn rebuild_core_validated(self) -> Result<Self, String> {
        Self::build_validated(SpatialSketchCoreInput {
            id: self.id,
            name: self.name,
            points: self.points,
            lines: self.lines,
            arcs: self.arcs,
            splines: self.splines,
            center_points: self.center_points,
            helices: self.helices,
            constraints: self.constraints,
            axis_constraints: self.axis_constraints,
            extra_constraints: self.extra_constraints,
            length_annotations: self.length_annotations,
            radius_annotations: self.radius_annotations,
            visible: self.visible,
        })
    }

    /// Re-validate all core and extended fields on a mutated spatial sketch.
    pub(super) fn rebuild_validated(mut self) -> Result<Self, String> {
        let extended = std::mem::take(&mut self.extended);
        let mut built = self.rebuild_core_validated()?;
        built.apply_validated_extended(extended)?;
        Ok(built)
    }

    pub(super) fn apply_validated_extended(
        &mut self,
        mut ext: SpatialSketchExtended,
    ) -> Result<(), String> {
        self.set_validated_circles(std::mem::take(&mut ext.circles))?;
        self.set_validated_on_face_constraints(std::mem::take(&mut ext.on_face_constraints))?;
        self.set_validated_smooth_constraints(std::mem::take(&mut ext.smooth_constraints))?;
        self.set_validated_dimensions(std::mem::take(&mut ext.dimensions))?;
        self.set_validated_spline_handles(std::mem::take(&mut ext.spline_handles))?;
        self.extended.display = std::mem::take(&mut ext.display);
        self.extended.curve_formats = std::mem::take(&mut ext.curve_formats);
        self.apply_validated_extended_curves(ext)
    }

    fn apply_validated_extended_curves(
        &mut self,
        ext: SpatialSketchExtended,
    ) -> Result<(), String> {
        self.set_validated_curves_on_face(ext.curves_on_face)?;
        self.set_validated_included_curves(ext.included_curves)?;
        self.set_validated_intersection_curves(ext.intersection_curves)?;
        self.set_validated_equation_curves(ext.equation_curves)?;
        // A projection names a curve of the sketch, thus it comes after its sources.
        self.set_validated_projected_curves(ext.projected_curves)?;
        self.set_validated_projected_from_2d(ext.projected_from_2d)?;
        self.set_validated_planar_point_links(ext.planar_point_links)?;
        self.set_validated_silhouette_curves(ext.silhouette_curves)
    }

    /// Move an existing spatial point to a new validated 3D position.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: oblikovati_sketch::Sketch3D) { let _ = s.with_moved_point(oblikovati_sketch::SketchEntityId(1), [1.0, 2.0, 3.0]); }
    /// ```
    pub fn with_moved_point(
        mut self,
        point: SketchEntityId,
        position: [f64; 3],
    ) -> Result<Self, String> {
        if position.iter().any(|value| !value.is_finite()) {
            return Err(format!(
                "spatial point {point:?} position {position:?}: expected finite coordinates"
            ));
        }
        let slot = self
            .points
            .iter_mut()
            .find(|pt| pt.id == point)
            .ok_or_else(|| format!("spatial point {point:?}: expected an existing point"))?;
        slot.position = position;
        self.rebuild_validated()
    }

    pub(super) fn is_point_referenced_with(
        &self,
        pt_id: SketchEntityId,
        lines: &[SpatialSketchLine],
        constraints: &[SpatialSketchCoincident],
    ) -> bool {
        lines.iter().any(|l| l.endpoints.contains(&pt_id))
            || self.is_point_in_curves(pt_id)
            || self.center_points.contains(&pt_id)
            || constraints.iter().any(|c| c.point == pt_id)
            || self
                .extra_constraints
                .fix_constraints
                .iter()
                .any(|c| c.entity == pt_id)
    }

    fn is_point_in_curves(&self, pt_id: SketchEntityId) -> bool {
        self.arcs
            .iter()
            .any(|a| a.center == pt_id || a.start == pt_id || a.end == pt_id)
            || self
                .splines
                .iter()
                .any(|s| s.control_vertices.contains(&pt_id))
    }
}

pub(super) fn find_or_insert_point<F>(
    points: &mut Vec<SpatialSketchPoint>,
    position: [f64; 3],
    alloc_id: &mut F,
) -> Result<SketchEntityId, String>
where
    F: FnMut() -> Result<SketchEntityId, String>,
{
    if let Some(existing) = points
        .iter()
        .find(|pt| dist3(pt.position, position) <= POINT_MERGE_TOL)
    {
        return Ok(existing.id);
    }
    let id = alloc_id()?;
    points.push(SpatialSketchPoint { id, position });
    Ok(id)
}

pub(super) fn project_param_on_segment(point: [f64; 3], a: [f64; 3], b: [f64; 3]) -> f64 {
    let ab = sub3(b, a);
    let len_sq = dot3(ab, ab);
    if len_sq <= PARALLEL_DENOM_EPS {
        return 0.0;
    }
    (dot3(sub3(point, a), ab) / len_sq).clamp(0.0, 1.0)
}

pub(super) use crate::vec3::{dist as dist3, dot as dot3, lerp as lerp3, sub as sub3};

#[cfg(test)]
#[path = "spatial_sketch_edit_helpers_tests.rs"]
mod tests;
