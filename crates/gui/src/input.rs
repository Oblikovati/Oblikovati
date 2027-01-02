// SPDX-License-Identifier: GPL-2.0-only
use imgui::{Io, Key, MouseButton};
pub use oblikovati_viewport::ViewportPhysicalKey as GuiKey;
macro_rules! native_gui_keys {
    ($($key:ident),+ $(,)?) => {
        pub(crate) fn native_gui_key(key: GuiKey) -> Key {
            match key { $(GuiKey::$key => Key::$key),+ }
        }
    };
}
oblikovati_viewport::viewport_keyboard_keys!(native_gui_keys);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiPointerButton {
    Left,
    Middle,
    Right,
}
pub use oblikovati_viewport::ViewportModifiers as GuiModifiers;
#[derive(Clone, Debug, PartialEq)]
pub enum GuiInputEvent {
    Focus(bool),
    PointerMoved([f32; 2]),
    PointerButton {
        button: GuiPointerButton,
        pressed: bool,
    },
    /// Comes before a press: true when it is the second one of two fast clicks (#4429).
    RepeatedPress(bool),
    Wheel([f32; 2]),
    Key {
        key: GuiKey,
        pressed: bool,
    },
    Modifiers(GuiModifiers),
    Text(String),
}
/// GUI input ownership for a frame, releasing scoped tool commands outside text entry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GuiInputCapture {
    pub pointer: bool,
    pub keyboard: bool,
    pub text: bool,
    /// A popup or the Customize dialog had the keys at any point of this frame; Escape is its
    /// own, not the running command's.
    pub popup: bool,
    /// A chosen row of the browser follows the arrow keys, thus they do not turn the view.
    pub arrows: bool,
    /// A navigation command such as Pan has the pointer over the view, thus a drag selects nothing.
    pub navigation: bool,
}
/// How long Dear ImGui waits for the second press of a double-click, in seconds of the frames.
/// The window knows the real time between two presses, but the library adds the time of the slow
/// frames between them. Thus a press that the window calls fast has much more time.
const REPEAT_TIME: [f32; 2] = [0.3, 5.];
pub(crate) fn validate_input(event: &GuiInputEvent, scale: [f32; 2]) -> Result<(), String> {
    let valid = match event {
        GuiInputEvent::PointerMoved(position) => (0..2)
            .all(|axis| position[axis].is_finite() && (position[axis] / scale[axis]).is_finite()),
        GuiInputEvent::Wheel(wheel) => wheel.iter().all(|value| value.is_finite()),
        GuiInputEvent::Text(text) => !text.contains('\0'),
        _ => true,
    };
    if !valid {
        return Err(format!(
            "GUI input {event:?}, scale {scale:?}: expected finite logical coordinates and text without NUL"
        ));
    }
    Ok(())
}
pub(crate) fn apply_input(io: &mut Io, event: &GuiInputEvent, scale: [f32; 2]) {
    match event {
        GuiInputEvent::Focus(focused) => crate::context_owner::queue_focus(io, *focused),
        GuiInputEvent::PointerMoved(position) => {
            io.add_mouse_pos_event(std::array::from_fn(|axis| position[axis] / scale[axis]))
        }
        GuiInputEvent::PointerButton { button, pressed } => {
            io.add_mouse_button_event(button.native(), *pressed)
        }
        GuiInputEvent::RepeatedPress(repeated) => {
            io.mouse_double_click_time = REPEAT_TIME[usize::from(*repeated)]
        }
        GuiInputEvent::Wheel(wheel) => io.add_mouse_wheel_event(*wheel),
        GuiInputEvent::Key { key, pressed } => io.add_key_event(native_gui_key(*key), *pressed),
        GuiInputEvent::Modifiers(modifiers) => apply_modifiers(io, *modifiers),
        GuiInputEvent::Text(text) => apply_text(io, text),
    }
}
impl GuiPointerButton {
    fn native(self) -> MouseButton {
        match self {
            Self::Left => MouseButton::Left,
            Self::Middle => MouseButton::Middle,
            Self::Right => MouseButton::Right,
        }
    }
}
fn apply_modifiers(io: &mut Io, modifiers: GuiModifiers) {
    let pressed = [
        modifiers.control,
        modifiers.shift,
        modifiers.alt,
        modifiers.super_key,
    ];
    for (key, pressed) in [Key::ModCtrl, Key::ModShift, Key::ModAlt, Key::ModSuper]
        .into_iter()
        .zip(pressed)
    {
        io.add_key_event(key, pressed);
    }
}
fn apply_text(io: &mut Io, text: &str) {
    for character in text.chars() {
        io.add_input_character(character);
    }
}
pub(crate) fn input_capture(io: &Io) -> GuiInputCapture {
    GuiInputCapture {
        pointer: io.want_capture_mouse,
        keyboard: io.want_capture_keyboard,
        text: io.want_text_input,
        popup: false,
        arrows: false,
        navigation: false,
    }
}
#[cfg(test)]
#[path = "input/tests/mod.rs"]
mod tests;
