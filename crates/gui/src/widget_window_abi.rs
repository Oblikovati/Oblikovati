// SPDX-License-Identifier: GPL-2.0-only
//! Keep ImGui next-window positions, pivots and sizes scalar across the Rust boundary.
use imgui::{Condition, StyleColor, Ui};

unsafe extern "C" {
    fn oblikovati_gui_window_position(x: f32, y: f32, pivot_x: f32, pivot_y: f32, condition: i32);
    fn oblikovati_gui_window_size(width: f32, height: f32, condition: i32);
}

/// Prepare a window through scalar ABI calls; example: `window_geometry(ui, [0.,0.], [640.,480.], Condition::Always)`.
pub(crate) fn window_geometry(ui: &Ui, position: [f32; 2], size: [f32; 2], condition: Condition) {
    window_position(ui, position, condition);
    window_size(ui, size, condition);
}
/// Set just the origin, for example `window_position(ui, [24., 42.], Condition::Always)`.
pub(crate) fn window_position(ui: &Ui, position: [f32; 2], condition: Condition) {
    window_position_with_pivot(ui, position, [0.; 2], condition);
}
/// Anchor a window by a corner or edge, for example `window_position_with_pivot(ui, at, [0.5, 1.], Condition::Always)`.
pub(crate) fn window_position_with_pivot(
    _: &Ui,
    [x, y]: [f32; 2],
    [pivot_x, pivot_y]: [f32; 2],
    condition: Condition,
) {
    if condition != Condition::Never {
        // SAFETY: the live Ui owns this thread's context; only scalars cross into C++ (#3803).
        unsafe { oblikovati_gui_window_position(x, y, pivot_x, pivot_y, condition as i32) };
    }
}
/// Set just the size, for example `window_size(ui, [640., 480.], Condition::FirstUseEver)`.
pub(crate) fn window_size(_: &Ui, [width, height]: [f32; 2], condition: Condition) {
    if condition != Condition::Never {
        // SAFETY: the live Ui owns this thread's context; only scalars cross into C++ (#3803).
        unsafe { oblikovati_gui_window_size(width, height, condition as i32) };
    }
}
/// Place the next window where it first appears; example: a list opened beside its menu row.
pub(crate) fn next_window_position(ui: &Ui, position: [f32; 2]) {
    window_position(ui, position, Condition::Appearing);
}

/// True while input that arrived for this frame waits for a later one: the library shows only one
/// change of a button in each frame, thus clicks that arrive together take several frames.
pub(crate) fn input_waits(_: &Ui) -> bool {
    current_queue_has_input()
}

/// True between two frames while the library keeps input for the next one.
/// Example: `library_has_input(&self.context)` before the engine adds input.
pub(crate) fn library_has_input(_: &imgui::Context) -> bool {
    current_queue_has_input()
}

fn current_queue_has_input() -> bool {
    // SAFETY: the caller has the context of this thread, and this reads one number of it.
    let context = unsafe { imgui::sys::igGetCurrentContext().as_ref() };
    context.is_some_and(|context| context.InputEventsQueue.Size > 0)
}

/// The veil over the application behind a modal window. The library draws it at the end of the
/// frame, thus a color that a window pushes for its own drawing has no effect on it (#4429).
#[derive(Debug, Default)]
pub(crate) struct ModalVeil {
    /// The color of the theme, while there is no veil.
    lifted: Option<[f32; 4]>,
}

impl ModalVeil {
    /// Show the application in its own colors behind the open window, or bring the veil back.
    /// Example: `self.veil.lift(ui, self.is_open)` in each frame.
    pub(crate) fn lift(&mut self, ui: &Ui, is_lifted: bool) {
        let now = ui.style_color(StyleColor::ModalWindowDimBg);
        if !is_lifted {
            if let Some(color) = self.lifted.take() {
                set_veil(color);
            }
        } else if now != [0.; 4] {
            // The theme can change while the window is open.
            self.lifted = Some(now);
            set_veil([0.; 4]);
        }
    }
}

fn set_veil([x, y, z, w]: [f32; 4]) {
    // SAFETY: the caller has the frame of the active context, and this writes one color of its
    // style.
    if let Some(style) = unsafe { imgui::sys::igGetStyle().as_mut() } {
        style.Colors[StyleColor::ModalWindowDimBg as usize] = imgui::sys::ImVec4 { x, y, z, w };
    }
}

#[cfg(test)]
#[path = "widget_window_abi_tests.rs"]
mod tests;
