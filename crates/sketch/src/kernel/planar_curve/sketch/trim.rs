// SPDX-License-Identifier: GPL-2.0-only
//! Geometric trim planning for 2D sketch curves using Martensite planar intersections.
use super::edit_support::{
    ANGLE_TOLERANCE, ArcFrame, LineFrame, PARAM_TOLERANCE, bracket_cyclic, bracket_interval,
    circle_hit_angles, circle_point_at, dedup_cyclic_angles, dedup_sorted, default_edit_options,
    normalized_angle,
};
use super::{SketchCurveFailure, SketchIntersectionOptionsV1};
use crate::sketch::{
    OwnedSketchGeometry, Sketch2D, SketchArc2D, SketchCircle2D, SketchEntityId, SketchLine2D,
    SketchLineEnd, SketchTrimEdit,
};

/// Default intersection tolerances for interactive sketch curve trimming.
pub fn default_trim_options() -> SketchIntersectionOptionsV1 {
    default_edit_options()
}

/// Plan a trim edit for the picked portion of a sketch curve, or `None` when no boundary splits it.
/// Example: `plan_sketch_trim(&sketch, curve, pick, default_trim_options())?;`.
pub fn plan_sketch_trim(
    sketch: &Sketch2D,
    entity: SketchEntityId,
    pick: [f64; 2],
    options: SketchIntersectionOptionsV1,
) -> Result<Option<SketchTrimEdit>, SketchCurveFailure> {
    let index = sketch.read_index();
    let geometry = index
        .entity(entity)
        .map_err(|cause| SketchCurveFailure::model(entity, cause))?;
    match geometry {
        OwnedSketchGeometry::Line(line) => plan_line_trim(sketch, line, pick, options),
        OwnedSketchGeometry::Circle(circle) => plan_circle_trim(sketch, circle, pick, options),
        OwnedSketchGeometry::Arc(arc) => plan_arc_trim(sketch, arc, pick, options),
        _ => Ok(None),
    }
}

fn plan_line_trim(
    sketch: &Sketch2D,
    line: SketchLine2D,
    pick: [f64; 2],
    options: SketchIntersectionOptionsV1,
) -> Result<Option<SketchTrimEdit>, SketchCurveFailure> {
    let Some(frame) = LineFrame::resolve(sketch, line)? else {
        return Ok(None);
    };
    let splits = frame.interior_splits(sketch, line.id, options)?;
    if splits.is_empty() {
        return Ok(None);
    }
    let (low, high) = bracket_interval(
        0.0,
        frame.length,
        &splits,
        frame.project(pick).clamp(0.0, frame.length),
    );
    Ok(Some(line_trim_edit(line.id, &frame, low, high)))
}

fn line_trim_edit(line: SketchEntityId, frame: &LineFrame, low: f64, high: f64) -> SketchTrimEdit {
    if low <= PARAM_TOLERANCE {
        SketchTrimEdit::ShortenLine {
            line,
            end: SketchLineEnd::First,
            position: frame.point_at(high),
        }
    } else if high >= frame.length - PARAM_TOLERANCE {
        SketchTrimEdit::ShortenLine {
            line,
            end: SketchLineEnd::Last,
            position: frame.point_at(low),
        }
    } else {
        SketchTrimEdit::SplitRemoveLine {
            line,
            gap: [frame.point_at(low), frame.point_at(high)],
        }
    }
}

fn plan_circle_trim(
    sketch: &Sketch2D,
    circle: SketchCircle2D,
    pick: [f64; 2],
    options: SketchIntersectionOptionsV1,
) -> Result<Option<SketchTrimEdit>, SketchCurveFailure> {
    let (center, mut angles) = circle_hit_angles(sketch, circle, options)?;
    dedup_cyclic_angles(&mut angles, ANGLE_TOLERANCE);
    if angles.len() < 2 {
        return Ok(None);
    }
    let pick_angle = normalized_angle(center, pick);
    let (remove_start, remove_end) = bracket_cyclic(&angles, pick_angle);
    Ok(Some(SketchTrimEdit::CircleToArc {
        circle: circle.id,
        start: circle_point_at(center, circle.radius, remove_end),
        end: circle_point_at(center, circle.radius, remove_start),
        counter_clockwise: true,
    }))
}

fn plan_arc_trim(
    sketch: &Sketch2D,
    arc: SketchArc2D,
    pick: [f64; 2],
    options: SketchIntersectionOptionsV1,
) -> Result<Option<SketchTrimEdit>, SketchCurveFailure> {
    let Some(frame) = ArcFrame::resolve(sketch, arc)? else {
        return Ok(None);
    };
    let mut splits = frame.interior_hits(sketch, arc.id, options)?;
    dedup_sorted(&mut splits, ANGLE_TOLERANCE);
    if splits.is_empty() {
        return Ok(None);
    }
    let (low, high) = bracket_interval(
        0.0,
        frame.span,
        &splits,
        frame.tau(pick).clamp(0.0, frame.span),
    );
    Ok(Some(arc_trim_edit(arc.id, &frame, low, high)))
}

fn arc_trim_edit(arc: SketchEntityId, frame: &ArcFrame, low: f64, high: f64) -> SketchTrimEdit {
    if low <= ANGLE_TOLERANCE {
        SketchTrimEdit::ShortenArc {
            arc,
            replace_start: true,
            position: frame.point_at_tau(high),
        }
    } else if high >= frame.span - ANGLE_TOLERANCE {
        SketchTrimEdit::ShortenArc {
            arc,
            replace_start: false,
            position: frame.point_at_tau(low),
        }
    } else {
        SketchTrimEdit::SplitRemoveArc {
            arc,
            gap: [frame.point_at_tau(low), frame.point_at_tau(high)],
        }
    }
}

#[cfg(test)]
#[path = "trim_tests.rs"]
mod tests;
