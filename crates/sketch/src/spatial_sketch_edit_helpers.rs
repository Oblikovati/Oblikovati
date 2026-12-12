// SPDX-License-Identifier: GPL-2.0-only
//! Shared validation rebuild and 3D geometry helpers for spatial sketch editing.

use super::{
    SketchEntityId, SpatialSketch, SpatialSketchCoincident, SpatialSketchLine, SpatialSketchPoint,
};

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
    use crate::vec3::{dist as dist3, dot as dot3, lerp as lerp3, sub as sub3};
    let d1 = sub3(a1, a0);
    let d2 = sub3(b1, b0);
    let r = sub3(a0, b0);
    let a = dot3(d1, d1);
    let e = dot3(d2, d2);
    if a <= PARALLEL_DENOM_EPS || e <= PARALLEL_DENOM_EPS {
        return None;
    }
    let b = dot3(d1, d2);
    let c = dot3(d1, r);
    let f = dot3(d2, r);
    let denom = a * e - b * b;
    if denom <= PARALLEL_DENOM_EPS {
        return None;
    }
    let s = (b * f - c * e) / denom;
    let u = (a * f - b * c) / denom;
    if !(-BOUND_EPS..=1.0 + BOUND_EPS).contains(&u) {
        return None;
    }
    let s = if forward_ray {
        if s <= 1.0 + PARAM_EPS {
            return None;
        }
        s
    } else {
        if !(-BOUND_EPS..=1.0 + BOUND_EPS).contains(&s) {
            return None;
        }
        s.clamp(0.0, 1.0)
    };
    let u = u.clamp(0.0, 1.0);
    let p = lerp3(a0, a1, s);
    let q = lerp3(b0, b1, u);
    if dist3(p, q) > tol {
        return None;
    }
    let mid = [
        (p[0] + q[0]) * 0.5,
        (p[1] + q[1]) * 0.5,
        (p[2] + q[2]) * 0.5,
    ];
    Some((s, u, mid))
}

pub(super) fn interior_line_hits(
    sketch: &SpatialSketch,
    line_id: SketchEntityId,
    a: [f64; 3],
    b: [f64; 3],
    tol: f64,
) -> Vec<(f64, [f64; 3])> {
    let mut hits = Vec::new();
    for other in sketch.lines() {
        if other.id == line_id {
            continue;
        }
        let Some((c, d)) = sketch.line_endpoints(other) else {
            continue;
        };
        if let Some((s, _, pt)) = line_segment_intersection_3d(a, b, c, d, tol, false)
            && s > PARAM_EPS
            && s < 1.0 - PARAM_EPS
        {
            hits.push((s, pt));
        }
    }
    hits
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
        Self::build_validated(
            self.id,
            self.name,
            self.points,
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
            self.perpendicular_constraints,
            self.tangent_constraints,
            self.length_annotations,
            self.radius_annotations,
            self.visible,
        )
    }

    /// Re-validate all core and extended fields on a mutated spatial sketch.
    pub(super) fn rebuild_validated(mut self) -> Result<Self, String> {
        let on_face = std::mem::take(&mut self.on_face_constraints);
        let smooth = std::mem::take(&mut self.smooth_constraints);
        let dimensions = std::mem::take(&mut self.dimensions);
        let curves_on_face = std::mem::take(&mut self.curves_on_face);
        let included_curves = std::mem::take(&mut self.included_curves);
        let intersection_curves = std::mem::take(&mut self.intersection_curves);
        let projected_curves = std::mem::take(&mut self.projected_curves);
        let circles = std::mem::take(&mut self.circles);
        let projected_from_2d = std::mem::take(&mut self.projected_from_2d);
        let planar_point_links = std::mem::take(&mut self.planar_point_links);
        let silhouette_curves = std::mem::take(&mut self.silhouette_curves);
        let equation_curves = std::mem::take(&mut self.equation_curves);
        let mut built = self.rebuild_core_validated()?;
        built.set_validated_on_face_constraints(on_face)?;
        built.set_validated_smooth_constraints(smooth)?;
        built.set_validated_dimensions(dimensions)?;
        built.set_validated_curves_on_face(curves_on_face)?;
        built.set_validated_included_curves(included_curves)?;
        built.set_validated_intersection_curves(intersection_curves)?;
        built.set_validated_projected_curves(projected_curves)?;
        built.set_validated_circles(circles)?;
        built.set_validated_projected_from_2d(projected_from_2d)?;
        built.set_validated_planar_point_links(planar_point_links)?;
        built.set_validated_silhouette_curves(silhouette_curves)?;
        built.set_validated_equation_curves(equation_curves)?;
        Ok(built)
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
            || self
                .arcs
                .iter()
                .any(|a| a.center == pt_id || a.start == pt_id || a.end == pt_id)
            || self
                .splines
                .iter()
                .any(|s| s.control_vertices.contains(&pt_id))
            || self.center_points.contains(&pt_id)
            || constraints.iter().any(|c| c.point == pt_id)
            || self.fix_constraints.iter().any(|c| c.entity == pt_id)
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
