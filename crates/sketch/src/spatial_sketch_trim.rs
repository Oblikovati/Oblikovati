// SPDX-License-Identifier: GPL-2.0-only
//! 3D spatial sketch curve trimming against intersecting sketch curves.
use super::edit_helpers::{find_or_insert_point, project_param_on_segment};
use super::{SpatialSketch, SpatialSketchLine};
use crate::sketch::SketchEntityId;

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
    super::edit_helpers::line_segment_intersection_3d(a0, a1, b0, b1, tol, false)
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
        let mut next = self.clone();
        next.points = points;
        next.lines = lines;
        next.length_annotations = length_annotations;
        Ok(Some(next.rebuild_core_validated()?))
    }

    fn is_point_referenced(&self, pt_id: SketchEntityId, lines: &[SpatialSketchLine]) -> bool {
        self.is_point_referenced_with(pt_id, lines, &self.constraints)
    }
}

fn interior_boundaries(
    sketch: &SpatialSketch,
    line_id: SketchEntityId,
    a: [f64; 3],
    b: [f64; 3],
    tol: f64,
) -> Vec<(f64, [f64; 3])> {
    use super::edit_helpers::{dedup_param_hits, interior_line_hits};
    dedup_param_hits(interior_line_hits(sketch, line_id, a, b, tol))
}
