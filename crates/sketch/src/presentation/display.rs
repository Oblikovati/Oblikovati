// SPDX-License-Identifier: GPL-2.0-only
//! Pure committed sketch display and transient hover tessellation (#4308).

use super::blocks::{append_block, wrapped_display_point, wrapped_display_polyline};
use super::curvature::append_curvature;
use super::entity_style::{
    BlockLineOverride, entity_color_for, entity_line_style_with_override,
    entity_line_width_with_override, geometry_text_color, sketch_text_color,
};
use super::spline_handles::append_spline_handles;
use super::spline_polygon::append_spline_polygons;
use super::types::{
    SketchLineStyle, SketchOverlayPalette, SketchPointStyle, SketchRenderBatch,
    SketchRenderDecline, SketchRenderItem, SketchRenderPrimitive, ViewportSketchDisplay,
    ViewportSketchSelection,
};
use crate::document_sketch::DocumentSketchId;
use crate::kernel::planar_curve::sketch::{
    SketchDisplayEntity, SketchDisplayPrimitive, SketchDisplayReport, SketchSamplingOptionsV1,
    sample_sketch_display,
};
use crate::sketch::{SketchEntityId, SketchPoint2D};
use oblikovati_api::types::{Color, Rgba};
use std::collections::BTreeSet;

pub(super) struct SketchDrawCtx<'a> {
    pub batch: &'a mut SketchRenderBatch,
    pub sketch: &'a ViewportSketchDisplay,
    pub palette: &'a SketchOverlayPalette,
    pub selected: &'a ViewportSketchSelection,
}

/// Sample committed sketch layers into pure 2D/3D viewport strokes and local declines.
///
/// Example: `let batch = sample_display_batch(&sketches, 0.01, &palette, &selection)?;`
pub fn sample_display_batch(
    sketches: &[ViewportSketchDisplay],
    deflection: f64,
    palette: &SketchOverlayPalette,
    selection: &ViewportSketchSelection,
) -> Result<SketchRenderBatch, String> {
    let selected = selection.normalized();
    let mut batch = SketchRenderBatch::default();
    for sketch in sketches {
        let mut ctx = SketchDrawCtx {
            batch: &mut batch,
            sketch,
            palette,
            selected: &selected,
        };
        append_sketch(&mut ctx, deflection)?;
    }
    Ok(batch)
}

fn append_sketch(ctx: &mut SketchDrawCtx<'_>, deflection: f64) -> Result<(), String> {
    let report = sample_sketch_for_batch(ctx.batch, ctx.sketch, deflection)?;
    append_sketch_markers(ctx, &report);
    for entity in report.entities {
        let is_text = matches!(entity.primitive, SketchDisplayPrimitive::GlyphEdges(_));
        append_entity_for(ctx, &entity, entity.entity, None, None, is_text);
    }
    for block in &ctx.sketch.blocks {
        append_block(ctx, block, deflection);
    }
    append_spline_handles(ctx);
    append_spline_polygons(ctx);
    append_curvature(ctx.batch, ctx.sketch, &ctx.palette.curvature);
    Ok(())
}

fn sample_sketch_for_batch(
    batch: &mut SketchRenderBatch,
    sketch: &ViewportSketchDisplay,
    deflection: f64,
) -> Result<SketchDisplayReport, String> {
    let text_declines = sketch
        .text_declines
        .iter()
        .map(|d| (d.entity, d.cause.clone()));
    push_display_declines(batch, sketch, text_declines);
    let options = SketchSamplingOptionsV1 {
        working_scale: sketch.working_scale,
        deflection,
        maximum_curve_points: 4096,
    };
    let report = sample_sketch_display(&sketch.geometry, options)?;
    let report_declines = report.declines.iter().map(|d| (d.entity, d.cause.clone()));
    push_display_declines(batch, sketch, report_declines);
    Ok(report)
}

fn push_display_declines(
    batch: &mut SketchRenderBatch,
    sketch: &ViewportSketchDisplay,
    declines: impl IntoIterator<Item = (SketchEntityId, String)>,
) {
    for (entity, cause) in declines {
        batch.declines.push(display_decline(sketch, entity, cause));
    }
}

fn append_sketch_markers(ctx: &mut SketchDrawCtx<'_>, report: &SketchDisplayReport) {
    let marked: BTreeSet<_> = report
        .center_markers
        .iter()
        .map(|p| p.id)
        .chain(report.entities.iter().map(|e| e.entity))
        .collect();
    let hidden = ctx.sketch.geometry.points().iter().copied().filter(|p| {
        !marked.contains(&p.id) && ctx.selected.entities.contains(&(ctx.sketch.sketch, p.id))
    });
    for point in hidden.chain(report.center_markers.iter().copied()) {
        append_marker(ctx, point);
    }
}

fn append_marker(ctx: &mut SketchDrawCtx<'_>, point: SketchPoint2D) {
    let entity = SketchDisplayEntity {
        entity: point.id,
        construction: false,
        centerline: false,
        primitive: SketchDisplayPrimitive::Point(point.position),
    };
    append_entity_for(ctx, &entity, entity.entity, None, None, false);
}

pub(super) fn append_entity_for(
    ctx: &mut SketchDrawCtx<'_>,
    entity: &SketchDisplayEntity,
    identity: SketchEntityId,
    instance_color: Option<&Color>,
    block_override: Option<BlockLineOverride<'_>>,
    is_text: bool,
) {
    if matches!(&entity.primitive, SketchDisplayPrimitive::GlyphEdges(e) if e.is_empty()) {
        return;
    }
    let text_color = match resolve_entity_text_color(ctx.sketch, entity.entity, is_text) {
        Ok(color) => color,
        Err(cause) => {
            return ctx
                .batch
                .declines
                .push(display_decline(ctx.sketch, identity, cause));
        }
    };
    let is_selected = is_entity_selected(ctx.sketch.sketch, identity, ctx.selected);
    let show_format = !ctx.selected.formats_hidden;
    let color = entity_color_for(
        ctx.sketch,
        entity.entity,
        is_selected,
        is_text,
        instance_color.or(text_color),
        ctx.palette,
        show_format,
    );
    let primitive = build_entity_primitive(ctx.sketch, entity, &color, show_format, block_override);
    ctx.batch.items.push(SketchRenderItem {
        entity_key: Some((ctx.sketch.sketch.0, identity.0)),
        is_text,
        primitive,
    });
}

fn is_entity_selected(
    sketch: DocumentSketchId,
    identity: SketchEntityId,
    selected: &ViewportSketchSelection,
) -> bool {
    selected.sketches.contains(&sketch)
        || selected.entities.contains(&(sketch, identity))
        || selected.related_entities.contains(&(sketch, identity))
}

fn resolve_entity_text_color(
    sketch: &ViewportSketchDisplay,
    entity: SketchEntityId,
    is_text: bool,
) -> Result<Option<&Color>, String> {
    if !is_text {
        return Ok(None);
    }
    let Ok(item) = sketch.geometry.text(entity) else {
        return Ok(None);
    };
    if item.geometry_path.is_some() {
        Ok(geometry_text_color(&item.style))
    } else {
        sketch_text_color(&item.style)
    }
}

fn build_entity_primitive(
    sketch: &ViewportSketchDisplay,
    entity: &SketchDisplayEntity,
    color: &Rgba,
    show_format: bool,
    block_override: Option<BlockLineOverride<'_>>,
) -> SketchRenderPrimitive {
    let line_style = entity_line_style_with_override(sketch, entity, show_format, block_override);
    let width = entity_line_width_with_override(sketch, entity, show_format, block_override);
    match &entity.primitive {
        SketchDisplayPrimitive::Point(p) => build_point_primitive(sketch, entity.entity, *p, color),
        SketchDisplayPrimitive::Curve(pts) => {
            build_paths_primitive(sketch, std::slice::from_ref(pts), color, line_style, width)
        }
        SketchDisplayPrimitive::GlyphEdges(edges) => {
            build_paths_primitive(sketch, edges, color, line_style, width)
        }
    }
}

fn build_point_primitive(
    sketch: &ViewportSketchDisplay,
    entity: SketchEntityId,
    point: [f64; 2],
    color: &Rgba,
) -> SketchRenderPrimitive {
    let cross = sketch.geometry.is_center_point(entity)
        || sketch.geometry.is_implicit_circular_center(entity);
    let style = if cross {
        SketchPointStyle::Cross
    } else {
        SketchPointStyle::Dot
    };
    let color = color.clone();
    match sketch.wrapped_cylinder {
        Some(cyl) => SketchRenderPrimitive::Point3D {
            position: wrapped_display_point(cyl, point),
            style,
            color,
            transient: false,
        },
        None => SketchRenderPrimitive::Point2D {
            plane: sketch.plane.into(),
            position: point,
            style,
            color,
            transient: false,
        },
    }
}

fn build_paths_primitive(
    sketch: &ViewportSketchDisplay,
    paths: &[Vec<[f64; 2]>],
    color: &Rgba,
    line_style: SketchLineStyle,
    width: f64,
) -> SketchRenderPrimitive {
    let color = color.clone();
    match sketch.wrapped_cylinder {
        Some(cyl) => SketchRenderPrimitive::Paths3D {
            paths: paths
                .iter()
                .map(|p| wrapped_display_polyline(cyl, p))
                .collect(),
            color,
            line_style,
            width,
            transient: false,
        },
        None => SketchRenderPrimitive::Paths2D {
            plane: sketch.plane.into(),
            paths: paths.to_vec(),
            color,
            line_style,
            width,
            transient: false,
        },
    }
}

pub(super) fn display_decline(
    sketch: &ViewportSketchDisplay,
    entity: SketchEntityId,
    cause: String,
) -> SketchRenderDecline {
    SketchRenderDecline {
        sketch: sketch.sketch.0,
        entity: entity.0,
        cause,
    }
}
