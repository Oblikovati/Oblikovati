// SPDX-License-Identifier: GPL-2.0-only
//! The reference geometry and the client graphics that lie over the solid scene.

use super::{RenderView, Viewport, next_generation};

impl Viewport {
    /// Replace reference planes without modifying solid geometry; example: `view.set_datum_planes(&planes)?`.
    pub fn set_datum_planes(
        &mut self,
        planes: &[crate::ViewportDatumPlane],
    ) -> Result<bool, String> {
        self.update_overlay(|render| render.datum_planes(planes))
    }

    /// Replace reference work axes without modifying solid geometry; example: `view.set_datum_axes(&axes)?`.
    pub fn set_datum_axes(&mut self, axes: &[crate::ViewportDatumAxis]) -> Result<bool, String> {
        self.update_overlay(|render| render.datum_axes(axes))
    }

    /// Replace the client graphics without modifying solid geometry; example:
    /// `view.set_client_graphics(graphics)?`.
    pub fn set_client_graphics(
        &mut self,
        graphics: Vec<crate::ViewportGraphic>,
    ) -> Result<bool, String> {
        self.update_overlay(|render| render.client_graphics(graphics))
    }

    /// Replace the grid and the axes of the edited sketch; example: `view.set_sketch_grid(grid)?`.
    /// An empty grid removes it.
    pub fn set_sketch_grid(&mut self, grid: Vec<crate::ViewportGridLines>) -> Result<bool, String> {
        self.update_overlay(|render| render.sketch_grid(grid))
    }

    /// Replace the points of the laser scans; example: `view.set_point_cloud(&points)?`.
    pub fn set_point_cloud(
        &mut self,
        points: &[crate::ViewportCloudPoint],
    ) -> Result<bool, String> {
        self.update_overlay(|render| render.point_cloud(points))
    }

    pub(super) fn update_overlay(
        &mut self,
        replace: impl FnOnce(&mut RenderView) -> Result<bool, String>,
    ) -> Result<bool, String> {
        self.live()?;
        self.refresh_extent()?;
        let next = next_generation(self.overlay)?;
        if !replace(self.live_mut()?)? {
            return Ok(false);
        }
        self.overlay = next;
        self.completed = None;
        Ok(true)
    }
}
