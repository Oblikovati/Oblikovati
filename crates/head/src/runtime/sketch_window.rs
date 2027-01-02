// SPDX-License-Identifier: GPL-2.0-only
//! Select All in the open sketch, and the window that the user drags around its entities (#4429).

use super::{DesktopRuntime, sketch_marks::DRAG_START_PIXELS};
use oblikovati_gui::{GuiCommandState, GuiSelectionWindow};
use oblikovati_workspace::DocumentFiles;

pub(super) const SELECT_ALL: &str = "Sketch.SelectAll";
/// The drawn chords of a curve are at most this part of the pick radius away from it.
const CHORD_PART: f64 = 0.0125;

/// A press on a free place of the open sketch.
#[derive(Clone, Copy, Debug)]
pub(super) struct WindowPress {
    place: [i32; 2],
    /// The window adds to the selection.
    extend: bool,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn select_all_in_sketch(&mut self) -> Result<(), String> {
        if self.select_all_for_transform() {
            return Ok(());
        }
        if let Some(tool) = self.active_sketch_tool() {
            return Err(format!(
                "Select All: expected no active command, got {tool}"
            ));
        }
        self.close_sketch_pick_list();
        self.workspace.select_all_sketch_entities();
        self.report_sketch_selection();
        Ok(())
    }

    pub(super) fn begin_sketch_window(&mut self, extend: bool) {
        let place = self.sketch_cursor();
        self.frame.sketch_input.window_press = place.map(|place| WindowPress { place, extend });
    }

    /// The left button goes up. A window without a size is a click, which did its work already.
    pub(super) fn release_sketch_window(&mut self, position: [i32; 2]) {
        self.note_cursor(position);
        let window = self.dragged_window();
        let press = self.frame.sketch_input.window_press.take();
        let Some((window, press)) = window.zip(press) else {
            return;
        };
        if let Err(reason) = self.select_window(window, press.extend) {
            self.status_message = reason;
        }
    }

    /// A drag to the right takes only complete entities, a drag to the left also crossing ones.
    fn dragged_window(&self) -> Option<GuiSelectionWindow> {
        let from = self.frame.sketch_input.window_press?.place;
        let to = self.sketch_cursor()?;
        let is_idle = self.active_sketch().is_some() && self.active_sketch_tool().is_none();
        let has_size = (0..2).any(|axis| (to[axis] - from[axis]).abs() >= DRAG_START_PIXELS);
        (is_idle && has_size).then_some(GuiSelectionWindow {
            corners: [from, to],
            crossing: to[0] < from[0],
        })
    }

    fn select_window(&mut self, window: GuiSelectionWindow, extend: bool) -> Result<(), String> {
        let [[left, top], [right, bottom]] = window.corners;
        let plane = self.edited_sketch_plane()?;
        let (_, radius) = self.sketch_position([left, top])?;
        let mut corners = [[0.; 2]; 4];
        let pixels = [[left, top], [right, top], [right, bottom], [left, bottom]];
        for (corner, pixel) in corners.iter_mut().zip(pixels) {
            *corner = self.sketch_plane_point(plane, pixel)?;
        }
        let deflection = radius * CHORD_PART;
        self.workspace
            .select_sketch_window(corners, window.crossing, deflection, extend);
        self.report_sketch_selection();
        Ok(())
    }

    pub(super) fn apply_selection_window(&self, commands: &mut GuiCommandState) {
        commands.selection_window = self.dragged_window();
    }
}
