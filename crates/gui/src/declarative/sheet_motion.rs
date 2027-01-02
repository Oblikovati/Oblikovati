// SPDX-License-Identifier: GPL-2.0-only
//! How the user moves over a sheet, and the way back to the earlier views (#4434).

use super::drawing_sheet::SheetView;
use crate::application::document_creation::workspaces::WorkspaceArea;
use imgui::{MouseButton, Ui};

/// Number of earlier views that Previous View can show again.
const HISTORY_LIMIT: usize = 32;
/// The movement of the mouse, in logical pixels, that zooms as much as one notch of the wheel.
const PIXELS_PER_NOTCH: f32 = 20.;

/// What the left button does on a sheet while Pan or Zoom runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSheetDrag {
    Pan,
    /// Up makes the sheet larger, around the point where the button went down.
    Zoom,
    /// The button goes down at one corner of a box and up at the opposite corner.
    Box,
}

/// The zoom and the offset of an earlier view.
type Place = (f32, [f32; 2]);

/// The earlier views of one sheet.
#[derive(Debug, Default)]
pub(super) struct SheetHistory {
    places: Vec<Place>,
    /// Where the pointer was at the last notch: the notches at one place are one movement.
    wheel_at: Option<[f32; 2]>,
    /// Where the left button went down.
    grip: [f32; 2],
    returns: u32,
}

impl SheetView {
    fn remember(&mut self) {
        let place = (self.zoom, self.offset);
        self.history.wheel_at = None;
        if self.history.places.last() == Some(&place) {
            return;
        }
        if self.history.places.len() == HISTORY_LIMIT {
            self.history.places.remove(0);
        }
        self.history.places.push(place);
    }

    pub(super) fn fit(&mut self) {
        self.remember();
        (self.zoom, self.offset) = (1., [0.; 2]);
    }

    /// Show the earlier view when `returns` is a new number; `false` when there is none.
    pub(crate) fn return_on_request(&mut self, returns: u32) -> bool {
        if std::mem::replace(&mut self.history.returns, returns) == returns {
            return true;
        }
        let now = (self.zoom, self.offset);
        // A movement that came back to its start left a place that shows the same.
        while let Some(place) = self.history.places.pop() {
            if place != now {
                (self.zoom, self.offset) = place;
                return true;
            }
        }
        false
    }

    /// The wheel changes the zoom, the middle button moves the sheet or, with two clicks, fits it.
    /// The left button does this only while a command for it runs.
    pub(super) fn navigate(
        &mut self,
        ui: &Ui,
        (area, size_mm): (WorkspaceArea, [f64; 2]),
        drag: Option<GuiSheetDrag>,
    ) {
        if ui.is_mouse_double_clicked(MouseButton::Middle) {
            return self.fit();
        }
        let pointer = ui.io().mouse_pos;
        self.record_drag_start(ui, drag, pointer);
        let left = drag.filter(|_| ui.is_mouse_down(MouseButton::Left));
        let middle = ui
            .is_mouse_down(MouseButton::Middle)
            .then_some(GuiSheetDrag::Pan);
        if let Some(drag) = left.or(middle) {
            self.drag_by((area, size_mm), drag, ui.io().mouse_delta);
        }
        self.wheel((area, size_mm), pointer, ui.io().mouse_wheel);
    }

    fn record_drag_start(&mut self, ui: &Ui, drag: Option<GuiSheetDrag>, pointer: [f32; 2]) {
        let left = ui.is_mouse_clicked(MouseButton::Left) && drag.is_some();
        if left || ui.is_mouse_clicked(MouseButton::Middle) {
            self.remember();
            self.history.grip = pointer;
        }
    }

    pub(crate) fn drag_by(
        &mut self,
        (area, size_mm): (WorkspaceArea, [f64; 2]),
        drag: GuiSheetDrag,
        moved: [f32; 2],
    ) {
        match drag {
            GuiSheetDrag::Pan => {
                self.offset = [0, 1].map(|axis| self.offset[axis] + moved[axis]);
            }
            GuiSheetDrag::Box => {}
            GuiSheetDrag::Zoom => {
                let grip = self.history.grip;
                self.zoom_at(area, size_mm, grip, -moved[1] / PIXELS_PER_NOTCH);
            }
        }
    }

    pub(crate) fn wheel(
        &mut self,
        (area, size_mm): (WorkspaceArea, [f64; 2]),
        pointer: [f32; 2],
        notches: f32,
    ) {
        if notches == 0. {
            return;
        }
        if self.history.wheel_at != Some(pointer) {
            self.remember();
            self.history.wheel_at = Some(pointer);
        }
        self.zoom_at(area, size_mm, pointer, notches);
    }
}

#[cfg(test)]
#[path = "sheet_motion_tests.rs"]
mod tests;
