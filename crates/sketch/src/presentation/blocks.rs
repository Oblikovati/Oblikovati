// SPDX-License-Identifier: GPL-2.0-only
//! Block-instance presentation transform and cylindrical wrapping helpers (#4308).

use super::display::{append_entity_for, display_decline};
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

const WRAPPED_MIN_RADIUS: f64 = 1e-6; // tol:parametric

pub(super) fn append_block(
    batch: &mut SketchRenderBatch,
    sketch: &ViewportSketchDisplay,
    block: &ViewportSketchBlock,
    deflection: f64,
    palette: &SketchOverlayPalette,
    selected: &ViewportSketchSelection,
) {
    batch
        .declines
        .extend(block.text_declines.iter().map(|decline| {
            display_decline(
                sketch,
                block.instance.id(),
                format!("block child {:?}: {}", decline.entity, decline.cause),
            )
        }));
    let report = match sample_block(block, deflection, sketch.working_scale) {
        Ok(report) => report,
        Err(cause) => {
            batch
                .declines
                .push(display_decline(sketch, block.instance.id(), cause));
            return;
        }
    };
    append_block_report(batch, sketch, block, report, palette, selected);
}

fn append_block_report(
    batch: &mut SketchRenderBatch,
    sketch: &ViewportSketchDisplay,
    block: &ViewportSketchBlock,
    report: SketchDisplayReport,
    palette: &SketchOverlayPalette,
    selected: &ViewportSketchSelection,
) {
    let definition = block_display(sketch, block);
    for decline in report.declines {
        batch.declines.push(display_decline(
            sketch,
            block.instance.id(),
            format!("block child {:?}: {}", decline.entity, decline.cause),
        ));
    }
    for point in report.center_markers {
        let entity = center_marker(point);
        append_transformed_block_entity(batch, &definition, block, entity, palette, selected);
    }
    for entity in report.entities {
        append_transformed_block_entity(batch, &definition, block, entity, palette, selected);
    }
    append_insertion_point_cross(batch, sketch, block, palette, selected);
}

fn append_insertion_point_cross(
    batch: &mut SketchRenderBatch,
    sketch: &ViewportSketchDisplay,
    block: &ViewportSketchBlock,
    palette: &SketchOverlayPalette,
    selected: &ViewportSketchSelection,
) {
    let instance = &block.instance;
    let is_selected = selected.sketches.contains(&sketch.sketch)
        || selected.entities.contains(&(sketch.sketch, instance.id()));
    let color = if is_selected {
        palette.selected.clone()
    } else if !selected.formats_hidden {
        instance
            .color()
            .or(block.definition_color.as_ref())
            .map(api_color)
            .unwrap_or_else(|| palette.geometry.clone())
    } else {
        palette.geometry.clone()
    };
    batch.items.push(SketchRenderItem {
        entity_key: Some((sketch.sketch.0, instance.id().0)),
        is_text: false,
        primitive: SketchRenderPrimitive::Point2D {
            plane: sketch.plane.into(),
            position: instance.position(),
            style: SketchPointStyle::Cross,
            color,
            transient: false,
        },
    });
}

fn append_transformed_block_entity(
    batch: &mut SketchRenderBatch,
    sketch: &ViewportSketchDisplay,
    block: &ViewportSketchBlock,
    mut entity: SketchDisplayEntity,
    palette: &SketchOverlayPalette,
    selected: &ViewportSketchSelection,
) {
    let instance = &block.instance;
    match transform_primitive(&entity.primitive, instance) {
        Ok(primitive) => {
            entity.primitive = primitive;
            let block_override = Some(BlockLineOverride {
                instance_line_type: instance.line_type(),
                instance_line_weight: instance.line_weight(),
                definition_line_type: block.definition_line_type.as_deref(),
                definition_line_weight: block.definition_line_weight,
            });
            append_entity_for(
                batch,
                sketch,
                &entity,
                instance.id(),
                instance.color(),
                block_override,
                None,
                palette,
                selected,
            );
        }
        Err(cause) => batch.declines.push(display_decline(
            sketch,
            instance.id(),
            format!("block child {:?}: {cause}", entity.entity),
        )),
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
    ViewportSketchDisplay {
        working_scale: sketch.working_scale,
        sketch: sketch.sketch,
        plane: sketch.plane,
        geometry: block.geometry.clone(),
        text_declines: Vec::new(),
        blocks: Vec::new(),
        curvature: Vec::new(),
        line_color: block
            .definition_color
            .as_ref()
            .map(api_color)
            .or_else(|| sketch.line_color.clone()),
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
            points
                .iter()
                .map(|point| transform_point(*point, instance))
                .collect::<Result<Vec<_>, _>>()?,
        )),
        SketchDisplayPrimitive::GlyphEdges(edges) => edges
            .iter()
            .map(|path| {
                path.iter()
                    .map(|&point| transform_point(point, instance))
                    .collect()
            })
            .collect::<Result<_, _>>()
            .map(SketchDisplayPrimitive::GlyphEdges),
    }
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
    if points.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(points.len());
    out.push(wrapped_display_point(cyl, points[0]));
    for pair in points.windows(2) {
        let [a, b] = [pair[0], pair[1]];
        let d_angle = ((b[0] - a[0]) / cyl.radius.max(WRAPPED_MIN_RADIUS)).abs();
        let steps = ((d_angle / 0.05).ceil() as usize).clamp(1, 64);
        for step in 1..=steps {
            let t = step as f64 / steps as f64;
            let p = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
            out.push(wrapped_display_point(cyl, p));
        }
    }
    out
}
