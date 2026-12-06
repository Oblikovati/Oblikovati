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
    let index = sketch.read_index();
    let support = shape::resolve(
        &index,
        line.id,
        SketchLineDomain::Support,
        options.maximum_endpoint_residual,
    )?;
    let targets = segment_targets(&index, line.id, options.maximum_endpoint_residual)?;
    let hits = intersect_against_targets(&support.definition, &targets, options)?;
    let best_t = if extend_last {
        hits.into_iter()
            .map(|p| frame.project(p))
            .filter(|t| *t > frame.length + PARAM_TOLERANCE)
            .min_by(f64::total_cmp)
    } else {
        hits.into_iter()
            .map(|p| frame.project(p))
            .filter(|t| *t < -PARAM_TOLERANCE)
            .max_by(f64::total_cmp)
    };
    let Some(t) = best_t else {
        return Ok(None);
    };
    Ok(Some(SketchExtendEdit::ExtendLine {
        line: line.id,
        end: if extend_last {
            SketchLineEnd::Last
        } else {
            SketchLineEnd::First
        },
        position: frame.point_at(t),
    }))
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
    let pick_tau = frame.tau(pick);
    let replace_start = if pick_tau <= frame.span {
        pick_tau < frame.span * 0.5
    } else {
        (TAU - pick_tau) < (pick_tau - frame.span)
    };
    let support = PlanarCurveDefinition {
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
    };
    let index = sketch.read_index();
    let targets = segment_targets(&index, arc.id, options.maximum_endpoint_residual)?;
    let hits = intersect_against_targets(&support, &targets, options)?;
    let best_delta = hits
        .into_iter()
        .map(|hit| {
            let angle = normalized_angle(frame.center, hit);
            if replace_start {
                sweep_delta(frame.start_angle, angle, !arc.counter_clockwise)
            } else {
                sweep_delta(frame.end_angle, angle, arc.counter_clockwise)
            }
        })
        .filter(|delta| *delta > ANGLE_TOLERANCE && frame.span + *delta < TAU - ANGLE_TOLERANCE)
        .min_by(f64::total_cmp);
    let Some(delta) = best_delta else {
        return Ok(None);
    };
    let new_angle = if replace_start {
        frame.start_angle - frame.sign() * delta
    } else {
        frame.end_angle + frame.sign() * delta
    };
    Ok(Some(SketchExtendEdit::ExtendArc {
        arc: arc.id,
        replace_start,
        position: circle_point_at(frame.center, frame.radius, new_angle),
    }))
}

#[cfg(test)]
#[path = "extend_tests.rs"]
mod tests;
