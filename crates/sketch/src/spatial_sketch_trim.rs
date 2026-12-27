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

/// Compute how `line_id` should be trimmed at `pick_point` against other curves in `sketch`.
///
/// Example: `plan_line_trim(&sketch, line_id, [-2.5, 0.0, 3.0], 1e-3)`.
pub fn plan_line_trim(
    sketch: &SpatialSketch,
    line_id: SketchEntityId,
    pick_point: [f64; 3],
    tol: f64,
) -> Option<SpatialLineTrimOutcome> {
    let (a, b) = sketch.line_endpoints(sketch.line(line_id)?)?;
    let pick_t = project_param_on_segment(pick_point, a, b);
    let boundaries = interior_boundaries(sketch, line_id, a, b, tol);
    Some(trim_outcome(&boundaries, pick_t))
}

fn trim_outcome(boundaries: &[(f64, [f64; 3])], pick_t: f64) -> SpatialLineTrimOutcome {
    let lo = boundaries.iter().copied().rfind(|(t, _)| *t <= pick_t);
    let hi = boundaries.iter().copied().find(|(t, _)| *t >= pick_t);
    match (lo, hi) {
        (None, Some((_, pt))) => SpatialLineTrimOutcome::ShortenedStart { intersection: pt },
        (Some((_, pt)), None) => SpatialLineTrimOutcome::ShortenedEnd { intersection: pt },
        (Some((_, start_end)), Some((_, end_start))) => SpatialLineTrimOutcome::SplitMiddle {
            start_end,
            end_start,
        },
        (None, None) => SpatialLineTrimOutcome::NoBoundary,
    }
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
        self.apply_line_trim(line_id, outcome, &mut alloc_id)
            .map(Some)
    }

    fn apply_line_trim(
        &self,
        line_id: SketchEntityId,
        outcome: SpatialLineTrimOutcome,
        alloc_id: &mut impl FnMut() -> Result<SketchEntityId, String>,
    ) -> Result<Self, String> {
        let target = self
            .line(line_id)
            .copied()
            .ok_or_else(|| format!("spatial line {line_id:?}: not found"))?;
        let mut next = self.clone();
        let removed = apply_trim_edit(&mut next, target, outcome, alloc_id)?;
        next.length_annotations.retain(|ann| ann.line != line_id);
        for old_pt in removed {
            if !self.is_point_referenced(old_pt, &next.lines) {
                next.points.retain(|pt| pt.id != old_pt);
            }
        }
        next.rebuild_core_validated()
    }

    fn is_point_referenced(&self, pt_id: SketchEntityId, lines: &[SpatialSketchLine]) -> bool {
        self.is_point_referenced_with(pt_id, lines, &self.constraints)
    }
}

fn apply_trim_edit(
    next: &mut SpatialSketch,
    target: SpatialSketchLine,
    outcome: SpatialLineTrimOutcome,
    alloc_id: &mut impl FnMut() -> Result<SketchEntityId, String>,
) -> Result<Vec<SketchEntityId>, String> {
    use SpatialLineTrimOutcome as O;
    match outcome {
        O::ShortenedStart { intersection: p } => {
            replace_trimmed_end(next, target.id, 0, p, alloc_id)
        }
        O::ShortenedEnd { intersection: p } => replace_trimmed_end(next, target.id, 1, p, alloc_id),
        O::SplitMiddle {
            start_end,
            end_start,
        } => apply_split_middle(next, target, [start_end, end_start], alloc_id),
        O::NoBoundary => Ok(Vec::new()),
    }
}

fn apply_split_middle(
    next: &mut SpatialSketch,
    target: SpatialSketchLine,
    [start_end, end_start]: [[f64; 3]; 2],
    alloc_id: &mut impl FnMut() -> Result<SketchEntityId, String>,
) -> Result<Vec<SketchEntityId>, String> {
    split_trimmed_middle(next, target, start_end, end_start, alloc_id).map(|()| Vec::new())
}

fn replace_trimmed_end(
    next: &mut SpatialSketch,
    line_id: SketchEntityId,
    end_idx: usize,
    intersection: [f64; 3],
    alloc_id: &mut impl FnMut() -> Result<SketchEntityId, String>,
) -> Result<Vec<SketchEntityId>, String> {
    let split_pt = find_or_insert_point(&mut next.points, intersection, alloc_id)?;
    let mut removed = Vec::new();
    if let Some(slot) = next.lines.iter_mut().find(|l| l.id == line_id) {
        removed.push(std::mem::replace(&mut slot.endpoints[end_idx], split_pt));
    }
    Ok(removed)
}

fn split_trimmed_middle(
    next: &mut SpatialSketch,
    target: SpatialSketchLine,
    start_end: [f64; 3],
    end_start: [f64; 3],
    alloc_id: &mut impl FnMut() -> Result<SketchEntityId, String>,
) -> Result<(), String> {
    let pt_lo = find_or_insert_point(&mut next.points, start_end, alloc_id)?;
    let pt_hi = find_or_insert_point(&mut next.points, end_start, alloc_id)?;
    let new_line_id = alloc_id()?;
    if let Some(slot) = next.lines.iter_mut().find(|l| l.id == target.id) {
        slot.endpoints[1] = pt_lo;
    }
    next.lines.push(SpatialSketchLine {
        id: new_line_id,
        endpoints: [pt_hi, target.endpoints[1]],
        construction: target.construction,
    });
    Ok(())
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
