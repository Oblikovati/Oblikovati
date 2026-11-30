// SPDX-License-Identifier: GPL-2.0-only
//! 3D spatial sketch curve trimming against intersecting sketch curves.
use super::{SpatialSketch, SpatialSketchLine, SpatialSketchPoint};
use crate::sketch::SketchEntityId;

const PARAM_EPS: f64 = 1e-5;
const PARALLEL_DENOM_EPS: f64 = 1e-12;
const POINT_MERGE_TOL: f64 = 1e-5;

/// Planned geometric edit when trimming one 3D sketch line segment at a pick point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SpatialLineTrimOutcome {
    /// Remove the `[0, hi]` portion and keep `[hi, 1]`.
    ShortenedStart { intersection: [f64; 3] },
    /// Remove the `[lo, 1]` portion and keep `[0, lo]`.
    ShortenedEnd { intersection: [f64; 3] },
    /// Remove the interior `[lo, hi]` portion and split into `[0, lo]` and `[hi, 1]`.
    SplitMiddle {
        start_end: [f64; 3],
        end_start: [f64; 3],
    },
    /// No interior intersection boundary exists on this line segment.
    NoBoundary,
}

/// Find the intersection of two 3D line segments within `tol` (in working length units).
///
/// Returns `(s, u, point)` where `s` and `u` are parameters in `[0, 1]` on `a` and `b`.
/// Example: `segment_segment_intersection_3d([-5.0, 0.0, 3.0], [5.0, 0.0, 3.0], [0.0, -4.0, 3.0], [0.0, 4.0, 3.0], 1e-3)`.
pub fn segment_segment_intersection_3d(
    a0: [f64; 3],
    a1: [f64; 3],
    b0: [f64; 3],
    b1: [f64; 3],
    tol: f64,
) -> Option<(f64, f64, [f64; 3])> {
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
    if !(-1e-6..=1.0 + 1e-6).contains(&s) || !(-1e-6..=1.0 + 1e-6).contains(&u) {
        return None;
    }
    let s = s.clamp(0.0, 1.0);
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

/// Compute how `line_id` should be trimmed at `pick_point` against other curves in `sketch`.
///
/// Example: `plan_line_trim(&sketch, line_id, [-2.5, 0.0, 3.0], 1e-3)`.
pub fn plan_line_trim(
    sketch: &SpatialSketch,
    line_id: SketchEntityId,
    pick_point: [f64; 3],
    tol: f64,
) -> Option<SpatialLineTrimOutcome> {
    let line = sketch.line(line_id)?;
    let (a, b) = sketch.line_endpoints(line)?;
    let pick_t = project_param_on_segment(pick_point, a, b);
    let boundaries = interior_boundaries(sketch, line_id, a, b, tol);
    if boundaries.is_empty() {
        return Some(SpatialLineTrimOutcome::NoBoundary);
    }
    let lo = boundaries.iter().copied().rfind(|(t, _)| *t <= pick_t);
    let hi = boundaries.iter().copied().find(|(t, _)| *t >= pick_t);
    Some(match (lo, hi) {
        (None, Some((_, pt))) => SpatialLineTrimOutcome::ShortenedStart { intersection: pt },
        (Some((_, pt)), None) => SpatialLineTrimOutcome::ShortenedEnd { intersection: pt },
        (Some((_, p_lo)), Some((_, p_hi))) => SpatialLineTrimOutcome::SplitMiddle {
            start_end: p_lo,
            end_start: p_hi,
        },
        (None, None) => SpatialLineTrimOutcome::NoBoundary,
    })
}

impl SpatialSketch {
    /// Trim `line_id` at `pick_point` to the nearest intersecting sketch curves.
    ///
    /// Returns `Ok(None)` when the line has no interior intersection boundary.
    /// Example: `sketch.trim_line(line_id, [-2.5, 0.0, 3.0], 1e-3, || Ok(next_id()))`.
    pub fn trim_line<F>(
        &self,
        line_id: SketchEntityId,
        pick_point: [f64; 3],
        tol: f64,
        mut alloc_id: F,
    ) -> Result<Option<Self>, String>
    where
        F: FnMut() -> Result<SketchEntityId, String>,
    {
        let Some(outcome) = plan_line_trim(self, line_id, pick_point, tol) else {
            return Ok(None);
        };
        if matches!(outcome, SpatialLineTrimOutcome::NoBoundary) {
            return Ok(None);
        }
        let target = self
            .line(line_id)
            .copied()
            .ok_or_else(|| format!("spatial line {line_id:?}: not found"))?;
        let mut points = self.points.clone();
        let mut lines = self.lines.clone();
        let mut removed_endpoints = Vec::new();
        match outcome {
            SpatialLineTrimOutcome::ShortenedStart { intersection } => {
                let split_pt = find_or_insert_point(&mut points, intersection, &mut alloc_id)?;
                if let Some(slot) = lines.iter_mut().find(|l| l.id == line_id) {
                    removed_endpoints.push(slot.endpoints[0]);
                    slot.endpoints[0] = split_pt;
                }
            }
            SpatialLineTrimOutcome::ShortenedEnd { intersection } => {
                let split_pt = find_or_insert_point(&mut points, intersection, &mut alloc_id)?;
                if let Some(slot) = lines.iter_mut().find(|l| l.id == line_id) {
                    removed_endpoints.push(slot.endpoints[1]);
                    slot.endpoints[1] = split_pt;
                }
            }
            SpatialLineTrimOutcome::SplitMiddle {
                start_end,
                end_start,
            } => {
                let pt_lo = find_or_insert_point(&mut points, start_end, &mut alloc_id)?;
                let pt_hi = find_or_insert_point(&mut points, end_start, &mut alloc_id)?;
                let new_line_id = alloc_id()?;
                if let Some(slot) = lines.iter_mut().find(|l| l.id == line_id) {
                    slot.endpoints[1] = pt_lo;
                }
                lines.push(SpatialSketchLine {
                    id: new_line_id,
                    endpoints: [pt_hi, target.endpoints[1]],
                    construction: target.construction,
                });
            }
            SpatialLineTrimOutcome::NoBoundary => return Ok(None),
        }
        let length_annotations = self
            .length_annotations
            .iter()
            .copied()
            .filter(|ann| ann.line != line_id)
            .collect();
        for old_pt in removed_endpoints {
            if !self.is_point_referenced(old_pt, &lines) {
                points.retain(|pt| pt.id != old_pt);
            }
        }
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

    fn is_point_referenced(&self, pt_id: SketchEntityId, lines: &[SpatialSketchLine]) -> bool {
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
            || self.constraints.iter().any(|c| c.point == pt_id)
            || self.fix_constraints.iter().any(|c| c.entity == pt_id)
    }
}

fn interior_boundaries(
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
        if let Some((s, _, pt)) = segment_segment_intersection_3d(a, b, c, d, tol)
            && s > PARAM_EPS
            && s < 1.0 - PARAM_EPS
        {
            hits.push((s, pt));
        }
    }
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
