// SPDX-License-Identifier: GPL-2.0-only
//! Scope ImGui style and drawing operations without passing vector classes through the ABI.
use imgui::{ImColor32, StyleColor, Ui, sys};

unsafe extern "C" {
    fn oblikovati_gui_push_style_vector(index: i32, x: f32, y: f32);
    fn oblikovati_gui_push_style_color(index: i32, r: f32, g: f32, b: f32, a: f32);
    fn oblikovati_gui_filled_circle(x: f32, y: f32, radius: f32, color: u32);
    fn oblikovati_gui_line(x1: f32, y1: f32, x2: f32, y2: f32, color: u32);
    fn oblikovati_gui_image(texture: usize, width: f32, height: f32);
    fn oblikovati_gui_invisible_button(label: *const std::ffi::c_char, width: f32, height: f32);
    fn oblikovati_gui_filled_rect(x1: f32, y1: f32, x2: f32, y2: f32, color: u32);
    fn oblikovati_gui_document_tab_underline();
}

pub(crate) struct StyleVector<'ui> {
    _ui: &'ui Ui,
}

impl Drop for StyleVector<'_> {
    fn drop(&mut self) {
        // SAFETY: the active frame and its matching style push live for this guard.
        unsafe { sys::igPopStyleVar(1) };
    }
}

pub(crate) fn window_min_size(ui: &Ui, size: [f32; 2]) -> StyleVector<'_> {
    push_vector(ui, sys::ImGuiStyleVar_WindowMinSize, size)
}

pub(crate) fn window_padding(ui: &Ui, padding: [f32; 2]) -> StyleVector<'_> {
    push_vector(ui, sys::ImGuiStyleVar_WindowPadding, padding)
}

pub(crate) fn frame_padding(ui: &Ui, padding: [f32; 2]) -> StyleVector<'_> {
    push_vector(ui, sys::ImGuiStyleVar_FramePadding, padding)
}

fn push_vector(ui: &Ui, style: sys::ImGuiStyleVar_, [x, y]: [f32; 2]) -> StyleVector<'_> {
    // SAFETY: the active frame owns the style stack, and the private callers use vector slots.
    unsafe { oblikovati_gui_push_style_vector(style as i32, x, y) };
    StyleVector { _ui: ui }
}

pub(crate) struct StyleColorGuard<'ui> {
    _ui: &'ui Ui,
}

impl Drop for StyleColorGuard<'_> {
    fn drop(&mut self) {
        // SAFETY: the active frame and its matching color push live for this guard.
        unsafe { sys::igPopStyleColor(1) };
    }
}

pub(crate) fn push_style_color(
    ui: &Ui,
    slot: StyleColor,
    [r, g, b, a]: [f32; 4],
) -> StyleColorGuard<'_> {
    // SAFETY: the active frame owns the color stack, and the caller supplies a valid style slot.
    unsafe { oblikovati_gui_push_style_color(slot as i32, r, g, b, a) };
    StyleColorGuard { _ui: ui }
}

pub(crate) fn filled_circle(_: &Ui, [x, y]: [f32; 2], radius: f32, color: [f32; 4]) {
    // SAFETY: the borrowed UI owns the active window draw list for this call.
    unsafe { oblikovati_gui_filled_circle(x, y, radius, ImColor32::from(color).to_bits()) };
}

pub(crate) fn line(_: &Ui, [x1, y1]: [f32; 2], [x2, y2]: [f32; 2], color: [f32; 4]) {
    // SAFETY: the borrowed UI owns the active window draw list for this call.
    unsafe { oblikovati_gui_line(x1, y1, x2, y2, ImColor32::from(color).to_bits()) };
}

/// Draw a texture with default UVs, tint and border without passing ImGui vectors across the ABI.
pub(crate) fn image(_: &Ui, texture: usize, size: [f32; 2]) {
    // SAFETY: the UI frame owns the draw list and retains the texture ID in its draw commands.
    unsafe { oblikovati_gui_image(texture, size[0], size[1]) };
}

/// Reserve an interactive hit area without passing an ImGui vector across the ABI.
pub(crate) fn invisible_button(_: &Ui, label: &std::ffi::CStr, size: [f32; 2]) {
    // SAFETY: the label and live UI are borrowed for the whole native call.
    unsafe { oblikovati_gui_invisible_button(label.as_ptr(), size[0], size[1]) };
}

pub(crate) fn filled_rect(_: &Ui, [x1, y1]: [f32; 2], [x2, y2]: [f32; 2], color: ImColor32) {
    // SAFETY: the borrowed UI retains the active window draw list for this call.
    unsafe { oblikovati_gui_filled_rect(x1, y1, x2, y2, color.to_bits()) };
}

pub(crate) fn document_tab_underline(_: &Ui) {
    // SAFETY: the current tab item and strip window stay live for the native draw call.
    unsafe { oblikovati_gui_document_tab_underline() };
}

/// Fill adjacent quads without feathering their shared edges. The caller draws the outer stroke.
pub(crate) fn fill_joined_quads(_: &Ui, quads: &[[[f32; 2]; 4]], color: [f32; 4]) {
    let color = ImColor32::from(color).to_bits();
    // SAFETY: the active UI frame owns the draw list, and each call consumes its points
    // synchronously.
    unsafe {
        let list = sys::igGetWindowDrawList();
        let flags = (*list).Flags;
        (*list).Flags &= !(sys::ImDrawListFlags_AntiAliasedFill as sys::ImDrawListFlags);
        for quad in quads {
            let points = quad.map(|[x, y]| sys::ImVec2 { x, y });
            sys::ImDrawList_AddConvexPolyFilled(list, points.as_ptr(), 4, color);
        }
        (*list).Flags = flags;
    }
}
