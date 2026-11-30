// SPDX-License-Identifier: GPL-2.0-only
//! 3D spatial sketch curve extension to intersecting sketch curves.
use super::{SpatialSketch, SpatialSketchCoincident, SpatialSketchLine, SpatialSketchPoint};
use crate::sketch::SketchEntityId;

const PARAM_EPS: f64 = 1e-5;
const PARALLEL_DENOM_EPS: f64 = 1e-12;
const POINT_MERGE_TOL: f64 = 1e-5;

/// Planned geometric edit when extending one 3D sketch line segment from a pick point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SpatialLineExtendOutcome {
    /// Extend `endpoints[0]` backward past `a` to meet `boundary_line` at `intersection`.
    ExtendStart {
        intersection: [f64; 3],
        boundary_line: SketchEntityId,
    },
    /// Extend `endpoints[1]` forward past `b` to meet `boundary_line` at `intersection`.
    ExtendEnd {
        intersection: [f64; 3],
        boundary_line: SketchEntityId,
    },
    /// No intersecting boundary curve lies beyond the picked end of the line segment.
    NoBoundary,
}

/// Find the forward ray-segment intersection from `ray_origin` through `ray_end` against `[b0, b1]`.
///
/// Returns `(s, u, point)` with `s > 1.0` strictly beyond `ray_end` and `u` in `[0, 1]`.
/// Example: `ray_segment_intersection_3d([-5.0, -3.0, 5.0], [0.0, -3.0, 5.0], [2.0, -5.0, 5.0], [2.0, -1.0, 5.0], 1e-3)`.
pub fn ray_segment_intersection_3d(
    ray_origin: [f64; 3],
    ray_end: [f64; 3],
    b0: [f64; 3],
    b1: [f64; 3],
    tol: f64,
) -> Option<(f64, f64, [f64; 3])> {
    let d1 = sub3(ray_end, ray_origin);
    let d2 = sub3(b1, b0);
    let r = sub3(ray_origin, b0);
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
    if s <= 1.0 + PARAM_EPS || !(-1e-6..=1.0 + 1e-6).contains(&u) {
        return None;
    }
    let u = u.clamp(0.0, 1.0);
    let p = lerp3(ray_origin, ray_end, s);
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

/// Compute how `line_id` should extend from the endpoint nearest `pick_point`.
///
/// Example: `plan_line_extend(&sketch, line_id, [-1.0, -3.0, 5.0], 1e-3)`.
pub fn plan_line_extend(
    sketch: &SpatialSketch,
    line_id: SketchEntityId,
    pick_point: [f64; 3],
    tol: f64,
) -> Option<SpatialLineExtendOutcome> {
    let line = sketch.line(line_id)?;
    let (a, b) = sketch.line_endpoints(line)?;
    let pick_t = project_param_on_segment(pick_point, a, b);
    let extend_end = pick_t >= 0.5;
    let (origin, end) = if extend_end { (a, b) } else { (b, a) };
    let Some((intersection, boundary_line)) = nearest_boundary(sketch, line_id, origin, end, tol)
    else {
        return Some(SpatialLineExtendOutcome::NoBoundary);
    };
    Some(if extend_end {
        SpatialLineExtendOutcome::ExtendEnd {
            intersection,
            boundary_line,
        }
    } else {
        SpatialLineExtendOutcome::ExtendStart {
            intersection,
            boundary_line,
        }
    })
}

impl SpatialSketch {
    /// Extend `line_id` from the end nearest `pick_point` to the nearest intersecting boundary curve.
    ///
    /// Returns `Ok(None)` when no intersecting boundary exists beyond the picked end.
    /// Example: `sketch.extend_line(line_id, [-1.0, -3.0, 5.0], 1e-3, || Ok(next_id()))`.
    pub fn extend_line<F>(
        &self,
        line_id: SketchEntityId,
        pick_point: [f64; 3],
        tol: f64,
        mut alloc_id: F,
    ) -> Result<Option<Self>, String>
    where
        F: FnMut() -> Result<SketchEntityId, String>,
    {
        let Some(outcome) = plan_line_extend(self, line_id, pick_point, tol) else {
            return Ok(None);
        };
        let (endpoint_idx, intersection, boundary_line) = match outcome {
            SpatialLineExtendOutcome::ExtendStart {
                intersection,
                boundary_line,
            } => (0, intersection, boundary_line),
            SpatialLineExtendOutcome::ExtendEnd {
                intersection,
                boundary_line,
            } => (1, intersection, boundary_line),
            SpatialLineExtendOutcome::NoBoundary => return Ok(None),
        };
        let mut points = self.points.clone();
        let mut lines = self.lines.clone();
        let mut constraints = self.constraints.clone();
        let new_pt = find_or_insert_point(&mut points, intersection, &mut alloc_id)?;
        let Some(slot) = lines.iter_mut().find(|l| l.id == line_id) else {
            return Err(format!("spatial line {line_id:?}: not found"));
        };
        let old_pt = slot.endpoints[endpoint_idx];
        slot.endpoints[endpoint_idx] = new_pt;
        if !constraints
            .iter()
            .any(|c| c.point == new_pt && c.curve == boundary_line)
        {
            constraints.push(SpatialSketchCoincident {
                id: alloc_id()?,
                point: new_pt,
                curve: boundary_line,
                hidden: false,
                external_sketch: None,
            });
        }
        if !is_point_referenced(self, old_pt, &lines, &constraints) {
            points.retain(|pt| pt.id != old_pt);
        }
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
            constraints,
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

fn nearest_boundary(
    sketch: &SpatialSketch,
    line_id: SketchEntityId,
    origin: [f64; 3],
    end: [f64; 3],
    tol: f64,
) -> Option<([f64; 3], SketchEntityId)> {
    let mut best: Option<(f64, [f64; 3], SketchEntityId)> = None;
    for other in sketch.lines() {
        if other.id == line_id {
            continue;
        }
        let Some((c, d)) = sketch.line_endpoints(other) else {
            continue;
        };
        let Some((s, _, pt)) = ray_segment_intersection_3d(origin, end, c, d, tol) else {
            continue;
        };
        if best.is_none_or(|(best_s, _, _)| s < best_s) {
            best = Some((s, pt, other.id));
        }
    }
    best.map(|(_, pt, boundary_id)| (pt, boundary_id))
}

fn is_point_referenced(
    sketch: &SpatialSketch,
    pt_id: SketchEntityId,
    lines: &[SpatialSketchLine],
    constraints: &[SpatialSketchCoincident],
) -> bool {
    lines.iter().any(|l| l.endpoints.contains(&pt_id))
        || sketch
            .arcs
            .iter()
            .any(|a| a.center == pt_id || a.start == pt_id || a.end == pt_id)
        || sketch
            .splines
            .iter()
            .any(|s| s.control_vertices.contains(&pt_id))
        || sketch.center_points.contains(&pt_id)
        || constraints.iter().any(|c| c.point == pt_id)
        || sketch.fix_constraints.iter().any(|c| c.entity == pt_id)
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

fn project_param_on_segment(point: [f64; 3], a: [f64; 3], b: [f64; 3]) -> f64 {
    let ab = sub3(b, a);
    let len_sq = dot3(ab, ab);
    if len_sq <= PARALLEL_DENOM_EPS {
        return 0.0;
    }
    (dot3(sub3(point, a), ab) / len_sq).clamp(0.0, 1.0)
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
