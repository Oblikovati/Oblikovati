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
    let (a, b) = sketch.line_endpoints(sketch.line(line_id)?)?;
    let extend_end = project_param_on_segment(pick_point, a, b) >= 0.5;
    let (origin, end) = if extend_end { (a, b) } else { (b, a) };
    let hit = nearest_boundary(sketch, line_id, origin, end, tol);
    Some(build_extend_outcome(extend_end, hit))
}

fn build_extend_outcome(
    extend_end: bool,
    hit: Option<([f64; 3], SketchEntityId)>,
) -> SpatialLineExtendOutcome {
    let Some((intersection, boundary_line)) = hit else {
        return SpatialLineExtendOutcome::NoBoundary;
    };
    if extend_end {
        SpatialLineExtendOutcome::ExtendEnd {
            intersection,
            boundary_line,
        }
    } else {
        SpatialLineExtendOutcome::ExtendStart {
            intersection,
            boundary_line,
        }
    }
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
        let Some(target) = plan_line_extend(self, line_id, pick_point, tol).and_then(extend_target)
        else {
            return Ok(None);
        };
        let next = self.apply_line_extend(line_id, target, &mut alloc_id)?;
        Ok(Some(next.rebuild_core_validated()?))
    }

    fn apply_line_extend(
        &self,
        line_id: SketchEntityId,
        (endpoint_idx, intersection, boundary_line): (usize, [f64; 3], SketchEntityId),
        alloc_id: &mut impl FnMut() -> Result<SketchEntityId, String>,
    ) -> Result<Self, String> {
        let mut next = self.clone();
        let new_pt = find_or_insert_point(&mut next.points, intersection, alloc_id)?;
        let old_pt = replace_line_end(&mut next.lines, line_id, endpoint_idx, new_pt)?;
        ensure_boundary_coincident(&mut next.constraints, new_pt, boundary_line, alloc_id)?;
        if !self.is_point_referenced_with(old_pt, &next.lines, &next.constraints) {
            next.points.retain(|pt| pt.id != old_pt);
        }
        next.length_annotations.retain(|ann| ann.line != line_id);
        Ok(next)
    }
}

fn replace_line_end(
    lines: &mut [super::SpatialSketchLine],
    line_id: SketchEntityId,
    endpoint_idx: usize,
    new_pt: SketchEntityId,
) -> Result<SketchEntityId, String> {
    let slot = lines
        .iter_mut()
        .find(|l| l.id == line_id)
        .ok_or_else(|| format!("spatial line {line_id:?}: not found"))?;
    Ok(std::mem::replace(&mut slot.endpoints[endpoint_idx], new_pt))
}

fn extend_target(outcome: SpatialLineExtendOutcome) -> Option<(usize, [f64; 3], SketchEntityId)> {
    match outcome {
        SpatialLineExtendOutcome::ExtendStart {
            intersection,
            boundary_line,
        } => Some((0, intersection, boundary_line)),
        SpatialLineExtendOutcome::ExtendEnd {
            intersection,
            boundary_line,
        } => Some((1, intersection, boundary_line)),
        SpatialLineExtendOutcome::NoBoundary => None,
    }
}

fn ensure_boundary_coincident(
    constraints: &mut Vec<SpatialSketchCoincident>,
    new_pt: SketchEntityId,
    boundary_line: SketchEntityId,
    alloc_id: &mut impl FnMut() -> Result<SketchEntityId, String>,
) -> Result<(), String> {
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
    Ok(())
}

fn nearest_boundary(
    sketch: &SpatialSketch,
    line_id: SketchEntityId,
    origin: [f64; 3],
    end: [f64; 3],
    tol: f64,
) -> Option<([f64; 3], SketchEntityId)> {
    sketch
        .lines()
        .iter()
        .filter(|other| other.id != line_id)
        .filter_map(|other| {
            let (c, d) = sketch.line_endpoints(other)?;
            let (s, _, pt) = ray_segment_intersection_3d(origin, end, c, d, tol)?;
            Some((s, pt, other.id))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, pt, boundary_id)| (pt, boundary_id))
}
