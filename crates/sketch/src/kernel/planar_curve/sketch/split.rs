// SPDX-License-Identifier: GPL-2.0-only
//! Geometric split planning for 2D sketch curves using Martensite planar intersections.
use super::edit_support::{
    ANGLE_TOLERANCE, ArcFrame, LineFrame, PARAM_TOLERANCE, bracket_cyclic, bracket_interval,
    circle_hit_angles, circle_point_at, dedup_cyclic_angles, dedup_sorted, default_edit_options,
    normalized_angle,
};
use super::{SketchCurveFailure, SketchIntersectionOptionsV1};
use crate::sketch::{
    OwnedSketchGeometry, Sketch2D, SketchArc2D, SketchCircle2D, SketchEntityId, SketchLine2D,
    SketchSplitEdit,
};

/// Planned split mutation together with its visible split marker positions.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchSplitPlan {
    pub edit: SketchSplitEdit,
    pub markers: Vec<[f64; 2]>,
}

/// Default intersection tolerances for interactive sketch curve splitting.
pub fn default_split_options() -> SketchIntersectionOptionsV1 {
    default_edit_options()
}

/// Plan a split edit for the picked portion of a sketch curve, or `None` when not splittable.
/// Example: `plan_sketch_split(&sketch, curve, pick, default_split_options())?;`.
pub fn plan_sketch_split(
    sketch: &Sketch2D,
    entity: SketchEntityId,
    pick: [f64; 2],
    options: SketchIntersectionOptionsV1,
) -> Result<Option<SketchSplitPlan>, SketchCurveFailure> {
    let index = sketch.read_index();
    let geometry = index
        .entity(entity)
        .map_err(|cause| SketchCurveFailure::model(entity, cause))?;
    match geometry {
        OwnedSketchGeometry::Line(line) => plan_line_split(sketch, line, pick, options),
        OwnedSketchGeometry::Circle(circle) => plan_circle_split(sketch, circle, pick, options),
        OwnedSketchGeometry::Arc(arc) => plan_arc_split(sketch, arc, pick, options),
        _ => Ok(None),
    }
}

fn independent_points(sketch: &Sketch2D) -> Vec<[f64; 2]> {
    let index = sketch.read_index();
    index
        .entity_ids()
        .iter()
        .copied()
        .filter_map(|id| match index.entity(id) {
            Ok(OwnedSketchGeometry::Point(point)) => Some(point.position),
            _ => None,
        })
        .collect()
}

fn plan_line_split(
    sketch: &Sketch2D,
    line: SketchLine2D,
    pick: [f64; 2],
    options: SketchIntersectionOptionsV1,
) -> Result<Option<SketchSplitPlan>, SketchCurveFailure> {
    let Some(frame) = LineFrame::resolve(sketch, line)? else {
        return Ok(None);
    };
    let splits = collect_line_splits(sketch, line.id, &frame, options)?;
    let pick_t = frame.project(pick).clamp(0.0, frame.length);
    if splits.is_empty() {
        return Ok(split_line_at_pick(line.id, &frame, pick_t));
    }
    let cuts = interval_cuts(0.0, frame.length, &splits, pick_t, PARAM_TOLERANCE)
        .into_iter()
        .map(|t| frame.point_at(t))
        .collect::<Vec<_>>();
    Ok(line_split_plan(line.id, cuts))
}

fn collect_line_splits(
    sketch: &Sketch2D,
    line_id: SketchEntityId,
    frame: &LineFrame,
    options: SketchIntersectionOptionsV1,
) -> Result<Vec<f64>, SketchCurveFailure> {
    let mut splits = frame.interior_splits(sketch, line_id, options)?;
    collect_line_point_splits(
        sketch,
        frame,
        options.maximum_endpoint_residual,
        &mut splits,
    );
    dedup_sorted(&mut splits, PARAM_TOLERANCE);
    Ok(splits)
}

fn collect_line_point_splits(
    sketch: &Sketch2D,
    frame: &LineFrame,
    tol: f64,
    splits: &mut Vec<f64>,
) {
    for pt in independent_points(sketch) {
        let t = frame.project(pt);
        if t > PARAM_TOLERANCE && t < frame.length - PARAM_TOLERANCE && frame.perp(pt) <= tol {
            splits.push(t);
        }
    }
}

fn split_line_at_pick(
    line: SketchEntityId,
    frame: &LineFrame,
    pick_t: f64,
) -> Option<SketchSplitPlan> {
    (pick_t > PARAM_TOLERANCE && pick_t < frame.length - PARAM_TOLERANCE)
        .then(|| line_split_plan(line, vec![frame.point_at(pick_t)]))
        .flatten()
}

fn line_split_plan(line: SketchEntityId, cuts: Vec<[f64; 2]>) -> Option<SketchSplitPlan> {
    (!cuts.is_empty()).then(|| SketchSplitPlan {
        edit: SketchSplitEdit::SplitLine {
            line,
            cuts: cuts.clone(),
        },
        markers: cuts,
    })
}

fn interval_cuts(start: f64, end: f64, splits: &[f64], pick: f64, tol: f64) -> Vec<f64> {
    let (low, high) = bracket_interval(start, end, splits, pick);
    let mut cuts = Vec::with_capacity(2);
    if low > start + tol {
        cuts.push(low);
    }
    if high < end - tol {
        cuts.push(high);
    }
    cuts
}

fn plan_circle_split(
    sketch: &Sketch2D,
    circle: SketchCircle2D,
    pick: [f64; 2],
    options: SketchIntersectionOptionsV1,
) -> Result<Option<SketchSplitPlan>, SketchCurveFailure> {
    let (center, angles) = collect_circle_split_angles(sketch, circle, options)?;
    if angles.len() < 2 {
        return Ok(None);
    }
    let (a0, a1) = bracket_cyclic(&angles, normalized_angle(center, pick));
    let p0 = circle_point_at(center, circle.radius, a0);
    let p1 = circle_point_at(center, circle.radius, a1);
    Ok(Some(circle_split_plan(circle.id, p0, p1)))
}

fn collect_circle_split_angles(
    sketch: &Sketch2D,
    circle: SketchCircle2D,
    options: SketchIntersectionOptionsV1,
) -> Result<([f64; 2], Vec<f64>), SketchCurveFailure> {
    let (center, mut angles) = circle_hit_angles(sketch, circle, options)?;
    let tol = options.maximum_endpoint_residual;
    collect_circle_point_angles(sketch, center, circle.radius, tol, &mut angles);
    dedup_cyclic_angles(&mut angles, ANGLE_TOLERANCE);
    Ok((center, angles))
}

fn circle_split_plan(circle: SketchEntityId, p0: [f64; 2], p1: [f64; 2]) -> SketchSplitPlan {
    SketchSplitPlan {
        edit: SketchSplitEdit::SplitCircle {
            circle,
            cuts: [p0, p1],
        },
        markers: vec![p0, p1],
    }
}

fn collect_circle_point_angles(
    sketch: &Sketch2D,
    center: [f64; 2],
    radius: f64,
    tol: f64,
    angles: &mut Vec<f64>,
) {
    for point in independent_points(sketch) {
        if ((point[0] - center[0]).hypot(point[1] - center[1]) - radius).abs() <= tol {
            angles.push(normalized_angle(center, point));
        }
    }
}

fn plan_arc_split(
    sketch: &Sketch2D,
    arc: SketchArc2D,
    pick: [f64; 2],
    options: SketchIntersectionOptionsV1,
) -> Result<Option<SketchSplitPlan>, SketchCurveFailure> {
    let Some(frame) = ArcFrame::resolve(sketch, arc)? else {
        return Ok(None);
    };
    let splits = collect_arc_splits(sketch, arc.id, &frame, options)?;
    if splits.is_empty() {
        return Ok(None);
    }
    let pick_tau = frame.tau(pick).clamp(0.0, frame.span);
    let cuts = interval_cuts(0.0, frame.span, &splits, pick_tau, ANGLE_TOLERANCE)
        .into_iter()
        .map(|tau| frame.point_at_tau(tau))
        .collect();
    Ok(arc_split_plan(arc.id, cuts))
}

fn collect_arc_splits(
    sketch: &Sketch2D,
    arc_id: SketchEntityId,
    frame: &ArcFrame,
    options: SketchIntersectionOptionsV1,
) -> Result<Vec<f64>, SketchCurveFailure> {
    let mut splits = frame.interior_hits(sketch, arc_id, options)?;
    collect_arc_point_splits(
        sketch,
        frame,
        options.maximum_endpoint_residual,
        &mut splits,
    );
    dedup_sorted(&mut splits, ANGLE_TOLERANCE);
    Ok(splits)
}

fn arc_split_plan(arc: SketchEntityId, cuts: Vec<[f64; 2]>) -> Option<SketchSplitPlan> {
    (!cuts.is_empty()).then(|| SketchSplitPlan {
        edit: SketchSplitEdit::SplitArc {
            arc,
            cuts: cuts.clone(),
        },
        markers: cuts,
    })
}

fn collect_arc_point_splits(sketch: &Sketch2D, frame: &ArcFrame, tol: f64, splits: &mut Vec<f64>) {
    for point in independent_points(sketch) {
        if ((point[0] - frame.center[0]).hypot(point[1] - frame.center[1]) - frame.radius).abs()
            <= tol
        {
            let tau = frame.tau(point);
            if tau > ANGLE_TOLERANCE && tau < frame.span - ANGLE_TOLERANCE {
                splits.push(tau);
            }
        }
    }
}

#[cfg(test)]
#[path = "split_tests.rs"]
mod tests;
