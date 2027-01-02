// SPDX-License-Identifier: GPL-2.0-only
//! The pointer over an item, and fast clicks at one place.

use imgui::Ui;

/// True for each second click in a fast row of clicks. The library counts on after a double click,
/// thus a second double click at the same place was lost: the lists of Customize move the next row
/// there. Example: `ui.is_item_hovered() && double_clicked(ui)`.
pub(crate) fn double_clicked(_: &Ui) -> bool {
    let left = imgui::sys::ImGuiMouseButton_Left as i32;
    // SAFETY: a live Ui owns the current context; only a button number and a count cross the ABI.
    let clicks = unsafe { imgui::sys::igGetMouseClickedCount(left) };
    clicks > 0 && clicks % 2 == 0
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

#[cfg(test)]
mod tests {
    use super::double_clicked;
    use imgui::MouseButton;

    #[test]
    fn four_fast_clicks_are_two_double_clicks() {
        let mut context = crate::test_context::create();
        context.set_ini_filename(None);
        let io = context.io_mut();
        io.display_size = [450., 300.];
        io.add_mouse_pos_event([50., 50.]);
        context.fonts().build_rgba32_texture();
        let mut found = Vec::new();
        for _ in 0..4 {
            for pressed in [true, false] {
                let io = context.io_mut();
                io.delta_time = 0.02;
                io.add_mouse_button_event(MouseButton::Left, pressed);
                let is_double = double_clicked(context.frame());
                context.render();
                if pressed {
                    found.push(is_double);
                } else {
                    assert!(!is_double);
                }
            }
        }
        assert_eq!(found, [false, true, false, true]);
    }

    /// A double-click became two clicks when its frames together took more than 0.3 s (#4429).
    #[test]
    fn slow_frames_do_not_divide_a_double_click() {
        assert!(second_press_in_slow_frames(true));
        assert!(!second_press_in_slow_frames(false));
    }

    fn second_press_in_slow_frames(repeated: bool) -> bool {
        use crate::{GuiInputEvent, GuiPointerButton::Left};
        let mut context = crate::test_context::create();
        context.set_ini_filename(None);
        context.io_mut().display_size = [450., 300.];
        context.fonts().build_rgba32_texture();
        let press = |pressed| GuiInputEvent::PointerButton {
            button: Left,
            pressed,
        };
        let mut is_double = false;
        for events in [
            vec![GuiInputEvent::PointerMoved([50., 50.])],
            vec![GuiInputEvent::RepeatedPress(false), press(true)],
            vec![press(false)],
            vec![GuiInputEvent::RepeatedPress(repeated), press(true)],
        ] {
            let io = context.io_mut();
            io.delta_time = 0.25;
            for event in &events {
                crate::input::apply_input(io, event, [1.; 2]);
            }
            is_double = double_clicked(context.frame());
            context.render();
        }
        is_double
    }
}
