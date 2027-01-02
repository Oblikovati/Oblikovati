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
    append_polygons(sketch, palette, batch);
}

fn append_polygons(
    sketch: &SpatialSketch,
    palette: &SketchOverlayPalette,
    batch: &mut SketchRenderBatch,
) {
    let splines = sketch.splines().iter();
    let shown = splines.filter(|it| !it.is_interpolation() && it.polygon_visible);
    for spline in shown {
        let look = (SketchLineStyle::Dot, &palette.construction);
        let key = Some(sketch.control_polygon_stroke(spline.id.0));
        let path = sketch.spline_control_positions(spline);
        batch.items.extend(path.map(|path| item(key, path, look)));
    }
}

/// The stroke of a polygon is not the stroke of its spline, thus it has a number of its own.
const POLYGON_TAG: u64 = 1 << 58;

impl SpatialSketch {
    /// The entity key of the stroke that shows the control polygon of the spline `spline`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentSketchId;
    /// use oblikovati_sketch::Sketch3D;
    /// let sketch = Sketch3D::new(DocumentSketchId(7), None, vec![], vec![]).unwrap();
    /// assert_ne!(sketch.control_polygon_stroke(10), (7, 10));
    /// ```
    pub fn control_polygon_stroke(&self, spline: u64) -> (u64, u64) {
        (self.id().0, spline | POLYGON_TAG)
    }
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
