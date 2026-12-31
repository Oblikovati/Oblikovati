// SPDX-License-Identifier: GPL-2.0-only
//! The tangent handles and the control polygons of the splines of a 3D sketch. A click can find
//! them, thus the view shows them (#4430).

use super::types::{
    SketchLineStyle, SketchOverlayPalette, SketchRenderBatch, SketchRenderItem,
    SketchRenderPrimitive,
};
use crate::spatial_sketch::{SpatialSketch, SpatialSplineHandle};
use oblikovati_api::types::Rgba;

/// A handle has the dashes of a handle in a 2D sketch, and a polygon has its dots.
pub(super) fn append(
    sketch: &SpatialSketch,
    palette: &SketchOverlayPalette,
    batch: &mut SketchRenderBatch,
) {
    let owner = sketch.id().0;
    for handle in sketch.spline_handles() {
        let ends = handle_segment(sketch, handle).map(Vec::from);
        let key = Some((owner, handle.id.0));
        let look = (SketchLineStyle::Dash, &palette.geometry);
        batch.items.extend(ends.map(|path| item(key, path, look)));
    }
    for polygon in visible_polygons(sketch) {
        let look = (SketchLineStyle::Dot, &palette.construction);
        batch.items.push(item(None, polygon, look));
    }
}

fn visible_polygons(sketch: &SpatialSketch) -> impl Iterator<Item = Vec<[f64; 3]>> {
    let splines = sketch.splines().iter();
    let shown = splines.filter(|it| !it.is_interpolation() && it.polygon_visible);
    shown.filter_map(|spline| sketch.spline_control_positions(spline))
}

/// The two ends of a handle. Its point is in the middle.
pub(super) fn handle_segment(
    sketch: &SpatialSketch,
    handle: &SpatialSplineHandle,
) -> Option<[[f64; 3]; 2]> {
    let spline = sketch.splines().iter().find(|s| s.id == handle.spline)?;
    let positions = sketch.spline_control_positions(spline)?;
    let origin = *positions.get(handle.fit_point_index)?;
    let half = handle.weight.max(1.0);
    let end = |side: f64| std::array::from_fn(|i| origin[i] + handle.tangent[i] * half * side);
    Some([end(-1.0), end(1.0)])
}

fn item(
    entity_key: Option<(u64, u64)>,
    path: Vec<[f64; 3]>,
    (line_style, color): (SketchLineStyle, &Rgba),
) -> SketchRenderItem {
    SketchRenderItem {
        entity_key,
        is_text: false,
        primitive: SketchRenderPrimitive::Paths3D {
            paths: vec![path],
            color: color.clone(),
            line_style,
            width: 1.0,
            transient: false,
        },
    }
}

#[cfg(test)]
#[path = "spatial_spline_aids_tests.rs"]
mod tests;
