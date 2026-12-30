// SPDX-License-Identifier: GPL-2.0-only
use crate::accessible_controls::AccessibleControls;
use imgui::{ImColor32, ImString, SelectableFlags, Ui};
pub(crate) mod context;
pub(crate) mod focus;
pub(crate) use focus::with_titlebar_clip_rect;

#[path = "widget_dockspace.rs"]
mod dockspace;
pub(crate) use dockspace::{
    DockSide, close_dock_tab, dock_tab_button, dock_tab_is_selected, dock_window_at,
    dock_window_beside, dock_window_identity, exchange_model_dock_tab, follow_tab_group,
    move_window_to, outer_dockspace, panel_tab, place_next_window, prepare_dock_hit_test,
    rest_pointer_hover, workspace_dockspace,
};
#[cfg(test)]
pub(crate) use dockspace::{dock_selected_tab_id, select_dock_tab};
#[path = "widget_text_projection.rs"]
mod text_projection;
pub(crate) use text_projection::{projected_background_text, projected_text};
#[path = "widget_scroll_region.rs"]
mod scroll_region;
pub(crate) use scroll_region::{child_region, scroll_region};
#[path = "widget_scalars.rs"]
mod scalars;
pub(crate) use scalars::{
    StyleColorGuard, document_tab_underline, fill_joined_quads, filled_circle, filled_rect,
    frame_padding, image, invisible_button, line, push_style_color, window_min_size,
    window_padding,
};
#[path = "widget_window_abi.rs"]
mod window;
pub(crate) use window::{
    ModalVeil, input_waits, library_has_input, next_window_position, window_geometry,
    window_position, window_position_with_pivot, window_size,
};
#[path = "widget_control_abi.rs"]
mod control;
#[cfg(test)]
pub(crate) use control::{begin_table, selectable_sized};
pub(crate) use control::{
    begin_table_with_sizing, input_text_multiline, input_text_multiline_always,
};
#[cfg(test)]
#[path = "widget_abi/text_line_advance_tests.rs"]
mod text_line_advance_tests;
unsafe extern "C" {
    fn oblikovati_gui_gallery_selectable(
        label: *const std::ffi::c_char,
        selected: bool,
        width: f32,
        double_click: bool,
    ) -> bool;
    #[cfg(test)]
    fn oblikovati_gui_push_text_line_advance(factor: f32) -> f32;
    #[cfg(test)]
    fn oblikovati_gui_pop_text_line_advance(original: f32);
    fn oblikovati_gui_window_is_moving() -> bool;
    fn oblikovati_gui_current_item_disabled() -> bool;
    fn oblikovati_gui_ensure_tabbed_window(title: *const u8, group: *const u8);
    fn oblikovati_gui_draw_dock_tab_actions() -> u32;
    fn oblikovati_gui_draw_workspace_panel_menu() -> u32;
    fn oblikovati_gui_icon_button(
        label: *const u8,
        texture: u32,
        width: f32,
        height: f32,
        icon_width: f32,
        icon_height: f32,
        large: bool,
        show_caption: bool,
    ) -> bool;
    fn oblikovati_gui_fit_dialog(
        title: *const u8,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        reset_size_on_reopen: bool,
        companion: *const std::ffi::c_char,
        companion_height: f32,
    );
    fn oblikovati_gui_dummy(width: f32, height: f32);
    fn oblikovati_gui_window_is_docked() -> bool;
    fn oblikovati_gui_cursor_position(x: f32, y: f32);
    fn oblikovati_gui_button(label: *const u8, width: f32, height: f32, selected: bool) -> bool;
    fn oblikovati_gui_selectable(label: *const u8, selected: bool, flags: i32) -> bool;
    fn oblikovati_gui_literal_text(
        text: *const u8,
        length: usize,
        x: f32,
        y: f32,
        color: u32,
        background: bool,
    );
    fn oblikovati_gui_sized_text(
        text: *const u8,
        length: usize,
        x: f32,
        y: f32,
        height: f32,
        color: u32,
    );
}
/// Set the row height for one native multiline input, for example `text_line_advance(ui, 2.)`.
#[cfg(test)]
pub(crate) fn text_line_advance(ui: &Ui, factor: f32) -> Option<TextLineAdvance<'_>> {
    if factor == 1. || !(factor * ui.current_font_size()).is_finite() || factor <= 0. {
        return None;
    }
    // SAFETY: the UI frame owns the current font stack. The guard restores the original size
    // before any sibling widget reads it, including when the caller unwinds.
    let original = unsafe { oblikovati_gui_push_text_line_advance(factor) };
    Some(TextLineAdvance { original, _ui: ui })
}

#[cfg(test)]
pub(crate) struct TextLineAdvance<'ui> {
    original: f32,
    _ui: &'ui Ui,
}

#[cfg(test)]
impl Drop for TextLineAdvance<'_> {
    fn drop(&mut self) {
        // SAFETY: a borrowed Ui keeps the same frame and font stack live until this call returns.
        unsafe { oblikovati_gui_pop_text_line_advance(self.original) };
    }
}
/// Let workspace targets receive pointer input while an ImGui window is dragged.
/// Example: `moving_window(ui)` when drawing a fixed document-tab strip.
pub(crate) fn moving_window(_: &Ui) -> bool {
    // SAFETY: the borrowed Ui keeps the context alive, and C++ only reads one pointer of it.
    unsafe { oblikovati_gui_window_is_moving() }
}
/// Return `true` when Dear ImGui's active `BeginDisabled` stack currently disables items.
pub(crate) fn current_item_disabled(_: &Ui) -> bool {
    // SAFETY: C++ tests the context for null and reads one flag of it.
    unsafe { oblikovati_gui_current_item_disabled() }
}
/// Dock a newly-created tab beside its group window; existing placement remains user-controlled.
pub(crate) fn ensure_tabbed_window(_: &Ui, title: &str, group: &str) {
    let title = ImString::new(title);
    let group = ImString::new(group);
    // SAFETY: the UI frame owns the current ImGui context; C++ copies these strings immediately.
    unsafe {
        oblikovati_gui_ensure_tabbed_window(title.as_ptr().cast(), group.as_ptr().cast());
    }
}
/// Read the action selected from native ImGui dock-tab buttons after all windows are submitted.
pub(crate) fn dock_tab_action(_: &Ui) -> (Option<DockTabAction>, bool) {
    const DRAW_AGAIN: u32 = 1 << 31;
    // SAFETY: the borrowed Ui keeps the frame active, and C++ skips nodes without a live tab bar.
    let result = unsafe { oblikovati_gui_draw_dock_tab_actions() };
    (
        decode_dock_action(result & !DRAW_AGAIN),
        result & DRAW_AGAIN != 0,
    )
}
/// Draw the same panel menu when the workspace has no browser tabs.
/// Example: `workspace_panel_menu(ui)` inside the panel launcher overlay.
pub(crate) fn workspace_panel_menu(_: &Ui) -> Option<DockTabAction> {
    // SAFETY: the borrowed Ui keeps the current window active, and no pointer crosses the ABI.
    decode_dock_action(unsafe { oblikovati_gui_draw_workspace_panel_menu() })
}
fn decode_dock_action(code: u32) -> Option<DockTabAction> {
    match code {
        1 => Some(DockTabAction::ModelBrowser),
        2 => Some(DockTabAction::LogPanel),
        4 => Some(DockTabAction::Favorites),
        8 => Some(DockTabAction::MaterialBrowser),
        16 => Some(DockTabAction::AppearanceBrowser),
        32 => Some(DockTabAction::Parameters),
        64 => Some(DockTabAction::SelectionFilter),
        128 => Some(DockTabAction::HistoryBrowser),
        256 => Some(DockTabAction::Search),
        512 => Some(DockTabAction::ModelMenu),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DockTabAction {
    ModelBrowser,
    LogPanel,
    Favorites,
    MaterialBrowser,
    AppearanceBrowser,
    Parameters,
    SelectionFilter,
    HistoryBrowser,
    Search,
    ModelMenu,
}

/// Move the current window cursor; example: `cursor_position(ui, [16.,59.])` before a ribbon control.
pub(crate) fn cursor_position(_: &Ui, position: [f32; 2]) {
    // SAFETY: the Ui borrow keeps the current context and window alive for this scalar call.
    unsafe { oblikovati_gui_cursor_position(position[0], position[1]) };
}
/// Draw a sized command control; example: `button(ui, "Save", [0.;2])` uses natural sizing.
pub(crate) fn button(ui: &Ui, label: &str, size: [f32; 2]) -> bool {
    toggle_button(ui, label, size, false)
}
/// Draw an owned mode's pressed state through scalars; example: `toggle_button(ui, "Construction", [108.,18.], true)`.
pub(crate) fn toggle_button(ui: &Ui, label: &str, size: [f32; 2], selected: bool) -> bool {
    let raw = ImString::new(label);
    // SAFETY: ImString owns terminated UTF-8 bytes through the call; C++ retains no label pointer.
    let clicked = unsafe { oblikovati_gui_button(raw.as_ptr().cast(), size[0], size[1], selected) };
    crate::accessibility::record_button(ui, label, true);
    clicked
}
/// Draw a current-window row; example: `selectable(ui, "##row", true, true)` permits double-click activation.
pub(crate) fn selectable(ui: &Ui, label: &str, selected: bool, double_click: bool) -> bool {
    let flags = if double_click {
        SelectableFlags::ALLOW_DOUBLE_CLICK.bits()
    } else {
        0
    };
    let raw = ImString::new(label);
    // SAFETY: the label owner and Ui remain live; no C++ vector class crosses the ABI.
    let clicked = unsafe { oblikovati_gui_selectable(raw.as_ptr().cast(), selected, flags as i32) };
    report_choice(ui, label, selected);
    clicked
}
/// A row inside a dialog: a plain selectable would close the dialog that contains it.
/// Example: `dialog_selectable(ui, "Metric", true)` keeps the dialog open when pressed.
pub(crate) fn dialog_selectable(ui: &Ui, label: &str, selected: bool) -> bool {
    let flags = SelectableFlags::DONT_CLOSE_POPUPS.bits();
    let raw = ImString::new(label);
    // SAFETY: the label owner and Ui remain live; no C++ vector class crosses the ABI.
    let clicked = unsafe { oblikovati_gui_selectable(raw.as_ptr().cast(), selected, flags as i32) };
    report_choice(ui, label, selected);
    clicked
}
/// A list row tells its name and if it is the chosen one.
fn report_choice(ui: &Ui, label: &str, selected: bool) {
    let role = crate::GuiAccessibleRole::ListItem;
    crate::accessibility::record_last_item_checked(ui, role, label, true, Some(selected));
}
/// Draw a gallery header or row with its supplied width and keep the chooser open when pressed.
pub(crate) fn gallery_selectable(
    ui: &Ui,
    label: &str,
    selected: bool,
    width: f32,
    double_click: bool,
) -> bool {
    let raw = ImString::new(label);
    // SAFETY: the UI owns the context, and C++ consumes the label and constructs the vector size and color (#3803).
    let clicked =
        unsafe { oblikovati_gui_gallery_selectable(raw.as_ptr(), selected, width, double_click) };
    report_choice(ui, label, selected);
    clicked
}
/// A button naming its choice, and the list it opens; returns the row chosen this frame.
/// Example: `popup_choice(ui, "Design View: Primary", "##view", &rows)`.
pub(crate) fn popup_choice<Row: AsRef<str>>(
    ui: &Ui,
    label: &str,
    popup: &str,
    rows: &[Row],
) -> Option<usize> {
    if button(ui, label, [0.; 2]) {
        ui.open_popup(popup);
    }
    let _list = ui.popup_menu(popup)?;
    rows.iter().position(|row| ui.menu_row(row.as_ref()))
}
/// Draw fields that scroll above a fixed row of `below` pixels.
/// A panel that opens shows its first fields, not the place where the last panel stopped (#4434).
/// The keyboard goes through the fields and the row as in one window. With its own order, the area
/// would give the first focus to a button, and Enter would press Cancel in a new panel.
pub(crate) fn scrolling_fields(_: &Ui, id: &std::ffi::CStr, below: f32, draw: impl FnOnce()) {
    let size = imgui::sys::ImVec2 { x: 0., y: -below };
    let flags = imgui::sys::ImGuiWindowFlags_NavFlattened as i32;
    // SAFETY: the borrowed UI keeps the window live; End belongs to each Begin, also when hidden.
    if unsafe { imgui::sys::igBeginChild_Str(id.as_ptr(), size, false, flags) } {
        // SAFETY: the child window began above, thus the context has a current window.
        if unsafe { imgui::sys::igIsWindowAppearing() } {
            // SAFETY: the child window is still current, and only a scalar crosses the ABI.
            unsafe { imgui::sys::igSetScrollY_Float(0.) };
        }
        draw();
    }
    // SAFETY: this closes the child window that began above, as ImGui needs for each Begin.
    unsafe { imgui::sys::igEndChild() };
}
/// Focus the current window, for example after selecting a row with a secondary click.
pub(crate) fn focus_current_window(_: &Ui) {
    // SAFETY: the borrowed UI keeps the current window and its context live during the call.
    unsafe { imgui::sys::igSetWindowFocus_Nil() };
}
/// Leave no window focused; example: after the panel that held the keyboard has closed.
pub(crate) fn release_keyboard_focus(_: &Ui) {
    // SAFETY: a null name is the documented form for removing focus; no string crosses the ABI.
    unsafe { imgui::sys::igSetWindowFocus_Str(std::ptr::null()) };
}
/// Whether a list or dialog opened from inside the current popup is still open.
pub(crate) fn nested_popup_open(_: &Ui) -> bool {
    let flags = imgui::sys::ImGuiPopupFlags_AnyPopupId as i32;
    // SAFETY: a null identity is the documented form with AnyPopupId; no string crosses the ABI.
    unsafe { imgui::sys::igIsPopupOpen_Str(std::ptr::null(), flags) }
}
/// Check a named popup at the current menu level, such as `popup_is_open(ui, c"File")`.
pub(crate) fn popup_is_open(_: &Ui, label: &std::ffi::CStr) -> bool {
    // SAFETY: the Ui owns the context and the label is already NUL-terminated.
    unsafe { imgui::sys::igIsPopupOpen_Str(label.as_ptr(), 0) }
}
/// Whether any popup at any level is open; application keys wait for it.
pub(crate) fn any_popup_open(_: &Ui) -> bool {
    let flags =
        (imgui::sys::ImGuiPopupFlags_AnyPopupId | imgui::sys::ImGuiPopupFlags_AnyPopupLevel) as i32;
    // SAFETY: a null identity is the documented form with AnyPopupId; no string crosses the ABI.
    unsafe { imgui::sys::igIsPopupOpen_Str(std::ptr::null(), flags) }
}
/// Check pointer hover even after keyboard navigation; example: `item_mouse_hovered(ui)` after a row.
pub(crate) fn item_mouse_hovered(_: &Ui) -> bool {
    // SAFETY: the live Ui owns the context; imgui-rs omits this scalar flag.
    unsafe { imgui::sys::igIsItemHovered(imgui::sys::ImGuiHoveredFlags_NoNavOverride as i32) }
}
/// Check pointer hover on a disabled item after keyboard navigation; for example, a command tooltip.
pub(crate) fn disabled_item_mouse_hovered(_: &Ui) -> bool {
    let flags = imgui::sys::ImGuiHoveredFlags_NoNavOverride
        | imgui::sys::ImGuiHoveredFlags_AllowWhenDisabled;
    // SAFETY: the live Ui owns the context; imgui-rs omits the pointer-only flag.
    unsafe { imgui::sys::igIsItemHovered(flags as i32) }
}
/// Draw literal UTF-8 in the current window; example: `literal_text(ui, point, color, "Part##1")` preserves hashes.
pub(crate) fn literal_text(ui: &Ui, position: [f32; 2], color: [f32; 4], text: &str) {
    draw_literal_text(ui, position, color, text, false);
}
/// Draw below windows without a vector ABI; example: `background_literal_text(ui, point, color, "d0 = 10 mm")`.
pub(crate) fn background_literal_text(ui: &Ui, position: [f32; 2], color: [f32; 4], text: &str) {
    draw_literal_text(ui, position, color, text, true);
}
/// Draw in the current window with a given font height; example: `sized_text(ui, point, 9., color, "A3")`.
pub(crate) fn sized_text(_: &Ui, position: [f32; 2], height: f32, color: [f32; 4], text: &str) {
    let color: ImColor32 = color.into();
    // SAFETY: the byte slice outlives AddText, which copies its glyph vertices into the draw list.
    unsafe {
        oblikovati_gui_sized_text(
            text.as_ptr(),
            text.len(),
            position[0],
            position[1],
            height,
            color.to_bits(),
        )
    };
}
/// Turn all that `draw` adds to the current window around `pivot`, clockwise as the user sees it.
/// Example: `turned(ui, corner, 90., || sized_text(ui, corner, 9., ink, "A3"))`.
pub(crate) fn turned(_: &Ui, pivot: [f32; 2], clockwise_deg: f32, draw: impl FnOnce()) {
    use imgui::sys;
    // SAFETY: the UI frame owns the draw list, and nothing else draws between the two reads.
    let first = unsafe { (*sys::igGetWindowDrawList()).VtxBuffer.Size };
    draw();
    let (sin, cos) = clockwise_deg.to_radians().sin_cos();
    // SAFETY: `draw` only appended vertices, thus the range from `first` to the end is valid.
    let vertices = unsafe { &(*sys::igGetWindowDrawList()).VtxBuffer };
    let count = (vertices.Size - first).max(0) as usize;
    if count == 0 {
        return;
    }
    // SAFETY: `first + count == vertices.Size`, so `Data.add(first)` has `count` initialized vertices
    // uniquely owned by the current frame's draw list.
    let added = unsafe { std::slice::from_raw_parts_mut(vertices.Data.add(first as usize), count) };
    for vertex in added {
        let [x, y] = [vertex.pos.x - pivot[0], vertex.pos.y - pivot[1]];
        (vertex.pos.x, vertex.pos.y) = (pivot[0] + x * cos - y * sin, pivot[1] + x * sin + y * cos);
    }
}
fn draw_literal_text(_: &Ui, position: [f32; 2], color: [f32; 4], text: &str, background: bool) {
    let color: ImColor32 = color.into();
    // SAFETY: the byte slice outlives AddText, which copies its glyphs into the current draw list.
    unsafe {
        oblikovati_gui_literal_text(
            text.as_ptr(),
            text.len(),
            position[0],
            position[1],
            color.to_bits(),
            background,
        )
    };
}

#[cfg(test)]
#[path = "widget_abi/tests.rs"]
mod tests;

/// Reserve layout space through scalar ABI; example: `dummy(ui, [364.,0.])` keeps the Create grid's width.
pub(crate) fn dummy(_: &Ui, size: [f32; 2]) {
    // SAFETY: the owning frame retains the context; only C++ constructs the aggregate argument (#3803).
    unsafe { oblikovati_gui_dummy(size[0], size[1]) };
}

/// Keep a floating dialog inside the current content viewport while preserving valid user placement.
pub(crate) fn window_is_docked(_: &Ui) -> bool {
    // SAFETY: the Ui borrow keeps the active Dear ImGui window available.
    unsafe { oblikovati_gui_window_is_docked() }
}

/// Example: `fit_dialog(ui, "Parameters", [320.,8.], [540.,360.])` before opening that window.
pub(crate) fn fit_dialog(_: &Ui, title: &str, origin: [f32; 2], size: [f32; 2]) {
    fit_floating_dialog(title, origin, size, false, None);
}

/// Fit a dialog beside an active companion on open, for example Customize beside Shell.
pub(crate) fn fit_dialog_beside(
    _: &Ui,
    title: &str,
    origin: [f32; 2],
    size: [f32; 2],
    companion: (&std::ffi::CStr, f32),
) {
    fit_floating_dialog(title, origin, size, true, Some(companion));
}

fn fit_floating_dialog(
    title: &str,
    [x, y]: [f32; 2],
    [w, h]: [f32; 2],
    reset: bool,
    companion: Option<(&std::ffi::CStr, f32)>,
) {
    let title = ImString::new(title);
    let peer = companion.map_or(std::ptr::null(), |(peer, _)| peer.as_ptr());
    let peer_h = companion.map_or(0., |(_, height)| height);
    // SAFETY: the frame owns the current context; the live ID and scalar values are copied by C++ (#3803, #3850).
    unsafe { oblikovati_gui_fit_dialog(title.as_ptr().cast(), x, y, w, h, reset, peer, peer_h) };
}

/// Over a panel even while a popup just opened by the same click blocks the panel's hover state.
pub(crate) fn over_any_panel() -> imgui::WindowHoveredFlags {
    imgui::WindowHoveredFlags::ANY_WINDOW | imgui::WindowHoveredFlags::ALLOW_WHEN_BLOCKED_BY_POPUP
}
/// Scalar payload for an owned ribbon image; example: a 40px glyph above its caption.
pub(crate) struct IconButtonPresentation {
    pub texture: crate::GuiTextureKey,
    pub size: [f32; 2],
    pub icon: [f32; 2],
    pub large: bool,
    pub show_caption: bool,
}
/// Keep normal button identity and last-item state; example: `icon_button(ui, "Rectangle", presentation)`.
pub(crate) fn icon_button(ui: &Ui, label: &str, presentation: IconButtonPresentation) -> bool {
    let raw = ImString::new(label);
    // #3803: C++ owns all ImVec2/ImRect construction; only validated resource IDs cross ABI.
    // SAFETY: the NUL-terminated label stays live for this synchronous call; resource keys are scalars.
    let clicked = unsafe {
        oblikovati_gui_icon_button(
            raw.as_ptr().cast(),
            presentation.texture.raw() as u32,
            presentation.size[0],
            presentation.size[1],
            presentation.icon[0],
            presentation.icon[1],
            presentation.large,
            presentation.show_caption,
        )
    };
    crate::accessibility::record_button(ui, label, true);
    clicked
}

/// The part of the current window that shows its content, as left, top, right, and bottom.
/// Example: `let [_, top, _, bottom] = window_draw_clip(ui)` gives the visible rows of a list.
pub(crate) fn window_draw_clip(_ui: &Ui) -> [f32; 4] {
    let [mut minimum, mut maximum] = [imgui::sys::ImVec2 { x: 0., y: 0. }; 2];
    // SAFETY: the current window and its draw list remain live for the enclosing ImGui frame.
    unsafe {
        let list = imgui::sys::igGetWindowDrawList();
        imgui::sys::ImDrawList_GetClipRectMin(&mut minimum, list);
        imgui::sys::ImDrawList_GetClipRectMax(&mut maximum, list);
    };
    [minimum.x, minimum.y, maximum.x, maximum.y]
}

/// Find the active draw-list clip bottom; example: align a label within the window clip.
pub(crate) fn window_draw_clip_bottom(ui: &Ui) -> f32 {
    window_draw_clip(ui)[3]
}

/// The left, top corner and the right, bottom corner of the window that is drawn now.
pub(crate) fn window_bounds(ui: &imgui::Ui) -> [[f32; 2]; 2] {
    let position = ui.window_pos();
    let size = ui.window_size();
    [position, [position[0] + size[0], position[1] + size[1]]]
}

#[cfg(test)]
pub(crate) fn current_font_has_glyph(_ui: &Ui, ch: char) -> bool {
    // SAFETY: `igGetFont()` returns the active ImFont for this live ImGui frame;
    // `ImFont_FindGlyphNoFallback` returns null when the glyph is absent from the atlas.
    unsafe { !imgui::sys::ImFont_FindGlyphNoFallback(imgui::sys::igGetFont(), ch as u32).is_null() }
}
