// SPDX-License-Identifier: GPL-2.0-only
//! Copy Linux evdev key positions independently of the active input layout.
use crate::ViewportPhysicalKey;
use ViewportPhysicalKey::*;

#[derive(Clone, Copy)]
struct EvdevKeyBinding {
    code: u32,
    key: ViewportPhysicalKey,
}

const fn bind(code: u32, key: ViewportPhysicalKey) -> EvdevKeyBinding {
    EvdevKeyBinding { code, key }
}

const EVDEV_KEY_TABLE: &[EvdevKeyBinding] = &[
    bind(1, Escape),
    bind(2, Alpha1),
    bind(3, Alpha2),
    bind(4, Alpha3),
    bind(5, Alpha4),
    bind(6, Alpha5),
    bind(7, Alpha6),
    bind(8, Alpha7),
    bind(9, Alpha8),
    bind(10, Alpha9),
    bind(11, Alpha0),
    bind(12, Minus),
    bind(13, Equal),
    bind(14, Backspace),
    bind(15, Tab),
    bind(16, Q),
    bind(17, W),
    bind(18, E),
    bind(19, R),
    bind(20, T),
    bind(21, Y),
    bind(22, U),
    bind(23, I),
    bind(24, O),
    bind(25, P),
    bind(26, LeftBracket),
    bind(27, RightBracket),
    bind(28, Enter),
    bind(29, LeftCtrl),
    bind(30, A),
    bind(31, S),
    bind(32, D),
    bind(33, F),
    bind(34, G),
    bind(35, H),
    bind(36, J),
    bind(37, K),
    bind(38, L),
    bind(39, Semicolon),
    bind(40, Apostrophe),
    bind(41, GraveAccent),
    bind(42, LeftShift),
    bind(43, Backslash),
    bind(44, Z),
    bind(45, X),
    bind(46, C),
    bind(47, V),
    bind(48, B),
    bind(49, N),
    bind(50, M),
    bind(51, Comma),
    bind(52, Period),
    bind(53, Slash),
    bind(54, RightShift),
    bind(55, KeypadMultiply),
    bind(56, LeftAlt),
    bind(57, Space),
    bind(58, CapsLock),
    bind(59, F1),
    bind(60, F2),
    bind(61, F3),
    bind(62, F4),
    bind(63, F5),
    bind(64, F6),
    bind(65, F7),
    bind(66, F8),
    bind(67, F9),
    bind(68, F10),
    bind(69, NumLock),
    bind(70, ScrollLock),
    bind(71, Keypad7),
    bind(72, Keypad8),
    bind(73, Keypad9),
    bind(74, KeypadSubtract),
    bind(75, Keypad4),
    bind(76, Keypad5),
    bind(77, Keypad6),
    bind(78, KeypadAdd),
    bind(79, Keypad1),
    bind(80, Keypad2),
    bind(81, Keypad3),
    bind(82, Keypad0),
    bind(83, KeypadDecimal),
    bind(87, F11),
    bind(88, F12),
    bind(96, KeypadEnter),
    bind(97, RightCtrl),
    bind(98, KeypadDivide),
    bind(99, PrintScreen),
    bind(100, RightAlt),
    bind(102, Home),
    bind(103, UpArrow),
    bind(104, PageUp),
    bind(105, LeftArrow),
    bind(106, RightArrow),
    bind(107, End),
    bind(108, DownArrow),
    bind(109, PageDown),
    bind(110, Insert),
    bind(111, Delete),
    bind(117, KeypadEqual),
    bind(119, Pause),
    bind(125, LeftSuper),
    bind(126, RightSuper),
    bind(127, Menu),
    bind(139, Menu),
];

pub(super) fn key(code: u32) -> Option<ViewportPhysicalKey> {
    EVDEV_KEY_TABLE
        .binary_search_by_key(&code, |entry| entry.code)
        .ok()
        .map(|idx| EVDEV_KEY_TABLE[idx].key)
}

#[cfg(test)]
#[path = "evdev_tests.rs"]
mod tests;
