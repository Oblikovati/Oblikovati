// SPDX-License-Identifier: GPL-2.0-only
//! AppKit `NSEvent` translation to `ViewportEvent` for mouse, scroll, keyboard, and text input.
use super::WindowEvents;
use crate::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers,
    macos_input::{
        appkit_point_to_physical, macos_event_milliseconds, macos_keycode_to_physical,
        macos_modifier_flags, macos_text_chars,
    },
};
use objc2_app_kit::{NSEvent, NSEventType, NSView, NSWindow};

/// Translate one AppKit `NSEvent` belonging to `window` into zero or more [`ViewportEvent`]s.
/// Returns `true` when the event was consumed as keyboard input so AppKit skips system beep.
pub(super) fn dispatch_event(
    events: &WindowEvents,
    window: &NSWindow,
    view: &NSView,
    event: &NSEvent,
) -> bool {
    let event_type = event.r#type();
    if dispatch_pointer(events, window, view, event, event_type) {
        return false;
    }
    dispatch_keyboard(events, event, event_type)
}

fn dispatch_pointer(
    events: &WindowEvents,
    window: &NSWindow,
    view: &NSView,
    event: &NSEvent,
    event_type: NSEventType,
) -> bool {
    let position = event_pixel_position(window, view, event);
    let modifiers = modifiers_of(event);
    dispatch_pointer_kind(events, event, event_type, position, modifiers)
}

fn dispatch_pointer_kind(
    events: &WindowEvents,
    event: &NSEvent,
    event_type: NSEventType,
    position: [i32; 2],
    modifiers: ViewportModifiers,
) -> bool {
    if is_pointer_motion(event_type) {
        push_motion(events, position, modifiers);
    } else if let Some((button, pressed)) = pointer_button(event_type) {
        push_press_time(events, event, button, pressed);
        push_button(events, button, pressed, position, modifiers);
    } else if event_type == NSEventType::ScrollWheel {
        push_scroll(events, event, position);
    } else {
        return false;
    }
    true
}

fn push_motion(events: &WindowEvents, position: [i32; 2], modifiers: ViewportModifiers) {
    events.push(ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers,
    }));
}

fn is_pointer_motion(event_type: NSEventType) -> bool {
    matches!(
        event_type,
        NSEventType::MouseMoved
            | NSEventType::LeftMouseDragged
            | NSEventType::RightMouseDragged
            | NSEventType::OtherMouseDragged
    )
}

fn pointer_button(event_type: NSEventType) -> Option<(ViewportButton, bool)> {
    match event_type {
        NSEventType::LeftMouseDown => Some((ViewportButton::Left, true)),
        NSEventType::LeftMouseUp => Some((ViewportButton::Left, false)),
        NSEventType::RightMouseDown => Some((ViewportButton::Right, true)),
        NSEventType::RightMouseUp => Some((ViewportButton::Right, false)),
        NSEventType::OtherMouseDown => Some((ViewportButton::Middle, true)),
        NSEventType::OtherMouseUp => Some((ViewportButton::Middle, false)),
        _ => None,
    }
}

fn dispatch_keyboard(events: &WindowEvents, event: &NSEvent, event_type: NSEventType) -> bool {
    let modifiers = modifiers_of(event);
    match event_type {
        NSEventType::KeyDown => {
            push_key_and_text(events, event, true, modifiers);
            !modifiers.super_key
        }
        NSEventType::KeyUp => {
            push_key_and_text(events, event, false, modifiers);
            !modifiers.super_key
        }
        NSEventType::FlagsChanged => {
            push_modifier_key(events, event, modifiers);
            false
        }
        _ => false,
    }
}

fn push_press_time(events: &WindowEvents, event: &NSEvent, button: ViewportButton, pressed: bool) {
    let time_ms = macos_event_milliseconds(event.timestamp());
    if let Some(repeated) = events.press_clock.before_button(button, pressed, time_ms) {
        events.push(ViewportEvent::Input(repeated));
    }
}

fn push_button(
    events: &WindowEvents,
    button: ViewportButton,
    pressed: bool,
    position: [i32; 2],
    modifiers: ViewportModifiers,
) {
    events.push(ViewportEvent::Input(ViewportInput::Button {
        button,
        pressed,
        position,
        modifiers,
    }));
}

fn push_scroll(events: &WindowEvents, event: &NSEvent, position: [i32; 2]) {
    let precise = event.hasPreciseScrollingDeltas();
    let delta = if precise {
        event.scrollingDeltaY()
    } else {
        event.deltaY()
    };
    let notches = events.scroll.borrow_mut().push(delta, precise);
    if notches != 0 {
        events.push(ViewportEvent::Input(ViewportInput::Wheel {
            notches,
            position,
        }));
    }
}

fn push_key_and_text(
    events: &WindowEvents,
    event: &NSEvent,
    pressed: bool,
    modifiers: ViewportModifiers,
) {
    if let Some(key) = macos_keycode_to_physical(event.keyCode()) {
        events.push(ViewportEvent::Input(ViewportInput::PhysicalKey {
            key,
            layout_key: key,
            command: None,
            pressed,
            modifiers,
        }));
    }
    if pressed {
        push_key_text(events, event, modifiers);
    }
}

fn push_key_text(events: &WindowEvents, event: &NSEvent, modifiers: ViewportModifiers) {
    if let Some(chars) = event.characters() {
        for ch in macos_text_chars(&chars.to_string(), modifiers) {
            events.push(ViewportEvent::Input(ViewportInput::Text(ch)));
        }
    }
}

fn push_modifier_key(events: &WindowEvents, event: &NSEvent, modifiers: ViewportModifiers) {
    let Some(key) = macos_keycode_to_physical(event.keyCode()) else {
        return;
    };
    let pressed = modifier_is_pressed(key, modifiers);
    events.push(ViewportEvent::Input(ViewportInput::PhysicalKey {
        key,
        layout_key: key,
        command: None,
        pressed,
        modifiers,
    }));
}

fn modifier_is_pressed(key: crate::ViewportPhysicalKey, mods: ViewportModifiers) -> bool {
    use crate::ViewportPhysicalKey::*;
    match key {
        LeftShift | RightShift => mods.shift,
        LeftCtrl | RightCtrl => mods.control,
        LeftAlt | RightAlt => mods.alt,
        LeftSuper | RightSuper => mods.super_key,
        _ => false,
    }
}

fn modifiers_of(event: &NSEvent) -> ViewportModifiers {
    macos_modifier_flags(event.modifierFlags().0)
}

fn event_pixel_position(window: &NSWindow, view: &NSView, event: &NSEvent) -> [i32; 2] {
    let win_pt = event.locationInWindow();
    let view_pt = view.convertPoint_fromView(win_pt, None);
    let height = view.bounds().size.height;
    let scale = window.backingScaleFactor();
    appkit_point_to_physical([view_pt.x, view_pt.y], height, scale)
}
