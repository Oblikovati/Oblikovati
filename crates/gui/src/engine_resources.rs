// SPDX-License-Identifier: GPL-2.0-only
//! Owner font resources and logical-to-physical scale.
use super::*;
impl GuiFrameRequest {
    /// Convert UI layout units to backing pixels; native backing density stays independently recorded.
    /// Example: backing 1 and content 2 produce `layout_scale() == [2.; 2]`.
    pub(crate) fn layout_scale(&self) -> [f32; 2] {
        let content = self.commands.ui_scale.unwrap_or_default().font();
        self.framebuffer_scale.map(|backing| backing * content)
    }
}
impl GuiFrameEngine {
    pub(super) fn capture_controls(&mut self, extent: [u32; 2]) -> Result<crate::GuiFrame, String> {
        self.resources = self
            .panels
            .document_tabs
            .previews
            .frame_resources(&self.resources)?;
        self.resources = self
            .panels
            .document_tabs
            .tiles
            .frame_resources(self.resources.clone())?;
        let viewer = &self.declarative.operation_dialogs.image_viewer;
        self.resources = viewer.frame_resources(self.resources.clone())?;
        capture_frame(self.context.render(), extent, &self.resources)
    }

    /// Show the view of a window that is behind the one in front, while the windows are tiled.
    /// Example: `engine.receive_window_picture(tile.window, picture)` after an offscreen render.
    pub fn receive_window_picture(&mut self, window: u64, picture: crate::GuiAtlas) {
        self.panels
            .document_tabs
            .tiles
            .receive_picture(window, picture);
    }

    /// Report whether the tab preview can use the next frame.
    /// Example: `engine.needs_frame_pixels()` before reading the composed surface.
    pub fn needs_frame_pixels(&self) -> bool {
        self.panels.document_tabs.previews.needs_frame_pixels()
    }

    /// Report whether the displayed region needs a new sample of the composed frame.
    /// Example: `engine.needs_frame_pixels_at(view.completed_generations())`.
    pub fn needs_frame_pixels_at(&self, completed: Option<[u64; 4]>) -> bool {
        self.panels
            .document_tabs
            .previews
            .needs_frame_pixels_at(completed)
    }

    /// Report whether presentation must read preview pixels immediately on this frame.
    /// Example: `engine.needs_immediate_preview_capture(view.completed_generations())`.
    pub fn needs_immediate_preview_capture(&self, completed: Option<[u64; 4]>) -> bool {
        self.panels
            .document_tabs
            .previews
            .needs_immediate_capture(completed)
    }

    /// Record that the current frame presented lazily without reading back preview pixels.
    /// Example: `engine.note_presented_without_preview(view.completed_generations())`.
    pub fn note_presented_without_preview(&mut self, completed: Option<[u64; 4]>) {
        self.panels
            .document_tabs
            .previews
            .note_presented_without_preview(completed);
    }

    /// Report whether `state` switches away from the currently shown front preview key.
    /// Example: `engine.front_preview_changes(&commands)` before stepping the GUI.
    pub fn front_preview_changes(&self, state: &GuiCommandState) -> bool {
        self.panels
            .document_tabs
            .previews
            .front_changes_for(state, self.home_in_front())
    }

    /// Publish preview pixels with their native frame identity.
    /// Example: `engine.note_presented_window_capture(&capture)` after presenting.
    pub fn note_presented_window_capture(
        &mut self,
        capture: &oblikovati_viewport::ViewportCapture,
    ) {
        let generations = [
            capture.scene_generation,
            capture.camera_generation,
            capture.surface_generation,
            capture.overlay_generation,
        ];
        self.panels.document_tabs.previews.note_frame_at(
            capture.extent,
            &capture.rgba,
            Some(generations),
        );
    }

    /// Publish borrowed preview pixels from an accepted viewport frame.
    /// Example: `engine.note_presented_window_preview(extent, generations, pixels)`.
    pub fn note_presented_window_preview(
        &mut self,
        extent: [u32; 2],
        generations: [u64; 4],
        pixels: oblikovati_viewport::ViewportPreviewPixels<'_>,
    ) {
        self.panels
            .document_tabs
            .previews
            .note_pixels_at(extent, pixels, Some(generations));
    }

    pub(super) fn refresh_chrome(&mut self, request: &GuiFrameRequest) -> bool {
        // Docked tab bars use their windows' colors from the previous frame.
        request.commands.theme.as_ref().is_some_and(|theme| {
            crate::theme::apply_chrome_theme(&mut self.context.style_mut().colors, theme.palette())
        })
    }

    pub(super) fn refresh_font_scale(&mut self, request: &GuiFrameRequest) -> Result<(), String> {
        let scale = crate::ui_scale::font_raster_scale(request)?;
        if self.raster_scale == scale {
            return Ok(());
        }
        self.atlas = crate::ui_scale::rebuild_font_atlas(&mut self.context, scale);
        self.resources = self.resources.with_font(self.atlas.clone())?;
        self.raster_scale = scale;
        self.ribbon.panels = Default::default();
        Ok(())
    }
}

#[cfg(test)]
#[path = "engine_resources/scale_tests.rs"]
mod scale_tests;

#[cfg(test)]
#[path = "engine_resources/texture_tests.rs"]
mod texture_tests;

#[cfg(test)]
#[path = "engine_resources/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "engine_resources/panel_selector_tests.rs"]
mod panel_selector_tests;
#[cfg(test)]
#[path = "engine_resources/title_menu_tests.rs"]
mod title_menu_tests;

#[cfg(test)]
#[path = "engine_resources/browser_click_tests/mod.rs"]
mod browser_click_tests;

#[cfg(test)]
#[path = "engine_resources/document_tab_click_tests.rs"]
mod document_tab_click_tests;
