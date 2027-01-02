// SPDX-License-Identifier: GPL-2.0-only
//! Fit-point markers and tangent handle graphics for planar interpolation splines (#4308).

use super::display::SketchDrawCtx;
use super::types::{
    SketchLineStyle, SketchPointStyle, SketchRenderItem, SketchRenderPrimitive,
    ViewportSketchDisplay,
};
use crate::kernel::planar_curve::sketch::natural_fit_tangent;
use crate::sketch::{SketchSpline2D, SketchSplineKind};
use oblikovati_api::types::Rgba;

const MIN_TANGENT_LENGTH: f64 = 1e-12; // tol:parametric
const MIN_HANDLE_RING_RADIUS: f64 = 1e-6; // tol:parametric

pub(super) fn append_spline_handles(ctx: &mut SketchDrawCtx<'_>) {
    for spline in ctx.sketch.geometry.splines() {
        if !matches!(spline.kind(), SketchSplineKind::Fit { .. }) {
            continue;
        }
        append_fit_points(ctx, spline);
        if ctx.selected.spline_handles_hidden {
            continue;
        }
        append_active_handles(ctx, spline);
        append_selected_inactive_handles(ctx, spline);
    }
}

fn append_fit_points(ctx: &mut SketchDrawCtx<'_>, spline: &SketchSpline2D) {
    for &point_id in spline.points() {
        let Ok(point) = ctx.sketch.geometry.point(point_id) else {
            continue;
        };
        let selected = ctx
            .selected
            .entities
            .contains(&(ctx.sketch.sketch, point_id));
        let color = if selected {
            &ctx.palette.selected
        } else {
            &ctx.palette.geometry
        };
        ctx.batch
            .items
            .push(transient_dot(ctx.sketch, point.position, color));
    }
}

fn append_active_handles(ctx: &mut SketchDrawCtx<'_>, spline: &SketchSpline2D) {
    for handle in ctx.sketch.geometry.spline_handles() {
        if handle.parent() == spline.id() {
            append_active_handle(ctx, spline, handle);
        }
    }
}

fn append_active_handle(
    ctx: &mut SketchDrawCtx<'_>,
    spline: &SketchSpline2D,
    handle: &crate::sketch::SketchSplineHandle2D,
) {
    let Some((fit, end)) = active_handle_points(ctx.sketch, spline, handle) else {
        return;
    };
    let key = (ctx.sketch.sketch, spline.id(), handle.fit_index());
    let color = handle_color(ctx, ctx.selected.spline_handles.contains(&key));
    let opp = [2.0 * fit[0] - end[0], 2.0 * fit[1] - end[1]];
    push_handle_graphics(ctx, fit, opp, end, &color);
}

fn active_handle_points(
    sketch: &ViewportSketchDisplay,
    spline: &SketchSpline2D,
    handle: &crate::sketch::SketchSplineHandle2D,
) -> Option<([f64; 2], [f64; 2])> {
    let fit_id = *spline.points().get(handle.fit_index())?;
    let fit = sketch.geometry.point(fit_id).ok()?.position;
    let end = sketch.geometry.point(handle.end()).ok()?.position;
    Some((fit, end))
}

fn handle_color(ctx: &SketchDrawCtx<'_>, selected: bool) -> Rgba {
    if selected {
        ctx.palette.selected.clone()
    } else {
        ctx.palette.geometry.clone()
    }
}

fn append_selected_inactive_handles(ctx: &mut SketchDrawCtx<'_>, spline: &SketchSpline2D) {
    let positions: Vec<[f64; 2]> = spline
        .points()
        .iter()
        .filter_map(|&id| ctx.sketch.geometry.point(id).ok().map(|p| p.position))
        .collect();
    if positions.len() != spline.points().len() || positions.len() < 2 {
        return;
    }
    let reach = (fit_span(&positions) * 0.14).max(0.15);
    for (fit_index, &fit_pos) in positions.iter().enumerate() {
        append_inactive_handle(ctx, spline, &positions, fit_index, fit_pos, reach);
    }
}

fn append_inactive_handle(
    ctx: &mut SketchDrawCtx<'_>,
    spline: &SketchSpline2D,
    positions: &[[f64; 2]],
    fit_index: usize,
    fit_pos: [f64; 2],
    reach: f64,
) {
    let Some(color) = inactive_handle_color(ctx, spline.id(), fit_index) else {
        return;
    };
    let Some(dir) = inactive_handle_dir(positions, spline, fit_index, reach) else {
        return;
    };
    let opp = [fit_pos[0] - dir[0], fit_pos[1] - dir[1]];
    let end = [fit_pos[0] + dir[0], fit_pos[1] + dir[1]];
    push_handle_graphics(ctx, fit_pos, opp, end, &color);
}

fn inactive_handle_color(
    ctx: &SketchDrawCtx<'_>,
    spline_id: crate::sketch::SketchEntityId,
    fit_index: usize,
) -> Option<Rgba> {
    if has_active_handle(ctx.sketch, spline_id, fit_index) {
        return None;
    }
    let sketch = ctx.sketch.sketch;
    let handle_sel = ctx
        .selected
        .spline_handles
        .contains(&(sketch, spline_id, fit_index));
    let curve_sel = ctx.selected.entities.contains(&(sketch, spline_id));
    (handle_sel || curve_sel).then(|| handle_color(ctx, handle_sel))
}

fn has_active_handle(
    sketch: &ViewportSketchDisplay,
    spline_id: crate::sketch::SketchEntityId,
    fit_index: usize,
) -> bool {
    sketch.geometry.spline_handle(spline_id, fit_index).is_ok()
}

fn inactive_handle_dir(
    positions: &[[f64; 2]],
    spline: &SketchSpline2D,
    fit_index: usize,
    reach: f64,
) -> Option<[f64; 2]> {
    let tangent = natural_fit_tangent(positions, spline.closed(), fit_index, spline.kind()).ok()?;
    let len = tangent[0].hypot(tangent[1]);
    (len > MIN_TANGENT_LENGTH).then_some([tangent[0] / len * reach, tangent[1] / len * reach])
}

fn push_handle_graphics(
    ctx: &mut SketchDrawCtx<'_>,
    fit: [f64; 2],
    opp: [f64; 2],
    end: [f64; 2],
    color: &Rgba,
) {
    let items = &mut ctx.batch.items;
    items.push(transient_path(
        ctx.sketch,
        vec![opp, end],
        SketchLineStyle::Dash,
        color,
    ));
    items.push(transient_dot(ctx.sketch, opp, color));
    items.push(transient_dot(ctx.sketch, end, color));
    push_handle_ring(ctx, fit, end, color);
}

fn push_handle_ring(ctx: &mut SketchDrawCtx<'_>, fit: [f64; 2], end: [f64; 2], color: &Rgba) {
    let radius = (end[0] - fit[0]).hypot(end[1] - fit[1]) * 0.12;
    if radius > MIN_HANDLE_RING_RADIUS {
        let ring = handle_ring(fit, radius);
        ctx.batch.items.push(transient_path(
            ctx.sketch,
            ring,
            SketchLineStyle::Solid,
            color,
        ));
    }
}

fn handle_ring(fit: [f64; 2], radius: f64) -> Vec<[f64; 2]> {
    (0..=16)
        .map(|step| {
            let angle = std::f64::consts::TAU * (step as f64) / 16.0;
            [fit[0] + radius * angle.cos(), fit[1] + radius * angle.sin()]
        })
        .collect()
}

fn transient_dot(
    sketch: &ViewportSketchDisplay,
    position: [f64; 2],
    color: &Rgba,
) -> SketchRenderItem {
    SketchRenderItem {
        entity_key: None,
        is_text: false,
        primitive: SketchRenderPrimitive::Point2D {
            plane: sketch.plane.into(),
            position,
            style: SketchPointStyle::Dot,
            color: color.clone(),
            transient: true,
        },
    }
}

fn transient_path(
    sketch: &ViewportSketchDisplay,
    path: Vec<[f64; 2]>,
    line_style: SketchLineStyle,
    color: &Rgba,
) -> SketchRenderItem {
    SketchRenderItem {
        entity_key: None,
        is_text: false,
        primitive: SketchRenderPrimitive::Paths2D {
            plane: sketch.plane.into(),
            paths: vec![path],
            color: color.clone(),
            line_style,
            width: 1.0,
            transient: true,
        },
    }
}

fn fit_span(points: &[[f64; 2]]) -> f64 {
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for &[x, y] in points {
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    }
    (max_x - min_x).hypot(max_y - min_y)
}
