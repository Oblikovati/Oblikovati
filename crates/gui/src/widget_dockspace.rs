// SPDX-License-Identifier: GPL-2.0-only
//! Scalar ABI for workspace dockspace geometry and hit testing.
use imgui::{ImString, Ui};
use std::num::NonZeroU32;

unsafe extern "C" {
    fn oblikovati_gui_rest_pointer_hover();
    fn oblikovati_gui_workspace_dockspace(width: f32, height: f32) -> u32;
    fn oblikovati_gui_outer_dockspace(
        width: f32,
        height: f32,
        seed_asset_dock: bool,
        anchor: *mut u32,
    ) -> u32;
    fn oblikovati_gui_prepare_dock_hit_test(x: f32, y: f32);
    fn oblikovati_gui_exchange_model_dock_tab(selected: u32) -> u32;
    fn oblikovati_gui_outer_bottom_span(id: u32, left: *mut f32, right: *mut f32) -> bool;
    fn oblikovati_gui_dockspace_center(
        id: u32,
        left: *mut f32,
        top: *mut f32,
        right: *mut f32,
        bottom: *mut f32,
    ) -> bool;
    fn oblikovati_gui_dock_window_at(
        title: *const std::ffi::c_char,
        side: i32,
        size: f32,
        again: bool,
    ) -> bool;
    fn oblikovati_gui_follow_tab_group(
        title: *const std::ffi::c_char,
        group: *const std::ffi::c_char,
    );
    fn oblikovati_gui_dock_window_beside(
        title: *const std::ffi::c_char,
        group: *const std::ffi::c_char,
    ) -> bool;
    fn oblikovati_gui_close_dock_tab(title: *const std::ffi::c_char);
    fn oblikovati_gui_dock_tab_is_selected(title: *const std::ffi::c_char) -> bool;
    fn oblikovati_gui_panel_tab(title: *const std::ffi::c_char, bounds: *mut f32) -> bool;
    fn oblikovati_gui_dock_tab_button(index: u32, bounds: *mut f32) -> u32;
    #[cfg(test)]
    fn oblikovati_gui_dock_selected_tab_id(title: *const std::ffi::c_char) -> u32;
    #[cfg(test)]
    fn oblikovati_gui_select_dock_tab(title: *const std::ffi::c_char);
}

/// Read the current Model dock tab and queue an optional replacement before the next frame.
pub(crate) fn exchange_model_dock_tab(
    _: &imgui::Context,
    selection: Option<NonZeroU32>,
) -> Option<NonZeroU32> {
    // SAFETY: the frame engine owns the current ImGui context and only scalar IDs cross the ABI.
    NonZeroU32::new(unsafe {
        oblikovati_gui_exchange_model_dock_tab(selection.map_or(0, NonZeroU32::get))
    })
}

/// Route the next drag frame to the outer target when the pointer is over it.
/// Example: `prepare_dock_hit_test(position)` before starting the next ImGui frame.
pub(crate) fn prepare_dock_hit_test(position: [f32; 2]) {
    // SAFETY: the frame engine owns the current context, and C++ stops when a window or node is
    // absent.
    unsafe { oblikovati_gui_prepare_dock_hit_test(position[0], position[1]) };
}
/// Open a panel for the first time in the dock where the browser is now.
/// Example: `follow_tab_group("Log", "Model")` when the user asks for the Log panel.
pub(crate) fn follow_tab_group(title: &str, group: &str) {
    let (title, group) = (ImString::new(title), ImString::new(group));
    // SAFETY: C++ reads the strings only during the call, in the context that the frame owns.
    unsafe { oblikovati_gui_follow_tab_group(title.as_ptr().cast(), group.as_ptr().cast()) }
}
/// A pointer that rests opens no submenu until it moves; example: after Escape closed a submenu.
pub(crate) fn rest_pointer_hover(_: &Ui) {
    // SAFETY: the borrowed UI keeps the context live during the call.
    unsafe { oblikovati_gui_rest_pointer_hover() };
}
/// Draw a dockspace in the current host and return its central bounds when available.
/// Example: `workspace_dockspace(ui, [800., 600.])` in a transparent host window.
pub(crate) fn workspace_dockspace(_: &Ui, size: [f32; 2]) -> Option<[f32; 4]> {
    // SAFETY: the borrowed Ui keeps the host window active, and only scalars cross the ABI.
    let id = unsafe { oblikovati_gui_workspace_dockspace(size[0], size[1]) };
    dockspace_center(id)
}
/// Draw the outer workspace, including the default Model dock.
/// Example: `outer_dockspace(ui, [800., 600.], false, &mut anchor)` in its host.
pub(crate) fn outer_dockspace(
    _: &Ui,
    size: [f32; 2],
    seed_asset_dock: bool,
    anchor: &mut u32,
) -> Option<([f32; 4], Option<[f32; 2]>)> {
    // SAFETY: the native helper updates the anchor while the same GUI frame owns this reference.
    let id = unsafe { oblikovati_gui_outer_dockspace(size[0], size[1], seed_asset_dock, anchor) };
    let mut span = [0.; 2];
    let [left, right] = &mut span;
    // SAFETY: `left` and `right` are live, separate numbers, and C++ writes them only during the
    // call.
    let has_bottom = unsafe { oblikovati_gui_outer_bottom_span(id, left, right) };
    dockspace_center(id).map(|center| (center, has_bottom.then_some(span)))
}

fn dockspace_center(id: u32) -> Option<[f32; 4]> {
    let mut bounds = [0.; 4];
    let [left, top, right, bottom] = &mut bounds;
    // SAFETY: the four numbers are live and separate, and C++ writes them only during the call.
    let found = unsafe { oblikovati_gui_dockspace_center(id, left, top, right, bottom) };
    found.then_some(bounds)
}

/// Compute the exact ImGui window identity, including `###` semantics (#4073).
pub(crate) fn dock_window_identity(title: &std::ffi::CStr) -> u32 {
    // SAFETY: the text is NUL-terminated, and length 0 tells ImGui to read up to that NUL.
    unsafe { imgui::sys::igImHashStr(title.as_ptr(), 0, 0) }
}

/// The side of the workspace where a new window gets its first place.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DockSide {
    Left = 1,
    Right = 2,
    Bottom = 3,
}

/// Give a new window its first place at a side of the workspace. A window that the user placed
/// stays there. The result is false while the dock area does not exist.
/// Example: `dock_window_at("Results", DockSide::Right, 320.)`.
pub(crate) fn dock_window_at(title: &str, side: DockSide, size: f32) -> bool {
    place_at(title, side, size, false)
}

/// Move a window to a side of the workspace, also when the user placed it, and give the dock its
/// size: at most 45 % of the width or 35 % of the height.
/// Example: `move_window_to("Model", DockSide::Right, 280.)`.
pub(crate) fn move_window_to(title: &str, side: DockSide, size: f32) -> bool {
    place_at(title, side, size, true)
}

fn place_at(title: &str, side: DockSide, size: f32, again: bool) -> bool {
    let title = ImString::new(title);
    // SAFETY: the GUI thread owns the context, and C++ copies the title.
    unsafe { oblikovati_gui_dock_window_at(title.as_ptr().cast(), side as i32, size, again) }
}

/// Give a new window its first place as a tab beside `group`; false while `group` has no dock.
/// Example: `dock_window_beside("Results", "Model")`.
pub(crate) fn dock_window_beside(title: &str, group: &str) -> bool {
    let [title, group] = [title, group].map(ImString::new);
    // SAFETY: the GUI thread owns the context, and C++ copies both titles.
    unsafe { oblikovati_gui_dock_window_beside(title.as_ptr().cast(), group.as_ptr().cast()) }
}

/// Put the next window at `origin` in this frame, also when the user moved it before.
pub(crate) fn place_next_window(_: &Ui, [x, y]: [f32; 2]) {
    use imgui::sys;
    let zero = sys::ImVec2 { x: 0., y: 0. };
    // SAFETY: the active UI frame reads this place in its next Begin.
    unsafe { sys::igSetNextWindowPos(sys::ImVec2 { x, y }, sys::ImGuiCond_Always as i32, zero) };
}

/// Notify ImGui of a validated programmatic dock tab closure (#4073).
pub(crate) fn close_dock_tab(_ui: &Ui, title: &std::ffi::CStr) {
    // SAFETY: the live Ui owns the context, and C++ checks the window and tab bar's readiness.
    unsafe { oblikovati_gui_close_dock_tab(title.as_ptr()) };
}

/// Report whether `title` is currently the selected/visible tab in its ImGui dock node.
pub(crate) fn dock_tab_is_selected(_ui: &Ui, title: &std::ffi::CStr) -> bool {
    // SAFETY: the borrowed Ui keeps the context alive; C++ reads the terminated title during the
    // call only.
    unsafe { oblikovati_gui_dock_tab_is_selected(title.as_ptr()) }
}

/// The place of the tab of a panel, or of its title bar while the panel floats alone.
///
/// # Example
/// `panel_tab(ui, c"Model")` is `None` while the browser is closed.
pub(crate) fn panel_tab(_ui: &Ui, title: &std::ffi::CStr) -> Option<[f32; 4]> {
    let mut bounds = [0.; 4];
    // SAFETY: the native side reads a terminated text and writes four numbers.
    let shown = unsafe { oblikovati_gui_panel_tab(title.as_ptr(), bounds.as_mut_ptr()) };
    shown.then_some(bounds)
}

/// The action code and the place of the control `index` beside the dock tabs of this frame.
///
/// # Example
/// `dock_tab_button(ui, 0)` is the first control, or `None` when the dock shows no control.
pub(crate) fn dock_tab_button(_ui: &Ui, index: u32) -> Option<(u32, [f32; 4])> {
    let mut bounds = [0.; 4];
    // SAFETY: the native side writes four numbers, and only while the control exists.
    let action = unsafe { oblikovati_gui_dock_tab_button(index, bounds.as_mut_ptr()) };
    (action != 0).then_some((action, bounds))
}

/// Read the selected tab identity in the ImGui dock node owning `title`.
#[cfg(test)]
pub(crate) fn dock_selected_tab_id(_ui: &Ui, title: &std::ffi::CStr) -> u32 {
    // SAFETY: the borrowed Ui keeps the context alive; C++ reads the terminated title during the
    // call only.
    unsafe { oblikovati_gui_dock_selected_tab_id(title.as_ptr()) }
}

/// Select `title`'s tab in its live ImGui dock node.
#[cfg(test)]
pub(crate) fn select_dock_tab(_ui: &Ui, title: &std::ffi::CStr) {
    // SAFETY: the borrowed Ui keeps the context alive, and C++ stops when the window has no dock
    // node.
    unsafe { oblikovati_gui_select_dock_tab(title.as_ptr()) };
}
