// SPDX-License-Identifier: GPL-2.0-only
//! Shared validation rebuild and 3D geometry helpers for spatial sketch editing.

use super::{
    SketchEntityId, SpatialSketch, SpatialSketchCoincident, SpatialSketchLine, SpatialSketchPoint,
};

pub(super) const POINT_MERGE_TOL: f64 = 1e-5;
pub(super) const PARALLEL_DENOM_EPS: f64 = 1e-12;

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
    pub(super) fn rebuild_validated(self) -> Result<Self, String> {
        let on_face = self.on_face_constraints;
        let smooth = self.smooth_constraints;
        let dimensions = self.dimensions;
        let curves_on_face = self.curves_on_face;
        let included_curves = self.included_curves;
        let intersection_curves = self.intersection_curves;
        let projected_curves = self.projected_curves;
        let circles = self.circles;
        let projected_from_2d = self.projected_from_2d;
        let silhouette_curves = self.silhouette_curves;
        let equation_curves = self.equation_curves;
        let mut built = Self::build_validated(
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
        )?;
        built.set_validated_on_face_constraints(on_face)?;
        built.set_validated_smooth_constraints(smooth)?;
        built.set_validated_dimensions(dimensions)?;
        built.set_validated_curves_on_face(curves_on_face)?;
        built.set_validated_included_curves(included_curves)?;
        built.set_validated_intersection_curves(intersection_curves)?;
        built.set_validated_projected_curves(projected_curves)?;
        built.set_validated_circles(circles)?;
        built.set_validated_projected_from_2d(projected_from_2d)?;
        built.set_validated_silhouette_curves(silhouette_curves)?;
        built.set_validated_equation_curves(equation_curves)?;
        Ok(built)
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

pub(super) fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(super) fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(super) fn lerp3(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

pub(super) fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    let d = sub3(a, b);
    dot3(d, d).sqrt()
}
