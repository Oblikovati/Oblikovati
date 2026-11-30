// SPDX-License-Identifier: GPL-2.0-only
//! 3D spatial sketch curve splitting at curve and plane/face intersections.
use super::{
    SpatialSketch, SpatialSketchLine, SpatialSketchPoint, segment_segment_intersection_3d,
};
use crate::sketch::SketchEntityId;

const PARAM_EPS: f64 = 1e-5;
const PARALLEL_DENOM_EPS: f64 = 1e-12;
const POINT_MERGE_TOL: f64 = 1e-5;

/// Planar boundary (work plane or planar face) used as a 3D sketch split reference.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpatialSplitPlane {
    pub origin: [f64; 3],
    pub normal: [f64; 3],
}

/// Planned geometric edit when splitting one 3D sketch line segment near a pick point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SpatialLineSplitOutcome {
    /// Split the segment into `[0, t]` and `[t, 1]` at `point`.
    SplitAt { point: [f64; 3], t: f64 },
    /// No eligible interior intersection exists on this line segment.
    NoIntersection,
}

/// Find the strictly interior intersection of a 3D line segment with an infinite plane.
///
/// Returns `(t, point)` with `t` strictly inside `(0, 1)`.
/// Example: `segment_plane_intersection_3d([-5.0, 0.0, 0.0], [5.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.0, 0.0, 0.0])`.
pub fn segment_plane_intersection_3d(
    a0: [f64; 3],
    a1: [f64; 3],
    plane_origin: [f64; 3],
    plane_normal: [f64; 3],
) -> Option<(f64, [f64; 3])> {
    let dir = sub3(a1, a0);
    let normal_len_sq = dot3(plane_normal, plane_normal);
    if normal_len_sq <= PARALLEL_DENOM_EPS {
        return None;
    }
    let denom = dot3(dir, plane_normal);
    if denom.abs() <= PARALLEL_DENOM_EPS {
        return None;
    }
    let t = dot3(sub3(plane_origin, a0), plane_normal) / denom;
    if t <= PARAM_EPS || t >= 1.0 - PARAM_EPS {
        return None;
    }
    Some((t, lerp3(a0, a1, t)))
}

/// Compute where `line_id` splits near `pick_point` against other curves in `sketch`.
///
/// Example: `plan_line_split(&sketch, line_id, [0.5, 0.0, 3.0], 1e-3)`.
pub fn plan_line_split(
    sketch: &SpatialSketch,
    line_id: SketchEntityId,
    pick_point: [f64; 3],
    tol: f64,
) -> Option<SpatialLineSplitOutcome> {
    plan_line_split_with_planes(sketch, line_id, pick_point, &[], tol)
}

/// Compute where `line_id` splits near `pick_point` against sketch curves and planar boundaries.
///
/// Example: `plan_line_split_with_planes(&sketch, line_id, [0.5, 0.0, 0.0], &planes, 1e-3)`.
pub fn plan_line_split_with_planes(
    sketch: &SpatialSketch,
    line_id: SketchEntityId,
    pick_point: [f64; 3],
    planes: &[SpatialSplitPlane],
    tol: f64,
) -> Option<SpatialLineSplitOutcome> {
    let line = sketch.line(line_id)?;
    let (a, b) = sketch.line_endpoints(line)?;
    let pick_t = project_param_on_segment(pick_point, a, b);
    let candidates = interior_intersections(sketch, line_id, a, b, planes, tol);
    let best = candidates
        .into_iter()
        .min_by(|(ta, _), (tb, _)| (ta - pick_t).abs().total_cmp(&(tb - pick_t).abs()));
    Some(match best {
        Some((t, point)) => SpatialLineSplitOutcome::SplitAt { point, t },
        None => SpatialLineSplitOutcome::NoIntersection,
    })
}

impl SpatialSketch {
    /// Split `line_id` near `pick_point` at the nearest intersecting sketch curve.
    ///
    /// Returns `Ok(None)` when the line has no interior intersection.
    /// Example: `sketch.split_line(line_id, [0.2, 0.0, 3.0], 1e-3, || Ok(next_id()))`.
    pub fn split_line<F>(
        &self,
        line_id: SketchEntityId,
        pick_point: [f64; 3],
        tol: f64,
        alloc_id: F,
    ) -> Result<Option<Self>, String>
    where
        F: FnMut() -> Result<SketchEntityId, String>,
    {
        self.split_line_with_planes(line_id, pick_point, &[], tol, alloc_id)
    }

    /// Split `line_id` near `pick_point` at the nearest intersecting sketch curve or planar boundary.
    ///
    /// Returns `Ok(None)` when no eligible interior intersection exists.
    /// Example: `sketch.split_line_with_planes(line_id, [0.2, 0.0, 0.0], &planes, 1e-3, || Ok(next_id()))`.
    pub fn split_line_with_planes<F>(
        &self,
        line_id: SketchEntityId,
        pick_point: [f64; 3],
        planes: &[SpatialSplitPlane],
        tol: f64,
        mut alloc_id: F,
    ) -> Result<Option<Self>, String>
    where
        F: FnMut() -> Result<SketchEntityId, String>,
    {
        let Some(outcome) = plan_line_split_with_planes(self, line_id, pick_point, planes, tol)
        else {
            return Ok(None);
        };
        let SpatialLineSplitOutcome::SplitAt { point, .. } = outcome else {
            return Ok(None);
        };
        let target = self
            .line(line_id)
            .copied()
            .ok_or_else(|| format!("spatial line {line_id:?}: not found"))?;
        let mut points = self.points.clone();
        let mut lines = self.lines.clone();
        let split_pt = find_or_insert_point(&mut points, point, &mut alloc_id)?;
        let new_line_id = alloc_id()?;
        if let Some(slot) = lines.iter_mut().find(|l| l.id == line_id) {
            slot.endpoints[1] = split_pt;
        }
        lines.push(SpatialSketchLine {
            id: new_line_id,
            endpoints: [split_pt, target.endpoints[1]],
            construction: target.construction,
        });
        let length_annotations = self
            .length_annotations
            .iter()
            .copied()
            .filter(|ann| ann.line != line_id)
            .collect();
        let updated = Self::build_validated(
            self.id,
            self.name.clone(),
            points,
            lines,
            self.arcs.clone(),
            self.splines.clone(),
            self.center_points.clone(),
            self.helices.clone(),
            self.constraints.clone(),
            self.axis_constraints.clone(),
            self.fix_constraints.clone(),
            self.colinear_constraints.clone(),
            self.equal_constraints.clone(),
            self.parallel_constraints.clone(),
            self.perpendicular_constraints.clone(),
            self.tangent_constraints.clone(),
            length_annotations,
            self.radius_annotations.clone(),
            self.visible,
        )?;
        Ok(Some(updated))
    }
}

fn interior_intersections(
    sketch: &SpatialSketch,
    line_id: SketchEntityId,
    a: [f64; 3],
    b: [f64; 3],
    planes: &[SpatialSplitPlane],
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
        if let Some((s, _, pt)) = segment_segment_intersection_3d(a, b, c, d, tol)
            && s > PARAM_EPS
            && s < 1.0 - PARAM_EPS
        {
            hits.push((s, pt));
        }
    }
    for plane in planes {
        if let Some((t, pt)) = segment_plane_intersection_3d(a, b, plane.origin, plane.normal) {
            hits.push((t, pt));
        }
    }
    hits.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut merged: Vec<(f64, [f64; 3])> = Vec::new();
    for hit in hits {
        if merged
            .last()
            .is_some_and(|prev| (prev.0 - hit.0).abs() <= PARAM_EPS)
        {
            continue;
        }
        merged.push(hit);
    }
    merged
}

fn find_or_insert_point<F>(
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

fn project_param_on_segment(p: [f64; 3], a: [f64; 3], b: [f64; 3]) -> f64 {
    let ab = sub3(b, a);
    let len_sq = dot3(ab, ab);
    if len_sq <= PARALLEL_DENOM_EPS {
        return 0.0;
    }
    (dot3(sub3(p, a), ab) / len_sq).clamp(0.0, 1.0)
}

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn lerp3(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    let d = sub3(a, b);
    dot3(d, d).sqrt()
}
