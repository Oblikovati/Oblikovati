// SPDX-License-Identifier: GPL-2.0-only
//! Geometric extend planning for 2D sketch curves using Martensite planar intersections.
use super::edit_support::{
    ANGLE_TOLERANCE, ArcFrame, LineFrame, PARAM_TOLERANCE, circle_point_at, default_edit_options,
    intersect_against_targets, normalized_angle, segment_targets, sweep_delta,
};
use super::{SketchCurveFailure, SketchIntersectionOptionsV1, SketchLineDomain, shape};
use crate::kernel::planar_curve::{PlanarConicFrame, PlanarCurveDefinition, PlanarGeometry};
use crate::sketch::{
    OwnedSketchGeometry, Sketch2D, SketchArc2D, SketchEntityId, SketchExtendEdit, SketchLine2D,
    SketchLineEnd,
};
use std::f64::consts::TAU;

/// Default intersection tolerances for interactive sketch curve extension.
pub fn default_extend_options() -> SketchIntersectionOptionsV1 {
    default_edit_options()
}

/// Plan an extend edit for the picked end of a sketch curve, or `None` when no boundary is hit.
/// Example: `plan_sketch_extend(&sketch, curve, pick, default_extend_options())?;`.
pub fn plan_sketch_extend(
    sketch: &Sketch2D,
    entity: SketchEntityId,
    pick: [f64; 2],
    options: SketchIntersectionOptionsV1,
) -> Result<Option<SketchExtendEdit>, SketchCurveFailure> {
    let index = sketch.read_index();
    let geometry = index
        .entity(entity)
        .map_err(|cause| SketchCurveFailure::model(entity, cause))?;
    match geometry {
        OwnedSketchGeometry::Line(line) => plan_line_extend(sketch, line, pick, options),
        OwnedSketchGeometry::Arc(arc) => plan_arc_extend(sketch, arc, pick, options),
        _ => Ok(None),
    }
}

fn plan_line_extend(
    sketch: &Sketch2D,
    line: SketchLine2D,
    pick: [f64; 2],
    options: SketchIntersectionOptionsV1,
) -> Result<Option<SketchExtendEdit>, SketchCurveFailure> {
    let Some(frame) = LineFrame::resolve(sketch, line)? else {
        return Ok(None);
    };
    let extend_last = frame.project(pick) >= frame.length * 0.5;
    let hits = line_support_hits(sketch, line.id, options)?;
    let t = best_line_extend_t(&frame, hits, extend_last);
    Ok(t.map(|t| line_extend_edit(line.id, &frame, t, extend_last)))
}

fn line_extend_edit(
    line: SketchEntityId,
    frame: &LineFrame,
    t: f64,
    extend_last: bool,
) -> SketchExtendEdit {
    let end = if extend_last {
        SketchLineEnd::Last
    } else {
        SketchLineEnd::First
    };
    SketchExtendEdit::ExtendLine {
        line,
        end,
        position: frame.point_at(t),
    }
}

fn line_support_hits(
    sketch: &Sketch2D,
    line_id: SketchEntityId,
    options: SketchIntersectionOptionsV1,
) -> Result<Vec<[f64; 2]>, SketchCurveFailure> {
    let index = sketch.read_index();
    let tol = options.maximum_endpoint_residual;
    let support = shape::resolve(&index, line_id, SketchLineDomain::Support, tol)?;
    let targets = segment_targets(&index, line_id, tol)?;
    intersect_against_targets(&support.definition, &targets, options)
}

fn best_line_extend_t(frame: &LineFrame, hits: Vec<[f64; 2]>, extend_last: bool) -> Option<f64> {
    if extend_last {
        hits.into_iter()
            .map(|p| frame.project(p))
            .filter(|t| *t > frame.length + PARAM_TOLERANCE)
            .min_by(f64::total_cmp)
    } else {
        hits.into_iter()
            .map(|p| frame.project(p))
            .filter(|t| *t < -PARAM_TOLERANCE)
            .max_by(f64::total_cmp)
    }
}

fn plan_arc_extend(
    sketch: &Sketch2D,
    arc: SketchArc2D,
    pick: [f64; 2],
    options: SketchIntersectionOptionsV1,
) -> Result<Option<SketchExtendEdit>, SketchCurveFailure> {
    let Some(frame) = ArcFrame::resolve(sketch, arc)? else {
        return Ok(None);
    };
    if frame.span >= TAU - ANGLE_TOLERANCE {
        return Ok(None);
    }
    let replace_start = extend_arc_start(&frame, pick);
    let hits = arc_support_hits(sketch, arc.id, &frame, options)?;
    let delta = best_arc_extend_delta(&frame, arc.counter_clockwise, hits, replace_start);
    Ok(delta.map(|d| arc_extend_edit(arc.id, &frame, replace_start, d)))
}

fn arc_extend_edit(
    arc: SketchEntityId,
    frame: &ArcFrame,
    replace_start: bool,
    delta: f64,
) -> SketchExtendEdit {
    let new_angle = arc_extended_angle(frame, replace_start, delta);
    let position = circle_point_at(frame.center, frame.radius, new_angle);
    SketchExtendEdit::ExtendArc {
        arc,
        replace_start,
        position,
    }
}

fn extend_arc_start(frame: &ArcFrame, pick: [f64; 2]) -> bool {
    let pick_tau = frame.tau(pick);
    if pick_tau <= frame.span {
        pick_tau < frame.span * 0.5
    } else {
        (TAU - pick_tau) < (pick_tau - frame.span)
    }
}

fn arc_support_hits(
    sketch: &Sketch2D,
    arc_id: SketchEntityId,
    frame: &ArcFrame,
    options: SketchIntersectionOptionsV1,
) -> Result<Vec<[f64; 2]>, SketchCurveFailure> {
    let index = sketch.read_index();
    let targets = segment_targets(&index, arc_id, options.maximum_endpoint_residual)?;
    intersect_against_targets(&arc_support_circle(frame), &targets, options)
}

fn arc_extended_angle(frame: &ArcFrame, replace_start: bool, delta: f64) -> f64 {
    if replace_start {
        frame.start_angle - frame.sign() * delta
    } else {
        frame.end_angle + frame.sign() * delta
    }
}

fn arc_support_circle(frame: &ArcFrame) -> PlanarCurveDefinition {
    PlanarCurveDefinition {
        geometry: PlanarGeometry::Circle {
            frame: PlanarConicFrame {
                center: frame.center,
                axis: [1.0, 0.0],
                counterclockwise: true,
            },
            radius: frame.radius,
        },
        bounds: None,
        left_offset: 0.0,
    }
}

fn best_arc_extend_delta(
    frame: &ArcFrame,
    ccw: bool,
    hits: Vec<[f64; 2]>,
    replace_start: bool,
) -> Option<f64> {
    hits.into_iter()
        .map(|hit| {
            let angle = normalized_angle(frame.center, hit);
            if replace_start {
                sweep_delta(frame.start_angle, angle, !ccw)
            } else {
                sweep_delta(frame.end_angle, angle, ccw)
            }
        })
        .filter(|delta| *delta > ANGLE_TOLERANCE && frame.span + *delta < TAU - ANGLE_TOLERANCE)
        .min_by(f64::total_cmp)
}

#[cfg(test)]
#[path = "extend_tests.rs"]
mod tests;
