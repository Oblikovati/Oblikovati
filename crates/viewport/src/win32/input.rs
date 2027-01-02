// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{ViewportButton, ViewportInput, ViewportModifiers, ViewportPhysicalKey};
use windows_sys::Win32::{
    Foundation::POINT, Graphics::Gdi::ScreenToClient, UI::Input::KeyboardAndMouse::*,
};

// Low-word flags in the mouse messages for left, right and middle.
const MOUSE_BUTTONS: usize = 0x0001 | 0x0002 | 0x0010;

pub(super) fn dispatch(
    events: &WindowEvents,
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> Option<LRESULT> {
    let position = [lparam as i16 as i32, (lparam >> 16) as i16 as i32];
    match msg {
        WM_LBUTTONDOWN | WM_LBUTTONUP | WM_MBUTTONDOWN | WM_MBUTTONUP | WM_RBUTTONDOWN
        | WM_RBUTTONUP => return Some(button(events, hwnd, msg, wparam, position)),
        WM_CAPTURECHANGED | WM_CANCELMODE => return handle_capture_lost(events),
        _ => {}
    }
    if let Some(ev) = translate_input_message(events, hwnd, msg, wparam, lparam, position)? {
        events.push(ViewportEvent::Input(ev));
    }
    // Preserve native system shortcuts such as Alt+F4 and Alt+Space.
    (!matches!(msg, WM_SYSKEYDOWN | WM_SYSKEYUP)).then_some(0)
}

fn handle_capture_lost(events: &WindowEvents) -> Option<LRESULT> {
    if !events.releasing_capture.get() {
        events.push(ViewportEvent::Focus(false));
    }
    None
}

fn translate_input_message(
    events: &WindowEvents,
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    position: [i32; 2],
) -> Option<Option<ViewportInput>> {
    Some(match msg {
        WM_MOUSEMOVE => Some(ViewportInput::Motion {
            position,
            modifiers: modifiers(),
        }),
        WM_MOUSEWHEEL => wheel(events, hwnd, wparam, position),
        WM_KEYDOWN | WM_KEYUP | WM_SYSKEYDOWN | WM_SYSKEYUP => keyboard(msg, wparam as u16, lparam),
        WM_CHAR | WM_SYSCHAR => text(events, wparam as u16),
        _ => return None,
    })
}

fn button(
    events: &WindowEvents,
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    position: [i32; 2],
) -> LRESULT {
    let (button, pressed) = decode_mouse_button(msg);
    push_press_time(events, button, pressed);
    events.push(ViewportEvent::Input(ViewportInput::Button {
        button,
        pressed,
        position,
        modifiers: modifiers(),
    }));
    update_mouse_capture(events, hwnd, pressed, wparam);
    0
}

fn push_press_time(events: &WindowEvents, button: ViewportButton, pressed: bool) {
    // SAFETY: the call has no parameters. It reads the time of the message that this thread got.
    let time_ms = unsafe { GetMessageTime() } as u32;
    if let Some(repeated) = events.press_clock.before_button(button, pressed, time_ms) {
        events.push(ViewportEvent::Input(repeated));
    }
}

fn decode_mouse_button(msg: u32) -> (ViewportButton, bool) {
    let button = match msg {
        WM_LBUTTONDOWN | WM_LBUTTONUP => ViewportButton::Left,
        WM_MBUTTONDOWN | WM_MBUTTONUP => ViewportButton::Middle,
        _ => ViewportButton::Right,
    };
    let pressed = matches!(msg, WM_LBUTTONDOWN | WM_MBUTTONDOWN | WM_RBUTTONDOWN);
    (button, pressed)
}

fn update_mouse_capture(events: &WindowEvents, hwnd: HWND, pressed: bool, wparam: WPARAM) {
    if pressed {
        // SAFETY: `hwnd` is the window that gets this message, on its own thread.
        unsafe { SetCapture(hwnd) };
    // SAFETY: the call has no parameters, and the result is only compared.
    } else if wparam & MOUSE_BUTTONS == 0 && unsafe { GetCapture() } == hwnd {
        // ReleaseCapture synchronously dispatches WM_CAPTURECHANGED to this window.
        events.releasing_capture.set(true);
        // SAFETY: the call has no parameters. The message that it sends finds only shared borrows
        // of the events.
        unsafe { ReleaseCapture() };
        events.releasing_capture.set(false);
    }
}

// SAFETY of `ScreenToClient`: `hwnd` gets this message, and `point` is a live, writable `POINT`.
fn wheel(
    events: &WindowEvents,
    hwnd: HWND,
    wparam: WPARAM,
    position: [i32; 2],
) -> Option<ViewportInput> {
    let steps = events.wheel.get() + (wparam >> 16) as i16 as i32;
    events.wheel.set(steps % 120);
    let mut point = POINT {
        x: position[0],
        y: position[1],
    };
    if steps.abs() < 120 || unsafe { ScreenToClient(hwnd, &mut point) } == 0 {
        return None;
    }
    Some(ViewportInput::Wheel {
        notches: steps / 120,
        position: [point.x, point.y],
    })
}

fn modifiers() -> ViewportModifiers {
    fn down(key: u16) -> bool {
        // SAFETY: the parameter is a number, and the call only reads the keyboard state of this
        // thread.
        unsafe { GetKeyState(i32::from(key)) < 0 }
    }
    ViewportModifiers {
        shift: down(VK_SHIFT),
        control: down(VK_CONTROL),
        alt: down(VK_MENU),
        super_key: down(VK_LWIN) || down(VK_RWIN),
    }
}

fn keyboard(msg: u32, vk: u16, flags: LPARAM) -> Option<ViewportInput> {
    let scan = ((flags >> 16) & 0xff) as u32 | if flags & (1 << 24) != 0 { 0xe000 } else { 0 };
    let vk = match vk {
        // SAFETY: both parameters are numbers, and the call only reads the keyboard layout.
        VK_CONTROL | VK_MENU | VK_SHIFT => unsafe {
            MapVirtualKeyW(scan, MAPVK_VSC_TO_VK_EX) as u16
        },
        vk => vk,
    };
    let layout_key = virtual_key(vk, scan)?;
    let physical = physical_key(scan).unwrap_or(layout_key); // The standard US scan-code table.
    let modifiers = modifiers();
    Some(ViewportInput::PhysicalKey {
        key: physical,
        layout_key,
        command: None,
        pressed: matches!(msg, WM_KEYDOWN | WM_SYSKEYDOWN),
        modifiers,
    })
}

fn text(events: &WindowEvents, unit: u16) -> Option<ViewportInput> {
    let lead = events.surrogate.take();
    if (0xd800..=0xdbff).contains(&unit) {
        events.surrogate.set(Some(unit));
        return None;
    }
    let code = if let Some(lead) = lead.filter(|_| (0xdc00..=0xdfff).contains(&unit)) {
        0x10000 + ((u32::from(lead) - 0xd800) << 10) + u32::from(unit) - 0xdc00
    } else {
        u32::from(unit)
    };
    char::from_u32(code)
        .filter(|ch| !ch.is_control())
        .map(ViewportInput::Text)
}

const SCAN_ROWS: &[(u32, &[ViewportPhysicalKey])] = {
    use ViewportPhysicalKey::*;
    &[
        (
            0x02,
            &[
                Alpha1, Alpha2, Alpha3, Alpha4, Alpha5, Alpha6, Alpha7, Alpha8, Alpha9, Alpha0,
                Minus, Equal,
            ],
        ),
        (
            0x10,
            &[Q, W, E, R, T, Y, U, I, O, P, LeftBracket, RightBracket],
        ),
        (
            0x1e,
            &[
                A,
                S,
                D,
                F,
                G,
                H,
                J,
                K,
                L,
                Semicolon,
                Apostrophe,
                GraveAccent,
            ],
        ),
        (
            0x2b,
            &[Backslash, Z, X, C, V, B, N, M, Comma, Period, Slash],
        ),
    ]
};

const VK_DIGITS: [ViewportPhysicalKey; 10] = {
    use ViewportPhysicalKey::*;
    [
        Alpha0, Alpha1, Alpha2, Alpha3, Alpha4, Alpha5, Alpha6, Alpha7, Alpha8, Alpha9,
    ]
};

const VK_LETTERS: [ViewportPhysicalKey; 26] = {
    use ViewportPhysicalKey::*;
    [
        A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q, R, S, T, U, V, W, X, Y, Z,
    ]
};

const VK_FN: [ViewportPhysicalKey; 12] = {
    use ViewportPhysicalKey::*;
    [F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12]
};

const VK_NUMPAD: [ViewportPhysicalKey; 10] = {
    use ViewportPhysicalKey::*;
    [
        Keypad0, Keypad1, Keypad2, Keypad3, Keypad4, Keypad5, Keypad6, Keypad7, Keypad8, Keypad9,
    ]
};

const VK_SPECIAL: &[(u16, ViewportPhysicalKey)] = {
    use ViewportPhysicalKey::*;
    &[
        (VK_ESCAPE, Escape),
        (VK_TAB, Tab),
        (VK_BACK, Backspace),
        (VK_RETURN, Enter),
        (VK_SPACE, Space),
        (VK_LEFT, LeftArrow),
        (VK_RIGHT, RightArrow),
        (VK_UP, UpArrow),
        (VK_DOWN, DownArrow),
        (VK_PRIOR, PageUp),
        (VK_NEXT, PageDown),
        (VK_HOME, Home),
        (VK_END, End),
        (VK_INSERT, Insert),
        (VK_DELETE, Delete),
        (VK_LCONTROL, LeftCtrl),
        (VK_RCONTROL, RightCtrl),
        (VK_LSHIFT, LeftShift),
        (VK_RSHIFT, RightShift),
        (VK_LMENU, LeftAlt),
        (VK_RMENU, RightAlt),
        (VK_LWIN, LeftSuper),
        (VK_RWIN, RightSuper),
        (VK_APPS, Menu),
        (VK_CAPITAL, CapsLock),
        (VK_SCROLL, ScrollLock),
        (VK_NUMLOCK, NumLock),
        (VK_SNAPSHOT, PrintScreen),
        (VK_PAUSE, Pause),
        (VK_DECIMAL, KeypadDecimal),
        (VK_DIVIDE, KeypadDivide),
        (VK_MULTIPLY, KeypadMultiply),
        (VK_SUBTRACT, KeypadSubtract),
        (VK_ADD, KeypadAdd),
        (VK_OEM_1, Semicolon),
        (VK_OEM_PLUS, Equal),
        (VK_OEM_COMMA, Comma),
        (VK_OEM_MINUS, Minus),
        (VK_OEM_PERIOD, Period),
        (VK_OEM_2, Slash),
        (VK_OEM_3, GraveAccent),
        (VK_OEM_4, LeftBracket),
        (VK_OEM_5, Backslash),
        (VK_OEM_6, RightBracket),
        (VK_OEM_7, Apostrophe),
    ]
};

fn physical_key(scan: u32) -> Option<ViewportPhysicalKey> {
    SCAN_ROWS.iter().find_map(|&(start, row)| {
        let idx = scan.checked_sub(start)? as usize;
        row.get(idx).copied()
    })
}

fn virtual_key(vk: u16, scan: u32) -> Option<ViewportPhysicalKey> {
    if vk == VK_RETURN && scan == 0xe01c {
        return Some(ViewportPhysicalKey::KeypadEnter);
    }
    match vk {
        0x30..=0x39 => Some(VK_DIGITS[(vk - 0x30) as usize]),
        0x41..=0x5a => Some(VK_LETTERS[(vk - 0x41) as usize]),
        VK_F1..=VK_F12 => Some(VK_FN[(vk - VK_F1) as usize]),
        VK_NUMPAD0..=VK_NUMPAD9 => Some(VK_NUMPAD[(vk - VK_NUMPAD0) as usize]),
        _ => VK_SPECIAL
            .iter()
            .find_map(|&(code, key)| (code == vk).then_some(key)),
    }
}
