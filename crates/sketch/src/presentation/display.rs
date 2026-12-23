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
    SketchOverlayPalette, SketchPointStyle, SketchRenderBatch, SketchRenderDecline,
    SketchRenderItem, SketchRenderPrimitive, ViewportSketchDisplay, ViewportSketchSelection,
};
use crate::document_sketch::DocumentSketchId;
use crate::kernel::planar_curve::sketch::{
    SketchDisplayEntity, SketchDisplayPrimitive, SketchSamplingOptionsV1, sample_sketch_display,
};
use crate::sketch::{SketchEntityId, SketchPoint2D};
use oblikovati_api::types::{Color, Rgba};
use std::collections::BTreeSet;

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
        append_sketch(&mut batch, sketch, deflection, palette, &selected)?;
    }
    Ok(batch)
}

fn append_sketch(
    batch: &mut SketchRenderBatch,
    sketch: &ViewportSketchDisplay,
    deflection: f64,
    palette: &SketchOverlayPalette,
    selected: &ViewportSketchSelection,
) -> Result<(), String> {
    batch.declines.extend(
        sketch
            .text_declines
            .iter()
            .map(|decline| display_decline(sketch, decline.entity, decline.cause.clone())),
    );
    let report = sample_sketch_display(
        &sketch.geometry,
        SketchSamplingOptionsV1 {
            working_scale: sketch.working_scale,
            deflection,
            maximum_curve_points: 4096,
        },
    )?;
    batch.declines.extend(
        report
            .declines
            .into_iter()
            .map(|decline| display_decline(sketch, decline.entity, decline.cause)),
    );
    let marked: BTreeSet<_> = report
        .center_markers
        .iter()
        .map(|point| point.id)
        .chain(report.entities.iter().map(|entity| entity.entity))
        .collect();
    for point in sketch
        .geometry
        .points()
        .iter()
        .filter(|point| {
            !marked.contains(&point.id) && selected.entities.contains(&(sketch.sketch, point.id))
        })
        .copied()
    {
        append_marker(batch, sketch, point, palette, selected);
    }
    for point in report.center_markers {
        append_marker(batch, sketch, point, palette, selected);
    }
    for entity in report.entities {
        let text = matches!(entity.primitive, SketchDisplayPrimitive::GlyphEdges(_))
            .then_some((sketch.sketch, entity.entity));
        append_entity_for(
            batch,
            sketch,
            &entity,
            entity.entity,
            None,
            None,
            text,
            palette,
            selected,
        );
    }
    for block in &sketch.blocks {
        append_block(batch, sketch, block, deflection, palette, selected);
    }
    append_spline_handles(batch, sketch, palette, selected);
    append_spline_polygons(batch, sketch, palette, selected);
    append_curvature(batch, sketch, &palette.curvature);
    Ok(())
}

fn append_marker(
    batch: &mut SketchRenderBatch,
    sketch: &ViewportSketchDisplay,
    point: SketchPoint2D,
    palette: &SketchOverlayPalette,
    selected: &ViewportSketchSelection,
) {
    let entity = SketchDisplayEntity {
        entity: point.id,
        construction: false,
        centerline: false,
        primitive: SketchDisplayPrimitive::Point(point.position),
    };
    append_entity_for(
        batch,
        sketch,
        &entity,
        entity.entity,
        None,
        None,
        None,
        palette,
        selected,
    );
}

#[allow(clippy::too_many_arguments)]
pub(super) fn append_entity_for(
    batch: &mut SketchRenderBatch,
    sketch: &ViewportSketchDisplay,
    entity: &SketchDisplayEntity,
    identity: SketchEntityId,
    instance_color: Option<&Color>,
    block_override: Option<BlockLineOverride<'_>>,
    text: Option<(DocumentSketchId, SketchEntityId)>,
    palette: &SketchOverlayPalette,
    selected: &ViewportSketchSelection,
) {
    if matches!(&entity.primitive, SketchDisplayPrimitive::GlyphEdges(edges) if edges.is_empty()) {
        return;
    }
    let is_selected = selected.sketches.contains(&sketch.sketch)
        || selected.entities.contains(&(sketch.sketch, identity))
        || selected
            .related_entities
            .contains(&(sketch.sketch, identity));
    let text_color = text
        .and_then(|_| sketch.geometry.text(entity.entity).ok())
        .map(|item| {
            if item.geometry_path.is_some() {
                Ok(geometry_text_color(&item.style))
            } else {
                sketch_text_color(&item.style)
            }
        })
        .transpose();
    let text_color = match text_color {
        Ok(color) => color.flatten(),
        Err(cause) => {
            batch
                .declines
                .push(display_decline(sketch, identity, cause));
            return;
        }
    };
    let show_format = !selected.formats_hidden;
    let color = entity_color_for(
        sketch,
        entity.entity,
        is_selected,
        text.is_some(),
        instance_color.or(text_color),
        palette,
        show_format,
    );
    let primitive =
        build_entity_primitive(sketch, entity, &color, show_format, block_override, false);
    batch.items.push(SketchRenderItem {
        entity_key: Some((sketch.sketch.0, identity.0)),
        is_text: text.is_some(),
        primitive,
    });
}

fn build_entity_primitive(
    sketch: &ViewportSketchDisplay,
    entity: &SketchDisplayEntity,
    color: &Rgba,
    show_format: bool,
    block_override: Option<BlockLineOverride<'_>>,
    transient: bool,
) -> SketchRenderPrimitive {
    let line_style = entity_line_style_with_override(sketch, entity, show_format, block_override);
    let width = entity_line_width_with_override(sketch, entity, show_format, block_override);
    match &entity.primitive {
        SketchDisplayPrimitive::Point(point) => {
            let cross = sketch.geometry.is_center_point(entity.entity)
                || sketch.geometry.is_implicit_circular_center(entity.entity);
            let style = if cross {
                SketchPointStyle::Cross
            } else {
                SketchPointStyle::Dot
            };
            if let Some(cyl) = sketch.wrapped_cylinder {
                SketchRenderPrimitive::Point3D {
                    position: wrapped_display_point(cyl, *point),
                    style,
                    color: color.clone(),
                    transient,
                }
            } else {
                SketchRenderPrimitive::Point2D {
                    plane: sketch.plane.into(),
                    position: *point,
                    style,
                    color: color.clone(),
                    transient,
                }
            }
        }
        SketchDisplayPrimitive::Curve(points) => {
            if let Some(cyl) = sketch.wrapped_cylinder {
                SketchRenderPrimitive::Paths3D {
                    paths: vec![wrapped_display_polyline(cyl, points)],
                    color: color.clone(),
                    line_style,
                    width,
                    transient,
                }
            } else {
                SketchRenderPrimitive::Paths2D {
                    plane: sketch.plane.into(),
                    paths: vec![points.clone()],
                    color: color.clone(),
                    line_style,
                    width,
                    transient,
                }
            }
        }
        SketchDisplayPrimitive::GlyphEdges(edges) => {
            if let Some(cyl) = sketch.wrapped_cylinder {
                let paths = edges
                    .iter()
                    .map(|edge| wrapped_display_polyline(cyl, edge))
                    .collect();
                SketchRenderPrimitive::Paths3D {
                    paths,
                    color: color.clone(),
                    line_style,
                    width,
                    transient,
                }
            } else {
                SketchRenderPrimitive::Paths2D {
                    plane: sketch.plane.into(),
                    paths: edges.clone(),
                    color: color.clone(),
                    line_style,
                    width,
                    transient,
                }
            }
        }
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
