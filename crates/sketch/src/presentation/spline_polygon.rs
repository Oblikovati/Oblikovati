// SPDX-License-Identifier: GPL-2.0-only
//! Dotted control polygon segments and vertex markers for planar control-vertex splines (#4308).

use super::types::{
    SketchLineStyle, SketchOverlayPalette, SketchPointStyle, SketchRenderBatch, SketchRenderItem,
    SketchRenderPrimitive, ViewportSketchDisplay, ViewportSketchSelection,
};
use crate::sketch::{SketchSpline2D, SketchSplineKind};

pub(super) fn append_spline_polygons(
    batch: &mut SketchRenderBatch,
    sketch: &ViewportSketchDisplay,
    palette: &SketchOverlayPalette,
    selected: &ViewportSketchSelection,
) {
    for spline in sketch.geometry.splines() {
        if spline.kind() != SketchSplineKind::Control {
            continue;
        }
        if selected
            .hidden_spline_polygons
            .contains(&(sketch.sketch, spline.id()))
        {
            continue;
        }
        append_control_polygon(batch, sketch, spline, palette, selected);
        append_control_vertices(batch, sketch, spline, palette, selected);
    }
}

fn append_control_polygon(
    batch: &mut SketchRenderBatch,
    sketch: &ViewportSketchDisplay,
    spline: &SketchSpline2D,
    palette: &SketchOverlayPalette,
    selected: &ViewportSketchSelection,
) {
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
        let (Ok(a), Ok(b)) = (
            sketch.geometry.point(points[seg_idx]),
            sketch.geometry.point(points[(seg_idx + 1) % points.len()]),
        ) else {
            continue;
        };
        let is_selected =
            selected
                .spline_polygon_segments
                .contains(&(sketch.sketch, spline.id(), seg_idx));
        let color = if is_selected {
            &palette.selected
        } else {
            &palette.construction
        };
        batch.items.push(SketchRenderItem {
            entity_key: None,
            is_text: false,
            primitive: SketchRenderPrimitive::Paths2D {
                plane: sketch.plane.into(),
                paths: vec![vec![a.position, b.position]],
                color: color.clone(),
                line_style: SketchLineStyle::Dot,
                width: 1.0,
                transient: true,
            },
        });
    }
}

fn append_control_vertices(
    batch: &mut SketchRenderBatch,
    sketch: &ViewportSketchDisplay,
    spline: &SketchSpline2D,
    palette: &SketchOverlayPalette,
    selected: &ViewportSketchSelection,
) {
    for &point_id in spline.points() {
        let Ok(point) = sketch.geometry.point(point_id) else {
            continue;
        };
        let is_selected = selected.entities.contains(&(sketch.sketch, point_id));
        let color = if is_selected {
            &palette.selected
        } else {
            &palette.geometry
        };
        batch.items.push(SketchRenderItem {
            entity_key: None,
            is_text: false,
            primitive: SketchRenderPrimitive::Point2D {
                plane: sketch.plane.into(),
                position: point.position,
                style: SketchPointStyle::Dot,
                color: color.clone(),
                transient: true,
            },
        });
    }
}
