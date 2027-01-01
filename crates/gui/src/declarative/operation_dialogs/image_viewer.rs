// SPDX-License-Identifier: GPL-2.0-only
//! The window of Show Image. It stays open while the user works in the model (#4405).

use crate::accessible_controls::AccessibleControls;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use crate::{GuiAtlas, GuiCommandState, GuiShellAction, GuiTextureKey, GuiTextureResources};
use imgui::{Condition, Ui};

const TITLE: &str = "Image Viewer";
/// The name of the picture in the window for a screen reader.
const PICTURE: &str = "Shown Image";
/// Far below the key of the tab preview, because the tiled windows use the keys next to it.
const KEY_DISTANCE: usize = 4096;
const FIRST_SIZE: [f32; 2] = [480., 420.];
const SMALLEST: f32 = 16.;

/// A picture without clear parts, and the line of text above it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiImageView {
    pub caption: String,
    pub picture: GuiAtlas,
}

#[derive(Default)]
pub(crate) struct ImageViewerUi {
    shown: Option<GuiAtlas>,
    dock: DockableState,
}

impl DockableWindow for ImageViewerUi {}

fn texture_key() -> Result<GuiTextureKey, String> {
    GuiTextureKey::from_raw(GuiTextureKey::TAB_PREVIEW.raw() - KEY_DISTANCE)
}

/// The largest size in `room` with the proportions of the picture.
fn fitted(extent: [u32; 2], room: [f32; 2]) -> [f32; 2] {
    let size = extent.map(|side| side.max(1) as f32);
    let scale = (room[0].max(SMALLEST) / size[0]).min(room[1].max(SMALLEST) / size[1]);
    size.map(|side| side * scale)
}

impl ImageViewerUi {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(TITLE, &self.dock)
    }

    pub(crate) fn sync_before_docking(&self, state: &GuiCommandState) {
        self.dock.set_open(state.image_view.is_some());
    }

    /// Bind the picture to this frame. Example: `viewer.frame_resources(base)?`.
    pub(crate) fn frame_resources(
        &self,
        base: GuiTextureResources,
    ) -> Result<GuiTextureResources, String> {
        match &self.shown {
            Some(picture) => base.with_color(texture_key()?, picture.clone()),
            None => Ok(base),
        }
    }

    pub(super) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.shown = state.image_view.as_ref().map(|view| view.picture.clone());
        let Some(view) = &state.image_view else {
            return;
        };
        let mut is_open = true;
        Self::dockable_window(ui, TITLE, &mut is_open)
            .size(FIRST_SIZE, Condition::FirstUseEver)
            .build(|| draw_picture(ui, view));
        if !is_open {
            actions.push(GuiShellAction::Command("File.ShowImage.Close"));
        }
    }
}

fn draw_picture(ui: &Ui, view: &GuiImageView) {
    ui.plain_text_wrapped(&view.caption);
    let Ok(key) = texture_key() else { return };
    let size = fitted(view.picture.extent, ui.content_region_avail());
    crate::widget_abi::image(ui, key.raw(), size);
    let ([left, top], [right, bottom]) = (ui.item_rect_min(), ui.item_rect_max());
    let bounds = [left, top, right, bottom];
    crate::declarative::accessible_values::record_annotation(PICTURE, &view.caption, bounds, None);
}

#[cfg(test)]
#[path = "image_viewer_tests.rs"]
mod tests;
