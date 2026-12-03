// SPDX-License-Identifier: GPL-2.0-only
use super::Viewport;
use crate::ViewportSpatialPreview;
use martensite_tkmath::gp::Point3;
use oblikovati_model::spatial_sketch::SpatialSketchPoint;

const SPATIAL_POINT_PICK_RADIUS: i64 = 7;

impl Viewport {
    /// Pick one displayed authored point, refusing overlapping markers within the pick radius.
    /// Example: `view.spatial_point_hit(sketch.points(), pointer)?`.
    pub fn spatial_point_hit(
        &self,
        points: &[SpatialSketchPoint],
        pixel: [i32; 2],
    ) -> Result<Option<SpatialSketchPoint>, String> {
        let extent = self.require_projection_extent()?;
        if !inside(pixel, extent) {
            return Ok(None);
        }
        let live = self.live()?;
        let camera = live.view.camera();
        let mut hits = points.iter().copied().filter(|point| {
            let position = point.position.map(|value| f64::from(value as f32));
            let [x, y, z] = position;
            let depth = camera.project(&Point3::new(x, y, z)).z();
            (-1. ..=1.).contains(&depth)
                && self
                    .model_pixel_checked_extent(position)
                    .is_ok_and(|center| inside(center, extent) && within_pick_radius(center, pixel))
        });
        let hit = hits.next();
        Ok(hit.filter(|_| hits.next().is_none()))
    }

    /// Update transient spatial XYZ geometry, independently of the authored scene.
    /// Example: `view.set_spatial_preview(Some(&proposal))?` during a spatial point drag.
    pub fn set_spatial_preview(
        &mut self,
        preview: Option<&ViewportSpatialPreview>,
    ) -> Result<bool, String> {
        if preview.is_none() && !self.live()?.has_spatial_preview() {
            return Ok(false);
        }
        self.update_overlay(|render| render.set_spatial_preview(preview))
    }
}

fn inside([x, y]: [i32; 2], [width, height]: [i32; 2]) -> bool {
    (0..width).contains(&x) && (0..height).contains(&y)
}

fn within_pick_radius([x, y]: [i32; 2], [u, v]: [i32; 2]) -> bool {
    let dx = i64::from(x) - i64::from(u);
    let dy = i64::from(y) - i64::from(v);
    dx.abs() <= SPATIAL_POINT_PICK_RADIUS
        && dy.abs() <= SPATIAL_POINT_PICK_RADIUS
        && dx * dx + dy * dy <= SPATIAL_POINT_PICK_RADIUS * SPATIAL_POINT_PICK_RADIUS
}

#[cfg(all(test, target_os = "linux"))]
#[path = "../../tests/runtime/spatial_preview_fence.rs"]
mod tests;
