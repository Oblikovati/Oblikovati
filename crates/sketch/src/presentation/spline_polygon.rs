// SPDX-License-Identifier: GPL-2.0-only
//! Dotted control polygon segments and vertex markers for planar control-vertex splines (#4308).

use super::display::SketchDrawCtx;
use super::types::{
    SketchLineStyle, SketchPointStyle, SketchRenderItem, SketchRenderPrimitive,
    ViewportSketchDisplay,
};
use crate::sketch::{SketchSpline2D, SketchSplineKind};
use oblikovati_api::types::Rgba;

pub(super) fn append_spline_polygons(ctx: &mut SketchDrawCtx<'_>) {
    for spline in ctx.sketch.geometry.splines() {
        if spline.kind() != SketchSplineKind::Control {
            continue;
        }
        if ctx
            .selected
            .hidden_spline_polygons
            .contains(&(ctx.sketch.sketch, spline.id()))
        {
            continue;
        }
        append_control_polygon(ctx, spline);
        append_control_vertices(ctx, spline);
    }
}

fn append_control_polygon(ctx: &mut SketchDrawCtx<'_>, spline: &SketchSpline2D) {
    let points = spline.points();
    if points.len() < 2 {
        return;
    }
    let seg_count = if spline.closed() {
        points.len()
    } else {
        points.len() - 1
    };
    for seg_idx in 0..seg_count {
        append_polygon_segment(ctx, spline, points, seg_idx);
    }
}

fn append_polygon_segment(
    ctx: &mut SketchDrawCtx<'_>,
    spline: &SketchSpline2D,
    points: &[crate::sketch::SketchEntityId],
    seg_idx: usize,
) {
    let geom = &ctx.sketch.geometry;
    let next = (seg_idx + 1) % points.len();
    let (Ok(a), Ok(b)) = (geom.point(points[seg_idx]), geom.point(points[next])) else {
        return;
    };
    let color = polygon_segment_color(ctx, spline.id(), seg_idx);
    ctx.batch.items.push(polygon_segment_item(
        ctx.sketch, a.position, b.position, color,
    ));
}

fn polygon_segment_color<'a>(
    ctx: &'a SketchDrawCtx<'_>,
    spline_id: crate::sketch::SketchEntityId,
    seg_idx: usize,
) -> &'a Rgba {
    let key = (ctx.sketch.sketch, spline_id, seg_idx);
    if ctx.selected.spline_polygon_segments.contains(&key) {
        &ctx.palette.selected
    } else {
        &ctx.palette.construction
    }
}

fn polygon_segment_item(
    sketch: &ViewportSketchDisplay,
    a: [f64; 2],
    b: [f64; 2],
    color: &Rgba,
) -> SketchRenderItem {
    SketchRenderItem {
        entity_key: None,
        is_text: false,
        primitive: SketchRenderPrimitive::Paths2D {
            plane: sketch.plane.into(),
            paths: vec![vec![a, b]],
            color: color.clone(),
            line_style: SketchLineStyle::Dot,
            width: 1.0,
            transient: true,
        },
    }
}

fn append_control_vertices(ctx: &mut SketchDrawCtx<'_>, spline: &SketchSpline2D) {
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
            .push(control_vertex_item(ctx.sketch, point.position, color));
    }
}

fn control_vertex_item(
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
