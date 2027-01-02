// SPDX-License-Identifier: GPL-2.0-only
//! Pure input translation from `oblikovati-viewport` events to `oblikovati-command-core`
//! `KeyboardRouter` events and `oblikovati-gui` `GuiInputEvent`s.

use oblikovati_command_core::{KeyInputEvent, KeyModifiers, PhysicalKey};
use oblikovati_gui::{GuiInputEvent, GuiPointerButton};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};

macro_rules! map_physical_keys {
    ($($key:ident),+ $(,)?) => {
        /// Exhaustively translate [`ViewportPhysicalKey`] to [`PhysicalKey`].
        pub fn to_physical_key(key: ViewportPhysicalKey) -> PhysicalKey {
            match key {
                $(ViewportPhysicalKey::$key => PhysicalKey::$key),+
            }
        }
    };
}
oblikovati_viewport::viewport_keyboard_keys!(map_physical_keys);

/// Translate [`ViewportModifiers`] to [`KeyModifiers`].
pub fn to_key_modifiers(mods: ViewportModifiers) -> KeyModifiers {
    KeyModifiers {
        shift: mods.shift,
        ctrl: mods.control,
        alt: mods.alt,
        super_key: mods.super_key,
    }
}

/// Build a [`KeyInputEvent`] from a raw viewport physical key event.
pub fn key_input_event(
    key: ViewportPhysicalKey,
    modifiers: ViewportModifiers,
    pressed: bool,
) -> KeyInputEvent {
    let physical = to_physical_key(key);
    KeyInputEvent {
        key: physical,
        modifiers: to_key_modifiers(modifiers),
        text: printable_char(physical, modifiers),
        pressed,
        repeat: false,
    }
}

/// The character of a key that continues a line, but does not start one: a space between two
/// numbers, or a sign of a number.
pub(super) fn separator_char(key: PhysicalKey) -> Option<char> {
    Some(match key {
        PhysicalKey::Space => ' ',
        PhysicalKey::Comma => ',',
        PhysicalKey::Period | PhysicalKey::KeypadDecimal => '.',
        PhysicalKey::Minus | PhysicalKey::KeypadSubtract => '-',
        _ => return None,
    })
}

/// Extract screen coordinates `[x, y]` when `event` is a primary (left) pointer button press.
/// Example: a press of the left button at `[480, 320]` gives `Some([480, 320])`.
pub fn left_button_press_position(event: &ViewportEvent) -> Option<[i32; 2]> {
    match event {
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position,
            ..
        }) => Some(*position),
        _ => None,
    }
}

/// The position where the user presses the right button.
pub(crate) fn right_button_press_position(event: &ViewportEvent) -> Option<[i32; 2]> {
    match event {
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Right,
            pressed: true,
            position,
            ..
        }) => Some(*position),
        _ => None,
    }
}

/// The button that the user lets go, and its position.
pub(crate) fn released_button(event: &ViewportEvent) -> Option<(ViewportButton, [i32; 2])> {
    match event {
        ViewportEvent::Input(ViewportInput::Button {
            button,
            pressed: false,
            position,
            ..
        }) => Some((*button, *position)),
        _ => None,
    }
}

/// True when the user holds Shift or Control during the click, to add to the selection.
pub(crate) fn extends_selection(event: &ViewportEvent) -> bool {
    match event {
        ViewportEvent::Input(ViewportInput::Button { modifiers, .. }) => {
            modifiers.shift || modifiers.control
        }
        _ => false,
    }
}

/// Translate a raw [`ViewportEvent`] into zero or more [`GuiInputEvent`]s for ImGui.
pub fn viewport_event_to_gui(event: &ViewportEvent) -> Vec<GuiInputEvent> {
    match event {
        ViewportEvent::Focus(focused) => vec![GuiInputEvent::Focus(*focused)],
        ViewportEvent::Input(input) => viewport_input_to_gui(input),
        _ => Vec::new(),
    }
}

fn viewport_input_to_gui(input: &ViewportInput) -> Vec<GuiInputEvent> {
    match input {
        ViewportInput::Motion {
            position,
            modifiers,
        } => pointer_motion_gui(*position, *modifiers),
        ViewportInput::Button {
            button,
            pressed,
            position,
            modifiers,
        } => pointer_button_gui(*button, *pressed, *position, *modifiers),
        ViewportInput::RepeatedPress(repeated) => vec![GuiInputEvent::RepeatedPress(*repeated)],
        ViewportInput::Wheel {
            notches, position, ..
        } => pointer_wheel_gui(*position, *notches),
        other => key_or_text_to_gui(other),
    }
}

fn key_or_text_to_gui(input: &ViewportInput) -> Vec<GuiInputEvent> {
    match input {
        ViewportInput::PhysicalKey {
            key,
            pressed,
            modifiers,
            ..
        } => physical_key_gui(*key, *pressed, *modifiers),
        ViewportInput::Text(ch) => vec![GuiInputEvent::Text(ch.to_string())],
        _ => Vec::new(),
    }
}

fn pointer_motion_gui(position: [i32; 2], modifiers: ViewportModifiers) -> Vec<GuiInputEvent> {
    vec![
        GuiInputEvent::Modifiers(modifiers),
        GuiInputEvent::PointerMoved([position[0] as f32, position[1] as f32]),
    ]
}

fn pointer_button_gui(
    button: ViewportButton,
    pressed: bool,
    position: [i32; 2],
    modifiers: ViewportModifiers,
) -> Vec<GuiInputEvent> {
    vec![
        GuiInputEvent::Modifiers(modifiers),
        GuiInputEvent::PointerMoved([position[0] as f32, position[1] as f32]),
        GuiInputEvent::PointerButton {
            button: to_gui_button(button),
            pressed,
        },
    ]
}

fn pointer_wheel_gui(position: [i32; 2], notches: i32) -> Vec<GuiInputEvent> {
    vec![
        GuiInputEvent::PointerMoved([position[0] as f32, position[1] as f32]),
        GuiInputEvent::Wheel([0.0, notches as f32]),
    ]
}

fn physical_key_gui(
    key: ViewportPhysicalKey,
    pressed: bool,
    modifiers: ViewportModifiers,
) -> Vec<GuiInputEvent> {
    vec![
        GuiInputEvent::Modifiers(modifiers),
        GuiInputEvent::Key { key, pressed },
    ]
}

fn to_gui_button(button: ViewportButton) -> GuiPointerButton {
    match button {
        ViewportButton::Left => GuiPointerButton::Left,
        ViewportButton::Middle => GuiPointerButton::Middle,
        ViewportButton::Right => GuiPointerButton::Right,
    }
}

fn printable_char(key: PhysicalKey, mods: ViewportModifiers) -> Option<char> {
    if mods.control || mods.alt || mods.super_key {
        return None;
    }
    let ch = letter_char(key).or_else(|| digit_char(key))?;
    Some(if mods.shift {
        ch.to_ascii_uppercase()
    } else {
        ch
    })
}

const LETTER_KEYS: &[(PhysicalKey, char)] = &[
    (PhysicalKey::A, 'a'),
    (PhysicalKey::B, 'b'),
    (PhysicalKey::C, 'c'),
    (PhysicalKey::D, 'd'),
    (PhysicalKey::E, 'e'),
    (PhysicalKey::F, 'f'),
    (PhysicalKey::G, 'g'),
    (PhysicalKey::H, 'h'),
    (PhysicalKey::I, 'i'),
    (PhysicalKey::J, 'j'),
    (PhysicalKey::K, 'k'),
    (PhysicalKey::L, 'l'),
    (PhysicalKey::M, 'm'),
    (PhysicalKey::N, 'n'),
    (PhysicalKey::O, 'o'),
    (PhysicalKey::P, 'p'),
    (PhysicalKey::Q, 'q'),
    (PhysicalKey::R, 'r'),
    (PhysicalKey::S, 's'),
    (PhysicalKey::T, 't'),
    (PhysicalKey::U, 'u'),
    (PhysicalKey::V, 'v'),
    (PhysicalKey::W, 'w'),
    (PhysicalKey::X, 'x'),
    (PhysicalKey::Y, 'y'),
    (PhysicalKey::Z, 'z'),
];

fn letter_char(key: PhysicalKey) -> Option<char> {
    LETTER_KEYS
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, ch)| *ch)
}

fn digit_char(key: PhysicalKey) -> Option<char> {
    Some(match key {
        PhysicalKey::Alpha0 | PhysicalKey::Keypad0 => '0',
        PhysicalKey::Alpha1 | PhysicalKey::Keypad1 => '1',
        PhysicalKey::Alpha2 | PhysicalKey::Keypad2 => '2',
        PhysicalKey::Alpha3 | PhysicalKey::Keypad3 => '3',
        PhysicalKey::Alpha4 | PhysicalKey::Keypad4 => '4',
        PhysicalKey::Alpha5 | PhysicalKey::Keypad5 => '5',
        PhysicalKey::Alpha6 | PhysicalKey::Keypad6 => '6',
        PhysicalKey::Alpha7 | PhysicalKey::Keypad7 => '7',
        PhysicalKey::Alpha8 | PhysicalKey::Keypad8 => '8',
        PhysicalKey::Alpha9 | PhysicalKey::Keypad9 => '9',
        _ => return None,
    })
}
