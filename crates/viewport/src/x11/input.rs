// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{ViewportButton, ViewportInput, ViewportModifiers};
pub(super) fn copied_modifiers(state: u32) -> ViewportModifiers {
    ViewportModifiers {
        shift: state & xlib::ShiftMask != 0,
        control: state & xlib::ControlMask != 0,
        alt: state & (xlib::Mod1Mask | xlib::Mod5Mask) != 0,
        super_key: state & xlib::Mod4Mask != 0,
    }
}
fn copied_button(button: u32) -> Option<ViewportButton> {
    match button {
        1 => Some(ViewportButton::Left),
        2 => Some(ViewportButton::Middle),
        3 => Some(ViewportButton::Right),
        _ => None,
    }
}
pub(super) fn translate_native_pointer(
    owner: *mut xlib::Display,
    event: xlib::XEvent,
) -> Option<ViewportInput> {
    // Copied pointer values must come from the owning connection.
    if owner.is_null() || unsafe { event.any.display } != owner {
        return None;
    }
    match event.get_type() {
        xlib::ButtonPress | xlib::ButtonRelease => button_input(unsafe { event.button }),
        xlib::MotionNotify => {
            let pointer = unsafe { event.motion };
            Some(ViewportInput::Motion {
                position: [pointer.x, pointer.y],
                modifiers: copied_modifiers(pointer.state),
            })
        }
        _ => None,
    }
}
fn button_input(pointer: xlib::XButtonEvent) -> Option<ViewportInput> {
    let position = [pointer.x, pointer.y];
    let pressed = pointer.type_ == xlib::ButtonPress;
    if matches!(pointer.button, 4 | 5) {
        return pressed.then_some(ViewportInput::Wheel {
            notches: if pointer.button == 4 { 1 } else { -1 },
            position,
        });
    }
    Some(ViewportInput::Button {
        button: copied_button(pointer.button)?,
        pressed,
        position,
        modifiers: copied_modifiers(pointer.state),
    })
}
#[cfg(test)]
#[path = "../../tests/x11_input.rs"]
mod tests;
