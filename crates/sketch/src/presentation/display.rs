// SPDX-License-Identifier: GPL-2.0-only
//! Pure committed sketch display and transient hover tessellation (#4308).

use super::blocks::{append_block, wrapped_display_point, wrapped_display_polyline};
use super::curvature::append_curvature;
use super::entity_style::{
    BlockLineOverride, entity_color_for, entity_line_style_with_override,
    entity_line_width_with_override, geometry_text_color, loaded_pattern, sketch_text_color,
};
use super::line_pattern::dashes;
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
    /// The half of a screen pixel, in the sketch.
    pub deflection: f64,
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
            deflection,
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
    match resolve_entity_text_color(ctx.sketch, entity.entity, is_text) {
        Ok(tc) => {
            let color = instance_color.or(tc);
            push_rendered_entity(ctx, entity, identity, color, block_override, is_text);
        }
        Err(cause) => push_display_decline(ctx, identity, cause),
    }
}

fn push_display_decline(ctx: &mut SketchDrawCtx<'_>, identity: SketchEntityId, cause: String) {
    ctx.batch
        .declines
        .push(display_decline(ctx.sketch, identity, cause));
}

fn push_rendered_entity(
    ctx: &mut SketchDrawCtx<'_>,
    entity: &SketchDisplayEntity,
    identity: SketchEntityId,
    override_color: Option<&Color>,
    block_override: Option<BlockLineOverride<'_>>,
    is_text: bool,
) {
    let color = resolved_entity_color(ctx, entity.entity, identity, is_text, override_color);
    let primitive = build_entity_primitive(ctx, entity, &color, block_override);
    let entity_key = Some((ctx.sketch.sketch.0, identity.0));
    ctx.batch.items.push(SketchRenderItem {
        entity_key,
        is_text,
        primitive,
    });
}

fn resolved_entity_color(
    ctx: &SketchDrawCtx<'_>,
    entity: SketchEntityId,
    identity: SketchEntityId,
    is_text: bool,
    override_color: Option<&Color>,
) -> Rgba {
    let is_selected = is_entity_selected(ctx.sketch.sketch, identity, ctx.selected);
    entity_color_for(
        ctx.sketch,
        entity,
        is_selected,
        is_text,
        override_color,
        ctx.palette,
        !ctx.selected.formats_hidden,
    )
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
    ctx: &SketchDrawCtx<'_>,
    entity: &SketchDisplayEntity,
    color: &Rgba,
    block_override: Option<BlockLineOverride<'_>>,
) -> SketchRenderPrimitive {
    let paths = match &entity.primitive {
        SketchDisplayPrimitive::Point(p) => {
            return build_point_primitive(ctx.sketch, entity.entity, *p, color);
        }
        SketchDisplayPrimitive::Curve(pts) => std::slice::from_ref(pts),
        SketchDisplayPrimitive::GlyphEdges(edges) => edges,
    };
    build_stroke_primitive(ctx, (entity, paths), color, block_override)
}

fn build_stroke_primitive(
    ctx: &SketchDrawCtx<'_>,
    (entity, paths): (&SketchDisplayEntity, &[Vec<[f64; 2]>]),
    color: &Rgba,
    block_override: Option<BlockLineOverride<'_>>,
) -> SketchRenderPrimitive {
    let (sketch, show_format) = (ctx.sketch, !ctx.selected.formats_hidden);
    let width = entity_line_width_with_override(sketch, entity, show_format, block_override);
    if let Some(pattern) = loaded_pattern(sketch, entity.entity, show_format, block_override) {
        let paths = dashes(paths, pattern, 2.0 * ctx.deflection);
        return build_paths_primitive(sketch, &paths, color, SketchLineStyle::Solid, width);
    }
    let line_style = entity_line_style_with_override(sketch, entity, show_format, block_override);
    build_paths_primitive(sketch, paths, color, line_style, width)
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
    point_primitive_for_plane(sketch, point, style, color.clone())
}

fn point_primitive_for_plane(
    sketch: &ViewportSketchDisplay,
    position: [f64; 2],
    style: SketchPointStyle,
    color: Rgba,
) -> SketchRenderPrimitive {
    if let Some(cyl) = sketch.wrapped_cylinder {
        return wrapped_point_primitive(cyl, position, style, color);
    }
    SketchRenderPrimitive::Point2D {
        plane: sketch.plane.into(),
        position,
        style,
        color,
        transient: false,
    }
}

fn wrapped_point_primitive(
    cyl: super::types::WrappedCylinderFrame,
    position: [f64; 2],
    style: SketchPointStyle,
    color: Rgba,
) -> SketchRenderPrimitive {
    SketchRenderPrimitive::Point3D {
        position: wrapped_display_point(cyl, position),
        style,
        color,
        transient: false,
    }
}

fn build_paths_primitive(
    sketch: &ViewportSketchDisplay,
    paths: &[Vec<[f64; 2]>],
    color: &Rgba,
    line_style: SketchLineStyle,
    width: f64,
) -> SketchRenderPrimitive {
    if let Some(cyl) = sketch.wrapped_cylinder {
        return wrapped_paths_primitive(cyl, paths, color.clone(), line_style, width);
    }
    SketchRenderPrimitive::Paths2D {
        plane: sketch.plane.into(),
        paths: paths.to_vec(),
        color: color.clone(),
        line_style,
        width,
        transient: false,
    }
}

fn wrapped_paths_primitive(
    cyl: super::types::WrappedCylinderFrame,
    paths: &[Vec<[f64; 2]>],
    color: Rgba,
    line_style: SketchLineStyle,
    width: f64,
) -> SketchRenderPrimitive {
    let paths = paths
        .iter()
        .map(|p| wrapped_display_polyline(cyl, p))
        .collect();
    SketchRenderPrimitive::Paths3D {
        paths,
        color,
        line_style,
        width,
        transient: false,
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
