// SPDX-License-Identifier: GPL-2.0-only
//! The window of Show Image. It stays open while the user works in the model (#4405).

use crate::accessible_controls::AccessibleControls;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use crate::{GuiAtlas, GuiCommandState, GuiShellAction, GuiTextureKey, GuiTextureResources};
use imgui::{Condition, MouseButton, Ui, WindowFlags};

const TITLE: &str = "Image Viewer";
/// The name of the picture in the window for a screen reader.
const PICTURE: &str = "Shown Image";
/// Far below the key of the tab preview, because the tiled windows use the keys next to it.
const KEY_DISTANCE: usize = 4096;
const FIRST_SIZE: [f32; 2] = [480., 420.];
const SMALLEST: f32 = 16.;

/// One notch of the wheel, or one press on a zoom button.
const ZOOM_STEP: f32 = 1.25;
/// The limits of the zoom; 1 fits the picture into the window.
const ZOOM: [f32; 2] = [0.1, 64.];

/// The part of a pixel that the window shows; one part is a gray picture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiImageChannel {
    #[default]
    All,
    Red,
    Green,
    Blue,
    Alpha,
}

impl GuiImageChannel {
    /// The sequence of the buttons. Example: `GuiImageChannel::EACH.len()` is 5.
    pub const EACH: [Self; 5] = [Self::All, Self::Red, Self::Green, Self::Blue, Self::Alpha];

    /// The text of the button. Example: `GuiImageChannel::Red.label()` is `"Red"`.
    pub fn label(self) -> &'static str {
        ["All Channels", "Red", "Green", "Blue", "Alpha"][self as usize]
    }

    /// The command that a press on the button asks for. Example: `GuiImageChannel::Red.command()`.
    pub fn command(self) -> &'static str {
        [
            "File.ShowImage.All",
            "File.ShowImage.Red",
            "File.ShowImage.Green",
            "File.ShowImage.Blue",
            "File.ShowImage.Alpha",
        ][self as usize]
    }
}

/// A picture without clear parts, and the line of text above it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiImageView {
    pub caption: String,
    pub picture: GuiAtlas,
    pub channel: GuiImageChannel,
}

/// The zoom, and the distance of the middle of the picture from the middle of its room.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    zoom: f32,
    pan: [f32; 2],
}

impl Default for Place {
    fn default() -> Self {
        Self {
            zoom: 1.,
            pan: [0.; 2],
        }
    }
}

impl Place {
    /// The pixel at `at`, measured from the middle of the room, stays there.
    fn zoomed(self, at: [f32; 2], notches: f32) -> Self {
        let zoom = (self.zoom * ZOOM_STEP.powf(notches)).clamp(ZOOM[0], ZOOM[1]);
        let times = zoom / self.zoom;
        let pan = [0, 1].map(|axis| at[axis] - (at[axis] - self.pan[axis]) * times);
        Self { zoom, pan }
    }

    fn moved(self, by: [f32; 2]) -> Self {
        let pan = [0, 1].map(|axis| self.pan[axis] + by[axis]);
        Self { pan, ..self }
    }

    /// The left upper corner in the room, and the size.
    fn rect(self, extent: [u32; 2], room: [f32; 2]) -> [[f32; 2]; 2] {
        let size = fitted(extent, room).map(|side| side * self.zoom);
        let corner = [0, 1].map(|axis| 0.5 * (room[axis] - size[axis]) + self.pan[axis]);
        [corner, size]
    }
}

/// The place of the picture with this caption.
#[derive(Default)]
struct LastPlace {
    caption: String,
    place: Place,
}

impl LastPlace {
    /// Another picture starts with the place that fits it into the window.
    fn of(&mut self, caption: &str) -> &mut Place {
        if self.caption != caption {
            (self.caption, self.place) = (caption.into(), Place::default());
        }
        &mut self.place
    }
}

#[derive(Default)]
pub(crate) struct ImageViewerUi {
    shown: Option<GuiAtlas>,
    place: LastPlace,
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
            .build(|| {
                draw_contents(ui, view, &mut self.place, actions);
            });
        if !is_open {
            actions.push(GuiShellAction::Command("File.ShowImage.Close"));
        }
    }
}

fn draw_contents(
    ui: &Ui,
    view: &GuiImageView,
    last: &mut LastPlace,
    actions: &mut Vec<GuiShellAction>,
) {
    let place = last.of(&view.caption);
    ui.plain_text_wrapped(&view.caption);
    draw_channels(ui, view, actions);
    draw_zoom(ui, place);
    draw_room(ui, view, place);
}

fn draw_channels(ui: &Ui, view: &GuiImageView, actions: &mut Vec<GuiShellAction>) {
    for channel in GuiImageChannel::EACH {
        if ui.small_toggle_button(channel.label(), channel == view.channel) {
            actions.push(GuiShellAction::Command(channel.command()));
        }
        ui.same_line();
    }
}

/// The buttons are in the row of the channels.
fn draw_zoom(ui: &Ui, place: &mut Place) {
    for (name, notches) in [("Zoom Out", -1.), ("Zoom In", 1.)] {
        if ui.small_push_button(name) {
            *place = place.zoomed([0.; 2], notches);
        }
        ui.same_line();
    }
    if ui.small_push_button("Fit") {
        *place = Place::default();
    }
}

/// The room clips the picture, and the wheel does not scroll it.
fn draw_room(ui: &Ui, view: &GuiImageView, place: &mut Place) {
    let flags = WindowFlags::NO_SCROLLBAR | WindowFlags::NO_SCROLL_WITH_MOUSE;
    let room = ui.child_window("##picture-room").flags(flags);
    room.build(|| {
        navigate(ui, place);
        draw_picture(ui, view, *place);
    });
}

/// The wheel changes the zoom at the pointer, and the middle button moves the picture.
fn navigate(ui: &Ui, place: &mut Place) {
    if !ui.is_window_hovered() {
        return;
    }
    let ([left, top], [width, height]) = (ui.window_pos(), ui.window_size());
    let [x, y] = ui.io().mouse_pos;
    let notches = ui.io().mouse_wheel;
    if notches != 0. {
        *place = place.zoomed([x - left - 0.5 * width, y - top - 0.5 * height], notches);
    }
    if ui.is_mouse_down(MouseButton::Middle) {
        *place = place.moved(ui.io().mouse_delta);
    }
}

fn draw_picture(ui: &Ui, view: &GuiImageView, place: Place) {
    let Ok(key) = texture_key() else { return };
    let ([x, y], room) = (ui.window_pos(), ui.window_size());
    let [corner, size] = place.rect(view.picture.extent, room);
    ui.set_cursor_pos(corner);
    crate::widget_abi::image(ui, key.raw(), size);
    let ([left, top], [right, bottom]) = (ui.item_rect_min(), ui.item_rect_max());
    let [right, bottom] = [right.min(x + room[0]), bottom.min(y + room[1])];
    let bounds = [left.max(x), top.max(y), right, bottom];
    crate::declarative::accessible_values::record_annotation(PICTURE, &view.caption, bounds, None);
}

#[cfg(test)]
#[path = "image_viewer_tests.rs"]
mod tests;
