// SPDX-License-Identifier: GPL-2.0-only
//! Block-instance presentation transform and cylindrical wrapping helpers (#4308).

use super::display::{SketchDrawCtx, append_entity_for, display_decline};
use super::entity_style::{BlockLineOverride, api_color};
use super::types::{
    SketchOverlayPalette, SketchPointStyle, SketchRenderBatch, SketchRenderItem,
    SketchRenderPrimitive, ViewportSketchBlock, ViewportSketchDisplay, ViewportSketchSelection,
    WrappedCylinderFrame,
};
use crate::document_sketch::SketchBlockInstance;
use crate::kernel::planar_curve::sketch::{
    SketchDisplayEntity, SketchDisplayPrimitive, SketchDisplayReport, SketchSamplingOptionsV1,
    sample_sketch_display,
};
use crate::sketch::SketchPoint2D;
use oblikovati_api::types::Rgba;

const WRAPPED_MIN_RADIUS: f64 = 1e-6; // tol:parametric

pub(super) fn append_block(
    ctx: &mut SketchDrawCtx<'_>,
    block: &ViewportSketchBlock,
    deflection: f64,
) {
    let text_declines = block
        .text_declines
        .iter()
        .map(|d| (d.entity, d.cause.clone()));
    push_block_declines(ctx.batch, ctx.sketch, block.instance.id(), text_declines);
    match sample_block(block, deflection, ctx.sketch.working_scale) {
        Ok(report) => append_block_report(ctx, block, report),
        Err(cause) => {
            ctx.batch
                .declines
                .push(display_decline(ctx.sketch, block.instance.id(), cause))
        }
    }
}

fn push_block_declines(
    batch: &mut SketchRenderBatch,
    sketch: &ViewportSketchDisplay,
    instance_id: crate::sketch::SketchEntityId,
    declines: impl IntoIterator<Item = (crate::sketch::SketchEntityId, String)>,
) {
    for (entity, cause) in declines {
        let message = format!("block child {entity:?}: {cause}");
        batch
            .declines
            .push(display_decline(sketch, instance_id, message));
    }
}

fn append_block_report(
    ctx: &mut SketchDrawCtx<'_>,
    block: &ViewportSketchBlock,
    report: SketchDisplayReport,
) {
    let definition = block_display(ctx.sketch, block);
    let declines = report.declines.into_iter().map(|d| (d.entity, d.cause));
    push_block_declines(ctx.batch, ctx.sketch, block.instance.id(), declines);
    let mut def_ctx = SketchDrawCtx {
        batch: ctx.batch,
        sketch: &definition,
        palette: ctx.palette,
        selected: ctx.selected,
    };
    let markers = report.center_markers.into_iter().map(center_marker);
    for entity in markers.chain(report.entities) {
        append_transformed_block_entity(&mut def_ctx, block, entity);
    }
    append_insertion_point_cross(ctx, block);
}

fn append_insertion_point_cross(ctx: &mut SketchDrawCtx<'_>, block: &ViewportSketchBlock) {
    let instance = &block.instance;
    let color = insertion_cross_color(ctx.sketch, block, ctx.palette, ctx.selected);
    ctx.batch.items.push(SketchRenderItem {
        entity_key: Some((ctx.sketch.sketch.0, instance.id().0)),
        is_text: false,
        primitive: SketchRenderPrimitive::Point2D {
            plane: ctx.sketch.plane.into(),
            position: instance.position(),
            style: SketchPointStyle::Cross,
            color,
            transient: false,
        },
    });
}

fn insertion_cross_color(
    sketch: &ViewportSketchDisplay,
    block: &ViewportSketchBlock,
    palette: &SketchOverlayPalette,
    selected: &ViewportSketchSelection,
) -> Rgba {
    let instance = &block.instance;
    if selected.sketches.contains(&sketch.sketch)
        || selected.entities.contains(&(sketch.sketch, instance.id()))
    {
        return palette.selected.clone();
    }
    if !selected.formats_hidden
        && let Some(color) = instance.color().or(block.definition_color.as_ref())
    {
        return api_color(color);
    }
    palette.geometry.clone()
}

fn append_transformed_block_entity(
    ctx: &mut SketchDrawCtx<'_>,
    block: &ViewportSketchBlock,
    mut entity: SketchDisplayEntity,
) {
    let instance = &block.instance;
    match transform_primitive(&entity.primitive, instance) {
        Ok(primitive) => {
            entity.primitive = primitive;
            let ov = block_line_override(block);
            append_entity_for(
                ctx,
                &entity,
                instance.id(),
                instance.color(),
                Some(ov),
                false,
            );
        }
        Err(cause) => {
            let msg = format!("block child {:?}: {cause}", entity.entity);
            ctx.batch
                .declines
                .push(display_decline(ctx.sketch, instance.id(), msg));
        }
    }
}

fn block_line_override(block: &ViewportSketchBlock) -> BlockLineOverride<'_> {
    BlockLineOverride {
        instance_line_type: block.instance.line_type(),
        instance_line_weight: block.instance.line_weight(),
        definition_line_type: block.definition_line_type.as_deref(),
        definition_line_weight: block.definition_line_weight,
    }
}

fn sample_block(
    block: &ViewportSketchBlock,
    deflection: f64,
    working_scale: f64,
) -> Result<SketchDisplayReport, String> {
    sample_sketch_display(
        &block.geometry,
        SketchSamplingOptionsV1 {
            working_scale,
            deflection: deflection / block.instance.scale().abs(),
            maximum_curve_points: 4096,
        },
    )
}

pub(super) fn block_display(
    sketch: &ViewportSketchDisplay,
    block: &ViewportSketchBlock,
) -> ViewportSketchDisplay {
    let line_color = block.definition_color.as_ref().map(api_color);
    ViewportSketchDisplay {
        working_scale: sketch.working_scale,
        sketch: sketch.sketch,
        plane: sketch.plane,
        geometry: block.geometry.clone(),
        text_declines: Vec::new(),
        blocks: Vec::new(),
        curvature: Vec::new(),
        line_color: line_color.or_else(|| sketch.line_color.clone()),
        entity_states: Default::default(),
        wrapped_cylinder: sketch.wrapped_cylinder,
    }
}

fn center_marker(point: SketchPoint2D) -> SketchDisplayEntity {
    SketchDisplayEntity {
        entity: point.id,
        construction: false,
        centerline: false,
        primitive: SketchDisplayPrimitive::Point(point.position),
    }
}

pub(super) fn transform_primitive(
    primitive: &SketchDisplayPrimitive,
    instance: &SketchBlockInstance,
) -> Result<SketchDisplayPrimitive, String> {
    match primitive {
        SketchDisplayPrimitive::Point(point) => Ok(SketchDisplayPrimitive::Point(transform_point(
            *point, instance,
        )?)),
        SketchDisplayPrimitive::Curve(points) => Ok(SketchDisplayPrimitive::Curve(
            transform_points(points, instance)?,
        )),
        SketchDisplayPrimitive::GlyphEdges(edges) => edges
            .iter()
            .map(|path| transform_points(path, instance))
            .collect::<Result<_, _>>()
            .map(SketchDisplayPrimitive::GlyphEdges),
    }
}

fn transform_points(
    points: &[[f64; 2]],
    instance: &SketchBlockInstance,
) -> Result<Vec<[f64; 2]>, String> {
    points
        .iter()
        .map(|&point| transform_point(point, instance))
        .collect()
}

pub(super) fn transform_point(
    [x, y]: [f64; 2],
    instance: &SketchBlockInstance,
) -> Result<[f64; 2], String> {
    instance
        .to_sketch([x, y])
        .map_err(|cause| cause.to_string())
}

pub(super) fn wrapped_display_point(cyl: WrappedCylinderFrame, point: [f64; 2]) -> [f64; 3] {
    let (pt, normal) = cyl.evaluate_developed(point[0], point[1]);
    let lift = (cyl.radius * 1e-3).clamp(1e-4, 5e-2);
    [
        pt[0] + normal[0] * lift,
        pt[1] + normal[1] * lift,
        pt[2] + normal[2] * lift,
    ]
}

pub(super) fn wrapped_display_polyline(
    cyl: WrappedCylinderFrame,
    points: &[[f64; 2]],
) -> Vec<[f64; 3]> {
    let Some(&first) = points.first() else {
        return Vec::new();
    };
    let mut out = Vec::with_capacity(points.len());
    out.push(wrapped_display_point(cyl, first));
    for pair in points.windows(2) {
        append_wrapped_segment(cyl, pair[0], pair[1], &mut out);
    }
    out
}

fn append_wrapped_segment(
    cyl: WrappedCylinderFrame,
    a: [f64; 2],
    b: [f64; 2],
    out: &mut Vec<[f64; 3]>,
) {
    let d_angle = ((b[0] - a[0]) / cyl.radius.max(WRAPPED_MIN_RADIUS)).abs();
    let steps = ((d_angle / 0.05).ceil() as usize).clamp(1, 64);
    for step in 1..=steps {
        let t = step as f64 / steps as f64;
        let p = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
        out.push(wrapped_display_point(cyl, p));
    }
}
