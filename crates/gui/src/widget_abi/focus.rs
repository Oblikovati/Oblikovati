// SPDX-License-Identifier: GPL-2.0-only
//! Where the keyboard is. The safe binding has no flag that leaves out the open lists.

/// The window or a part of it has the keyboard; false while a list of the window is open.
pub(crate) fn window_has_keyboard(_ui: &imgui::Ui) -> bool {
    let flags =
        imgui::sys::ImGuiFocusedFlags_ChildWindows | imgui::sys::ImGuiFocusedFlags_NoPopupHierarchy;
    // SAFETY: `_ui` proves that a frame is open, which is all that the query needs.
    unsafe { imgui::sys::igIsWindowFocused(flags as i32) }
}
