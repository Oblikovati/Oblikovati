// SPDX-License-Identifier: GPL-2.0-only
//! Local degrees-of-freedom display indicators derived from the sketch Jacobian.
use super::entity_geometry::{self, OwnedSketchGeometry};
use super::{
    Sketch2D, SketchEntityId, SketchError, SketchMovementOptions, SketchPoint2D, grounded,
    variables::SketchVariable,
};
use crate::parameter::ParameterCollection;
use oblikovati_solve::{
    diagnostics::coordinate_freedoms,
    nonlinear::SolveError,
    residual::{ResidualEvaluation, evaluate_residuals},
};
use std::collections::BTreeSet;

/// Motion class visualized by one red freedom glyph on the active sketch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FreedomIndicatorKind {
    Translation,
    Rotation,
}

/// One freedom indicator in sketch coordinates (document working units).
#[derive(Clone, Debug, PartialEq)]
pub struct SketchFreedomIndicator {
    pub entity: SketchEntityId,
    pub kind: FreedomIndicatorKind,
    pub position: [f64; 2],
    pub axes: Vec<[f64; 2]>,
}

const ROTATION_NULLSPACE_TOLERANCE: f64 = 1e-6;

struct IndicatorCtx<'a> {
    sketch: &'a Sketch2D,
    free: &'a [bool],
    evaluated: &'a ResidualEvaluation,
    active_slots: &'a [Option<usize>],
}

type FreedomState = (ResidualEvaluation, Vec<bool>, Vec<Option<usize>>);

impl Sketch2D {
    /// Compute local translation and rotation freedom indicators for display overlays.
    /// Example: `sketch.freedom_indicators(&parameters, &anchors, Default::default())?;`.
    pub fn freedom_indicators(
        &self,
        parameters: &ParameterCollection<u64>,
        anchors: &[SketchPoint2D],
        options: SketchMovementOptions,
    ) -> Result<Vec<SketchFreedomIndicator>, SketchError> {
        let (evaluated, free, active_slots) =
            self.evaluate_freedom_state(parameters, anchors, options)?;
        let ctx = IndicatorCtx {
            sketch: self,
            free: &free,
            evaluated: &evaluated,
            active_slots: &active_slots,
        };
        collect_all_indicators(&ctx)
    }

    fn evaluate_freedom_state(
        &self,
        parameters: &ParameterCollection<u64>,
        anchors: &[SketchPoint2D],
        options: SketchMovementOptions,
    ) -> Result<FreedomState, SketchError> {
        let prepared = grounded::prepare(self, parameters, anchors)?;
        let evaluated = evaluate_residuals(&prepared.values, &prepared.blocks())
            .map_err(|cause| super::source::source_failure(&prepared.origins, cause.into()))?;
        let active_free = coordinate_freedoms(
            &evaluated,
            options.rank_tolerance,
            options.squared_freedom_tolerance,
        )
        .map_err(SolveError::from)?;
        let free = prepared.restore_freedoms(&active_free)?;
        Ok((evaluated, free, prepared.active_slots()))
    }
}

fn collect_all_indicators(
    ctx: &IndicatorCtx<'_>,
) -> Result<Vec<SketchFreedomIndicator>, SketchError> {
    let shapes = entity_geometry::catalogue(ctx.sketch);
    let (mut emitted_points, mut indicators) = (BTreeSet::new(), Vec::new());
    for id in ctx.sketch.entity_ids() {
        if let Some(&shape) = shapes.get(id) {
            collect_shape_indicators(ctx, shape, &mut emitted_points, &mut indicators)?;
        }
    }
    Ok(indicators)
}

fn collect_shape_indicators(
    ctx: &IndicatorCtx<'_>,
    shape: OwnedSketchGeometry<'_>,
    emitted_points: &mut BTreeSet<SketchEntityId>,
    indicators: &mut Vec<SketchFreedomIndicator>,
) -> Result<(), SketchError> {
    for point_id in shape.points() {
        if emitted_points.insert(point_id) {
            push_point_indicator(ctx.sketch, point_id, ctx.free, indicators)?;
        }
    }
    match shape {
        OwnedSketchGeometry::Line(line) => push_line_indicators(ctx, line, indicators),
        OwnedSketchGeometry::Circle(circle) => push_circle_indicator(ctx, circle, indicators),
        OwnedSketchGeometry::Ellipse(ellipse) => push_ellipse_indicator(ctx, ellipse, indicators),
        _ => Ok(()),
    }
}

fn push_indicator(
    indicators: &mut Vec<SketchFreedomIndicator>,
    entity: SketchEntityId,
    kind: FreedomIndicatorKind,
    position: [f64; 2],
    axes: Vec<[f64; 2]>,
) {
    indicators.push(SketchFreedomIndicator {
        entity,
        kind,
        position,
        axes,
    });
}

fn push_circle_indicator(
    ctx: &IndicatorCtx<'_>,
    circle: super::SketchCircle2D,
    out: &mut Vec<SketchFreedomIndicator>,
) -> Result<(), SketchError> {
    let col = ctx
        .sketch
        .variable_column(SketchVariable::Radius(circle.id))?;
    if !ctx.free.get(col).copied().unwrap_or(false)
        || circle.radius <= crate::tolerances::DIRECTION_TOL
    {
        return Ok(());
    }
    let c = ctx.sketch.point(circle.center)?.position;
    let pos = [c[0] + circle.radius, c[1]];
    push_translation_indicator(out, circle.id, pos, [1.0, 0.0]);
    Ok(())
}

fn push_translation_indicator(
    out: &mut Vec<SketchFreedomIndicator>,
    id: super::SketchEntityId,
    pos: [f64; 2],
    axis: [f64; 2],
) {
    push_indicator(out, id, FreedomIndicatorKind::Translation, pos, vec![axis]);
}

fn push_ellipse_indicator(
    ctx: &IndicatorCtx<'_>,
    ellipse: super::SketchEllipse2D,
    indicators: &mut Vec<SketchFreedomIndicator>,
) -> Result<(), SketchError> {
    let col = ctx.sketch.variable_column(SketchVariable::Ellipse {
        ellipse: ellipse.id(),
        component: super::ellipse::variables::EllipseComponent::Orientation,
    })?;
    if ctx.free.get(col).copied().unwrap_or(false) {
        indicators.push(SketchFreedomIndicator {
            entity: ellipse.id(),
            kind: FreedomIndicatorKind::Rotation,
            position: ctx.sketch.point(ellipse.center())?.position,
            axes: vec![[1.0, 0.0]],
        });
    }
    Ok(())
}

fn coord_columns(sketch: &Sketch2D, point: SketchEntityId) -> Result<[usize; 2], SketchError> {
    Ok([
        sketch.variable_column(SketchVariable::Coordinate { point, axis: 0 })?,
        sketch.variable_column(SketchVariable::Coordinate { point, axis: 1 })?,
    ])
}

fn push_point_indicator(
    sketch: &Sketch2D,
    point_id: SketchEntityId,
    free: &[bool],
    out: &mut Vec<SketchFreedomIndicator>,
) -> Result<(), SketchError> {
    let [cx, cy] = coord_columns(sketch, point_id)?;
    let mut axes = Vec::new();
    if free.get(cx).copied().unwrap_or(false) {
        axes.push([1.0, 0.0]);
    }
    if free.get(cy).copied().unwrap_or(false) {
        axes.push([0.0, 1.0]);
    }
    if !axes.is_empty() {
        let pos = sketch.point(point_id)?.position;
        push_indicator(out, point_id, FreedomIndicatorKind::Translation, pos, axes);
    }
    Ok(())
}

fn push_line_indicators(
    ctx: &IndicatorCtx<'_>,
    line: super::SketchLine2D,
    indicators: &mut Vec<SketchFreedomIndicator>,
) -> Result<(), SketchError> {
    let [start_id, end_id] = line.endpoints;
    let Some(frame) = line_mid_and_normal(ctx.sketch, start_id, end_id)? else {
        return Ok(());
    };
    let ([cx0, cy0], [cx1, cy1]) = (
        coord_columns(ctx.sketch, start_id)?,
        coord_columns(ctx.sketch, end_id)?,
    );
    let cols = [cx0, cy0, cx1, cy1];
    let flags = cols.map(|c| ctx.free.get(c).copied().unwrap_or(false));
    push_line_motion(ctx, line.id, frame, (cols, flags), indicators);
    Ok(())
}

fn line_mid_and_normal(
    sketch: &Sketch2D,
    start_id: SketchEntityId,
    end_id: SketchEntityId,
) -> Result<Option<[[f64; 2]; 2]>, SketchError> {
    let (p0, p1) = (
        sketch.point(start_id)?.position,
        sketch.point(end_id)?.position,
    );
    let len = (p1[0] - p0[0]).hypot(p1[1] - p0[1]);
    if !len.is_finite() || len <= crate::tolerances::DIRECTION_TOL {
        return Ok(None);
    }
    let normal = [-(p1[1] - p0[1]) / len, (p1[0] - p0[0]) / len];
    Ok(Some([
        [(p0[0] + p1[0]) * 0.5, (p0[1] + p1[1]) * 0.5],
        normal,
    ]))
}

fn push_line_motion(
    ctx: &IndicatorCtx<'_>,
    line_id: SketchEntityId,
    [mid, normal]: [[f64; 2]; 2],
    (cols, flags): ([usize; 4], [bool; 4]),
    out: &mut Vec<SketchFreedomIndicator>,
) {
    if line_can_translate_along_normal(normal, flags) {
        let kind = FreedomIndicatorKind::Translation;
        push_indicator(out, line_id, kind, mid, vec![normal]);
    }
    let rot = line_rotation_deltas(cols, flags, normal);
    if !rot.is_empty() && is_nullspace_direction(ctx.evaluated, ctx.active_slots, &rot) {
        let kind = FreedomIndicatorKind::Rotation;
        push_indicator(out, line_id, kind, mid, vec![normal]);
    }
}

fn line_can_translate_along_normal(normal: [f64; 2], [f0x, f0y, f1x, f1y]: [bool; 4]) -> bool {
    let tol = crate::tolerances::GEOMETRIC_COINCIDENCE_TOL;
    (normal[0].abs() > tol && (f0x || f1x)) || (normal[1].abs() > tol && (f0y || f1y))
}

fn line_rotation_deltas(
    [cx0, cy0, cx1, cy1]: [usize; 4],
    [f0x, f0y, f1x, f1y]: [bool; 4],
    normal: [f64; 2],
) -> Vec<(usize, f64)> {
    if !f0x && !f0y && (f1x || f1y) {
        vec![(cx1, normal[0]), (cy1, normal[1])]
    } else if !f1x && !f1y && (f0x || f0y) {
        vec![(cx0, normal[0]), (cy0, normal[1])]
    } else if f0x || f0y || f1x || f1y {
        vec![
            (cx0, normal[0]),
            (cy0, normal[1]),
            (cx1, -normal[0]),
            (cy1, -normal[1]),
        ]
    } else {
        Vec::new()
    }
}

fn is_nullspace_direction(
    evaluated: &ResidualEvaluation,
    active_slots: &[Option<usize>],
    deltas: &[(usize, f64)],
) -> bool {
    let Some(active) = map_active_deltas(active_slots, deltas) else {
        return false;
    };
    evaluated
        .jacobian()
        .iter()
        .all(|row| row_orthogonal(row, &active))
}

fn map_active_deltas(
    active_slots: &[Option<usize>],
    deltas: &[(usize, f64)],
) -> Option<Vec<(usize, f64)>> {
    let mut active = Vec::with_capacity(deltas.len());
    for &(col, delta) in deltas {
        if delta.abs() <= crate::tolerances::PARAMETRIC_TOL {
            continue;
        }
        let slot = (*active_slots.get(col)?)?;
        active.push((slot, delta));
    }
    (!active.is_empty()).then_some(active)
}

fn row_orthogonal(row: &[f64], active: &[(usize, f64)]) -> bool {
    let norm_sq: f64 = row.iter().map(|v| v * v).sum();
    if norm_sq <= crate::tolerances::SQUARED_PARAMETRIC_TOL {
        return true;
    }
    let dot: f64 = active
        .iter()
        .filter_map(|&(slot, d)| row.get(slot).map(|v| v * d))
        .sum();
    dot.abs() <= ROTATION_NULLSPACE_TOLERANCE * norm_sq.sqrt()
}

#[cfg(test)]
#[path = "freedom_indicators_tests.rs"]
mod tests;
