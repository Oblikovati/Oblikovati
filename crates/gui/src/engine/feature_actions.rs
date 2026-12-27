// SPDX-License-Identifier: GPL-2.0-only
//! Frame capture helper for `GuiFrameEngine`.

pub(in crate::engine) fn finish_frame_capture(
    capture: &mut crate::GuiInputCapture,
    ribbon: &crate::ribbon::DocumentRibbon,
    events: &[crate::GuiInputEvent],
    (popup_open, dock_escape): (bool, bool),
    pointer_flags: (bool, bool, bool),
) {
    let has_text = events
        .iter()
        .any(|event| matches!(event, crate::GuiInputEvent::Text(_)));
    capture.text |= ribbon.tips.consumed || (ribbon.tips.active() && has_text);
    capture.popup = popup_open
        || dock_escape
        || ribbon.tips.consumed
        || ribbon.customization.escape_consumed
        || ribbon.customization.has_keyboard
        || ribbon.display.temporary_escape_consumed;
    capture.pointer |= pointer_flags.0 || pointer_flags.1 || pointer_flags.2;
}
