// SPDX-License-Identifier: GPL-2.0-only
//! Portable browser DOM event translation into Oblikovati viewport events.
use crate::{ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey};

/// Browser pointer event kind translated from W3C Pointer Events.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WebPointerKind {
    Down,
    Up,
    Move,
}

/// Copied browser keyboard modifier flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WebModifiers {
    pub shift: bool,
    pub control: bool,
    pub alt: bool,
    pub meta: bool,
}

impl WebModifiers {
    /// Convert browser modifier flags into Oblikovati viewport modifiers.
    /// Example: `let mods = WebModifiers::default().into_viewport();`.
    pub fn into_viewport(self) -> ViewportModifiers {
        ViewportModifiers {
            shift: self.shift,
            control: self.control,
            alt: self.alt,
            super_key: self.meta,
        }
    }
}

/// Browser pointer event in CSS pixels relative to the canvas top-left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WebPointerEvent {
    pub kind: WebPointerKind,
    pub css_x: f64,
    pub css_y: f64,
    pub button: i16,
    pub modifiers: WebModifiers,
}

/// Browser wheel event in CSS pixels relative to the canvas top-left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WebWheelEvent {
    pub css_x: f64,
    pub css_y: f64,
    pub delta_y: f64,
    pub delta_mode: u32,
}

/// Browser keyboard event carrying W3C `KeyboardEvent.code` and optional `KeyboardEvent.key`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebKeyEvent {
    pub code: String,
    pub key: String,
    pub pressed: bool,
    pub modifiers: WebModifiers,
}

/// Browser canvas resize event carrying CSS dimensions and device pixel ratio.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WebResizeEvent {
    pub css_width: f64,
    pub css_height: f64,
    pub device_pixel_ratio: f64,
}

const DOM_NAV_KEYS: &[(&str, ViewportPhysicalKey)] = {
    use ViewportPhysicalKey as K;
    &[
        ("Tab", K::Tab),
        ("ArrowLeft", K::LeftArrow),
        ("ArrowRight", K::RightArrow),
        ("ArrowUp", K::UpArrow),
        ("ArrowDown", K::DownArrow),
        ("PageUp", K::PageUp),
        ("PageDown", K::PageDown),
        ("Home", K::Home),
        ("End", K::End),
        ("Insert", K::Insert),
        ("Delete", K::Delete),
        ("Backspace", K::Backspace),
        ("Space", K::Space),
        ("Enter", K::Enter),
        ("Escape", K::Escape),
        ("ControlLeft", K::LeftCtrl),
        ("ShiftLeft", K::LeftShift),
        ("AltLeft", K::LeftAlt),
        ("MetaLeft", K::LeftSuper),
        ("OSLeft", K::LeftSuper),
        ("ControlRight", K::RightCtrl),
        ("ShiftRight", K::RightShift),
        ("AltRight", K::RightAlt),
        ("MetaRight", K::RightSuper),
        ("OSRight", K::RightSuper),
        ("ContextMenu", K::Menu),
        ("Quote", K::Apostrophe),
        ("Comma", K::Comma),
        ("Minus", K::Minus),
        ("Period", K::Period),
        ("Slash", K::Slash),
        ("Semicolon", K::Semicolon),
        ("Equal", K::Equal),
        ("BracketLeft", K::LeftBracket),
        ("Backslash", K::Backslash),
        ("BracketRight", K::RightBracket),
        ("Backquote", K::GraveAccent),
        ("CapsLock", K::CapsLock),
        ("ScrollLock", K::ScrollLock),
        ("NumLock", K::NumLock),
        ("PrintScreen", K::PrintScreen),
        ("Pause", K::Pause),
    ]
};

const DOM_DIGITS: [ViewportPhysicalKey; 10] = {
    use ViewportPhysicalKey as K;
    [
        K::Alpha0,
        K::Alpha1,
        K::Alpha2,
        K::Alpha3,
        K::Alpha4,
        K::Alpha5,
        K::Alpha6,
        K::Alpha7,
        K::Alpha8,
        K::Alpha9,
    ]
};

const DOM_LETTERS: [ViewportPhysicalKey; 26] = {
    use ViewportPhysicalKey as K;
    [
        K::A,
        K::B,
        K::C,
        K::D,
        K::E,
        K::F,
        K::G,
        K::H,
        K::I,
        K::J,
        K::K,
        K::L,
        K::M,
        K::N,
        K::O,
        K::P,
        K::Q,
        K::R,
        K::S,
        K::T,
        K::U,
        K::V,
        K::W,
        K::X,
        K::Y,
        K::Z,
    ]
};

const DOM_FN_KEYS: [ViewportPhysicalKey; 12] = {
    use ViewportPhysicalKey as K;
    [
        K::F1,
        K::F2,
        K::F3,
        K::F4,
        K::F5,
        K::F6,
        K::F7,
        K::F8,
        K::F9,
        K::F10,
        K::F11,
        K::F12,
    ]
};

const DOM_NUMPAD_DIGITS: [ViewportPhysicalKey; 10] = {
    use ViewportPhysicalKey as K;
    [
        K::Keypad0,
        K::Keypad1,
        K::Keypad2,
        K::Keypad3,
        K::Keypad4,
        K::Keypad5,
        K::Keypad6,
        K::Keypad7,
        K::Keypad8,
        K::Keypad9,
    ]
};

/// Translate a W3C `KeyboardEvent.code` string into [`ViewportPhysicalKey`].
/// Example: `assert_eq!(translate_dom_code("KeyF"), Some(ViewportPhysicalKey::F));`.
pub fn translate_dom_code(code: &str) -> Option<ViewportPhysicalKey> {
    translate_letter_or_digit_code(code)
        .or_else(|| translate_function_or_keypad_code(code))
        .or_else(|| {
            DOM_NAV_KEYS
                .iter()
                .find_map(|&(c, k)| (c == code).then_some(k))
        })
}

fn translate_letter_or_digit_code(code: &str) -> Option<ViewportPhysicalKey> {
    if let Some(d) = code.strip_prefix("Digit")
        && let [b @ b'0'..=b'9'] = d.as_bytes()
    {
        return Some(DOM_DIGITS[(b - b'0') as usize]);
    }
    if let Some(ch) = code.strip_prefix("Key")
        && let [b @ b'A'..=b'Z'] = ch.as_bytes()
    {
        return Some(DOM_LETTERS[(b - b'A') as usize]);
    }
    None
}

fn translate_function_or_keypad_code(code: &str) -> Option<ViewportPhysicalKey> {
    use ViewportPhysicalKey as K;
    if let Some(n) = code.strip_prefix('F').and_then(|s| s.parse::<usize>().ok())
        && (1..=12).contains(&n)
    {
        return Some(DOM_FN_KEYS[n - 1]);
    }
    let rest = code.strip_prefix("Numpad")?;
    if let [b @ b'0'..=b'9'] = rest.as_bytes() {
        return Some(DOM_NUMPAD_DIGITS[(b - b'0') as usize]);
    }
    match rest {
        "Decimal" => Some(K::KeypadDecimal),
        "Divide" => Some(K::KeypadDivide),
        "Multiply" => Some(K::KeypadMultiply),
        "Subtract" => Some(K::KeypadSubtract),
        "Add" => Some(K::KeypadAdd),
        "Enter" => Some(K::KeypadEnter),
        "Equal" => Some(K::KeypadEqual),
        _ => None,
    }
}

/// Translate a browser pointer event using the active device pixel ratio.
/// Example: `translate_web_pointer(event, 2.0)`.
pub fn translate_web_pointer(event: WebPointerEvent, dpr: f64) -> Option<ViewportEvent> {
    let position = scaled_pixel(event.css_x, event.css_y, dpr)?;
    let modifiers = event.modifiers.into_viewport();
    let input = match event.kind {
        WebPointerKind::Move => ViewportInput::Motion {
            position,
            modifiers,
        },
        WebPointerKind::Down | WebPointerKind::Up => {
            let button = web_button(event.button)?;
            let pressed = event.kind == WebPointerKind::Down;
            ViewportInput::Button {
                button,
                pressed,
                position,
                modifiers,
            }
        }
    };
    Some(ViewportEvent::Input(input))
}

fn web_button(button: i16) -> Option<ViewportButton> {
    match button {
        0 => Some(ViewportButton::Left),
        1 => Some(ViewportButton::Middle),
        2 => Some(ViewportButton::Right),
        _ => None,
    }
}

/// Translate a browser wheel event into discrete zoom notches at physical pixel coordinates.
/// Example: `translate_web_wheel(event, 2.0)`.
pub fn translate_web_wheel(event: WebWheelEvent, dpr: f64) -> Option<ViewportEvent> {
    if !event.delta_y.is_finite() || event.delta_y == 0.0 {
        return None;
    }
    let position = scaled_pixel(event.css_x, event.css_y, dpr)?;
    let normalized = match event.delta_mode {
        1 => -event.delta_y,
        2 => -event.delta_y * 3.0,
        _ => -event.delta_y / 100.0,
    };
    let notches = if normalized > 0.0 {
        normalized.round().max(1.0) as i32
    } else {
        normalized.round().min(-1.0) as i32
    };
    Some(ViewportEvent::Input(ViewportInput::Wheel {
        notches,
        position,
    }))
}

/// Translate a browser keyboard event into physical key and optional Unicode text events.
/// Example: `let events = translate_web_key(&event);`.
pub fn translate_web_key(event: &WebKeyEvent) -> Vec<ViewportEvent> {
    let modifiers = event.modifiers.into_viewport();
    let mut output = Vec::new();
    if let Some(key) = translate_dom_code(&event.code) {
        let pressed = event.pressed;
        output.push(ViewportEvent::Input(ViewportInput::PhysicalKey {
            key,
            layout_key: key,
            command: None,
            pressed,
            modifiers,
        }));
    }
    if let Some(ch) = web_text_char(event, modifiers) {
        output.push(ViewportEvent::Input(ViewportInput::Text(ch)));
    }
    output
}

fn web_text_char(event: &WebKeyEvent, modifiers: ViewportModifiers) -> Option<char> {
    if !event.pressed || modifiers.control || modifiers.alt || modifiers.super_key {
        return None;
    }
    let mut chars = event.key.chars();
    let ch = chars.next()?;
    (chars.next().is_none() && !ch.is_control()).then_some(ch)
}

/// Compute validated physical framebuffer dimensions from a browser resize event.
/// Example: `let extent = translate_web_resize(event)?;`.
pub fn translate_web_resize(event: WebResizeEvent) -> Result<[u32; 2], String> {
    let ratio = valid_dpr(event.device_pixel_ratio);
    if !event.css_width.is_finite()
        || !event.css_height.is_finite()
        || event.css_width <= 0.0
        || event.css_height <= 0.0
    {
        return Err(format!(
            "web resize {event:?}: expected finite positive CSS dimensions"
        ));
    }
    let width = (event.css_width * ratio).round().max(1.0);
    let height = (event.css_height * ratio).round().max(1.0);
    if width > f64::from(i32::MAX) || height > f64::from(i32::MAX) {
        return Err(format!(
            "web resize {event:?}: expected physical dimensions within signed 32-bit range"
        ));
    }
    Ok([width as u32, height as u32])
}

fn valid_dpr(dpr: f64) -> f64 {
    if dpr.is_finite() && dpr > 0.0 {
        dpr
    } else {
        1.0
    }
}

fn scaled_pixel(css_x: f64, css_y: f64, dpr: f64) -> Option<[i32; 2]> {
    if !css_x.is_finite() || !css_y.is_finite() {
        return None;
    }
    let scale = valid_dpr(dpr);
    let x = (css_x * scale).round();
    let y = (css_y * scale).round();
    if !(f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&x)
        || !(f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&y)
    {
        return None;
    }
    Some([x as i32, y as i32])
}

#[cfg(test)]
#[path = "web_input_tests.rs"]
mod tests;
