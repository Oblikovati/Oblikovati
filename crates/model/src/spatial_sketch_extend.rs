// SPDX-License-Identifier: GPL-2.0-only
//! 3D spatial sketch curve extension to intersecting sketch curves.
use super::edit_helpers::{find_or_insert_point, project_param_on_segment};
use super::{SpatialSketch, SpatialSketchCoincident};
use crate::sketch::SketchEntityId;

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
    super::edit_helpers::line_segment_intersection_3d(ray_origin, ray_end, b0, b1, tol, true)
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
        if !self.is_point_referenced_with(old_pt, &lines, &constraints) {
            points.retain(|pt| pt.id != old_pt);
        }
        let mut next = self.clone();
        next.points = points;
        next.lines = lines;
        next.constraints = constraints;
        next.length_annotations.retain(|ann| ann.line != line_id);
        Ok(Some(next.rebuild_core_validated()?))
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
