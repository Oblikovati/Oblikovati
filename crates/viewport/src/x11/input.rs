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
/// The copied pointer values must come from the owning connection.
pub(super) fn translate_native_pointer(
    owner: *mut xlib::Display,
    event: xlib::XEvent,
) -> Option<ViewportInput> {
    // SAFETY: the event is from Xlib, and `any` is the common start of each member of the union.
    let source = unsafe { event.any.display };
    if owner.is_null() || source != owner {
        return None;
    }
    match event.get_type() {
        // SAFETY: the type of the event is a button type, thus Xlib filled `button`.
        xlib::ButtonPress | xlib::ButtonRelease => button_input(unsafe { event.button }),
        xlib::MotionNotify => {
            // SAFETY: the type of the event is `MotionNotify`, thus Xlib filled `motion`.
            Some(motion_input(unsafe { event.motion }))
        }
        _ => None,
    }
}
fn motion_input(pointer: xlib::XMotionEvent) -> ViewportInput {
    ViewportInput::Motion {
        position: [pointer.x, pointer.y],
        modifiers: copied_modifiers(pointer.state),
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
/// What the time of a press tells; the wheel has buttons too, but no clicks.
pub(super) fn repeated_press(
    clock: &crate::press_clock::PressClock,
    event: xlib::XEvent,
) -> Option<ViewportInput> {
    if event.get_type() != xlib::ButtonPress {
        return None;
    }
    // SAFETY: the type of the event is `ButtonPress`, thus Xlib filled `button`.
    let press = unsafe { event.button };
    let button = copied_button(press.button)?;
    // The protocol has a time of 32 bits in a longer C type.
    let is_repeated = clock.is_repeated(button, press.time as u32);
    Some(ViewportInput::RepeatedPress(is_repeated))
}
#[cfg(test)]
mod tests;
