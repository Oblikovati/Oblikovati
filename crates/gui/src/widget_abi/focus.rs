// SPDX-License-Identifier: GPL-2.0-only
//! Where the keyboard is. The safe binding has no flag that leaves out the open lists.

/// The window or a part of it has the keyboard; false while a list of the window is open.
pub(crate) fn window_has_keyboard(_ui: &imgui::Ui) -> bool {
    let flags =
        imgui::sys::ImGuiFocusedFlags_ChildWindows | imgui::sys::ImGuiFocusedFlags_NoPopupHierarchy;
    // SAFETY: `_ui` proves that a frame is open, which is all that the query needs.
    unsafe { imgui::sys::igIsWindowFocused(flags as i32) }
}

/// Draw and hit-test a control inside the current window's titlebar band.
/// Example: `with_titlebar_clip_rect(ui, || { ... })` places a titlebar action above the body.
pub(crate) fn with_titlebar_clip_rect(ui: &imgui::Ui, draw: impl FnOnce()) {
    let [wx, wy] = ui.window_pos();
    let min = imgui::sys::ImVec2 { x: wx, y: wy };
    let max = imgui::sys::ImVec2 {
        x: wx + ui.window_size()[0],
        y: wy + ui.frame_height(),
    };
    // SAFETY: `igPushClipRect` and `igPopClipRect` are paired inside the active ImGui window.
    unsafe {
        imgui::sys::igPushClipRect(min, max, false);
    }
    draw();
    // SAFETY: Matches the `igPushClipRect` pushed above within the same ImGui window frame.
    unsafe {
        imgui::sys::igPopClipRect();
    }
}
