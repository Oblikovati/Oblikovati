// SPDX-License-Identifier: GPL-2.0-only
//! Pure, cross-platform macOS AppKit input, coordinate, scroll, and document-type translation.
use crate::{ViewportModifiers, ViewportPhysicalKey};
use std::path::Path;

/// `NSEventModifierFlags` bit masks from AppKit (`NSEvent.h`).
pub const MACOS_FLAG_SHIFT: usize = 1 << 17;
pub const MACOS_FLAG_CONTROL: usize = 1 << 18;
pub const MACOS_FLAG_OPTION: usize = 1 << 19;
pub const MACOS_FLAG_COMMAND: usize = 1 << 20;

/// Supported macOS document extensions delivered by Finder/Dock/Spotlight AppleEvents.
const SUPPORTED_DOC_EXTENSIONS: &[&str] = &["opd", "oad", "odd", "ord", "oif", "obk", "opj"];

/// Points of smooth trackpad scroll delta required for one discrete wheel notch.
const PRECISE_SCROLL_STEP_PT: f64 = 12.0;

/// Translate raw `NSEventModifierFlags` bits into [`ViewportModifiers`].
/// Example: `macos_modifier_flags(MACOS_FLAG_COMMAND).super_key` is `true`.
pub fn macos_modifier_flags(raw_bits: usize) -> ViewportModifiers {
    ViewportModifiers {
        shift: raw_bits & MACOS_FLAG_SHIFT != 0,
        control: raw_bits & MACOS_FLAG_CONTROL != 0,
        alt: raw_bits & MACOS_FLAG_OPTION != 0,
        super_key: raw_bits & MACOS_FLAG_COMMAND != 0,
    }
}

/// Convert an AppKit bottom-left view point into top-left physical pixel coordinates.
/// Example: `appkit_point_to_physical([10.0, 20.0], 100.0, 2.0)` returns `[20, 160]`.
pub fn appkit_point_to_physical(
    point_pt: [f64; 2],
    view_height_pt: f64,
    backing_scale: f64,
) -> [i32; 2] {
    let scale = if backing_scale.is_finite() && backing_scale > 0.0 {
        backing_scale
    } else {
        1.0
    };
    let x = (point_pt[0] * scale).round();
    let y = ((view_height_pt - point_pt[1]) * scale).round();
    [clamp_i32(x), clamp_i32(y)]
}

/// Convert physical backing pixels into positive logical AppKit points for window sizing.
/// Example: `physical_to_logical_size([1280, 960], 2.0).unwrap()` returns `[640.0, 480.0]`.
pub fn physical_to_logical_size(extent: [u32; 2], backing_scale: f64) -> Result<[f64; 2], String> {
    if extent.iter().any(|&v| v == 0 || v > i32::MAX as u32) {
        return Err(format!(
            "viewport extent {extent:?}: expected two positive 31-bit dimensions"
        ));
    }
    let scale = if backing_scale.is_finite() && backing_scale > 0.0 {
        backing_scale
    } else {
        1.0
    };
    Ok([
        (f64::from(extent[0]) / scale).max(1.0),
        (f64::from(extent[1]) / scale).max(1.0),
    ])
}

/// Convert an `NSEvent` timestamp, in seconds since the start of the system, to milliseconds.
/// The value starts again at zero after 49 days, as the time of an X11 or Win32 event does.
/// Example: `macos_event_milliseconds(1.25)` returns `1250`.
pub fn macos_event_milliseconds(seconds: f64) -> u32 {
    (seconds * 1000.0) as u64 as u32
}

/// Accumulates fractional macOS mouse wheel and trackpad scroll deltas into integer notches.
#[derive(Clone, Copy, Debug, Default)]
pub struct ScrollAccumulator {
    remainder: f64,
}

impl ScrollAccumulator {
    /// Reset accumulated scroll residual (for example on focus loss).
    pub fn reset(&mut self) {
        self.remainder = 0.0;
    }

    /// Feed one AppKit scroll event (`precise` = `hasPreciseScrollingDeltas`) and return whole notches.
    pub fn push(&mut self, delta_y: f64, precise: bool) -> i32 {
        if !delta_y.is_finite() || delta_y == 0.0 {
            return 0;
        }
        let delta_notches = if precise {
            delta_y / PRECISE_SCROLL_STEP_PT
        } else {
            delta_y
        };
        let total = self.remainder + delta_notches;
        let notches = total.trunc() as i32;
        self.remainder = total - f64::from(notches);
        notches
    }
}

/// Filter printable AppKit `NSEvent::characters` text, suppressing control, PUA function keys,
/// and Command/Control shortcut chords.
pub fn macos_text_chars(chars: &str, mods: ViewportModifiers) -> Vec<char> {
    if mods.control || mods.super_key {
        return Vec::new();
    }
    chars
        .chars()
        .filter(|&ch| !ch.is_control() && !(0xF700..=0xF8FF).contains(&(ch as u32)))
        .collect()
}

/// Return `true` when `path` carries a supported Oblikovati document or project extension.
pub fn is_supported_open_document(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            SUPPORTED_DOC_EXTENSIONS
                .iter()
                .any(|known| ext.eq_ignore_ascii_case(known))
        })
}

/// Translate a macOS Carbon/HIToolbox ANSI hardware virtual keycode (`kVK_*`) into [`ViewportPhysicalKey`].
pub fn macos_keycode_to_physical(keycode: u16) -> Option<ViewportPhysicalKey> {
    letter_or_digit_key(keycode)
        .or_else(|| punctuation_or_control_key(keycode))
        .or_else(|| function_or_nav_key(keycode))
        .or_else(|| keypad_or_modifier_key(keycode))
}

const LETTER_DIGIT_KEYS: &[(u16, ViewportPhysicalKey)] = {
    use ViewportPhysicalKey::*;
    &[
        (0x00, A),
        (0x01, S),
        (0x02, D),
        (0x03, F),
        (0x04, H),
        (0x05, G),
        (0x06, Z),
        (0x07, X),
        (0x08, C),
        (0x09, V),
        (0x0B, B),
        (0x0C, Q),
        (0x0D, W),
        (0x0E, E),
        (0x0F, R),
        (0x10, Y),
        (0x11, T),
        (0x12, Alpha1),
        (0x13, Alpha2),
        (0x14, Alpha3),
        (0x15, Alpha4),
        (0x16, Alpha6),
        (0x17, Alpha5),
        (0x19, Alpha9),
        (0x1A, Alpha7),
        (0x1C, Alpha8),
        (0x1D, Alpha0),
        (0x1F, O),
        (0x20, U),
        (0x22, I),
        (0x23, P),
        (0x25, L),
        (0x26, J),
        (0x28, K),
        (0x2D, N),
        (0x2E, M),
    ]
};

const KEYPAD_MODIFIER_KEYS: &[(u16, ViewportPhysicalKey)] = {
    use ViewportPhysicalKey::*;
    &[
        (0x36, RightSuper),
        (0x37, LeftSuper),
        (0x38, LeftShift),
        (0x39, CapsLock),
        (0x3A, LeftAlt),
        (0x3B, LeftCtrl),
        (0x3C, RightShift),
        (0x3D, RightAlt),
        (0x3E, RightCtrl),
        (0x41, KeypadDecimal),
        (0x43, KeypadMultiply),
        (0x45, KeypadAdd),
        (0x47, NumLock),
        (0x4B, KeypadDivide),
        (0x4C, KeypadEnter),
        (0x4E, KeypadSubtract),
        (0x52, Keypad0),
        (0x53, Keypad1),
        (0x54, Keypad2),
        (0x55, Keypad3),
        (0x56, Keypad4),
        (0x57, Keypad5),
        (0x58, Keypad6),
        (0x59, Keypad7),
        (0x5B, Keypad8),
        (0x5C, Keypad9),
    ]
};

fn lookup_key(table: &[(u16, ViewportPhysicalKey)], keycode: u16) -> Option<ViewportPhysicalKey> {
    table
        .iter()
        .find_map(|&(code, key)| (code == keycode).then_some(key))
}

fn letter_or_digit_key(keycode: u16) -> Option<ViewportPhysicalKey> {
    lookup_key(LETTER_DIGIT_KEYS, keycode)
}

const PUNCTUATION_CONTROL_KEYS: &[(u16, ViewportPhysicalKey)] = {
    use ViewportPhysicalKey::*;
    &[
        (0x18, Equal),
        (0x1B, Minus),
        (0x1E, RightBracket),
        (0x21, LeftBracket),
        (0x24, Enter),
        (0x27, Apostrophe),
        (0x29, Semicolon),
        (0x2A, Backslash),
        (0x2B, Comma),
        (0x2C, Slash),
        (0x2F, Period),
        (0x30, Tab),
        (0x31, Space),
        (0x32, GraveAccent),
        (0x33, Backspace),
        (0x35, Escape),
    ]
};

const FUNCTION_NAV_KEYS: &[(u16, ViewportPhysicalKey)] = {
    use ViewportPhysicalKey::*;
    &[
        (0x60, F5),
        (0x61, F6),
        (0x62, F7),
        (0x63, F3),
        (0x64, F8),
        (0x65, F9),
        (0x67, F11),
        (0x6D, F10),
        (0x6F, F12),
        (0x72, Insert),
        (0x73, Home),
        (0x74, PageUp),
        (0x75, Delete),
        (0x76, F4),
        (0x77, End),
        (0x78, F2),
        (0x79, PageDown),
        (0x7A, F1),
        (0x7B, LeftArrow),
        (0x7C, RightArrow),
        (0x7D, DownArrow),
        (0x7E, UpArrow),
    ]
};

fn punctuation_or_control_key(keycode: u16) -> Option<ViewportPhysicalKey> {
    lookup_key(PUNCTUATION_CONTROL_KEYS, keycode)
}

fn function_or_nav_key(keycode: u16) -> Option<ViewportPhysicalKey> {
    lookup_key(FUNCTION_NAV_KEYS, keycode)
}

fn keypad_or_modifier_key(keycode: u16) -> Option<ViewportPhysicalKey> {
    lookup_key(KEYPAD_MODIFIER_KEYS, keycode)
}

fn clamp_i32(value: f64) -> i32 {
    if !value.is_finite() {
        return 0;
    }
    value.clamp(f64::from(i32::MIN), f64::from(i32::MAX)) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_time_of_an_event_is_in_milliseconds_and_starts_again() {
        assert_eq!(macos_event_milliseconds(1.25), 1250);
        let round = (f64::from(u32::MAX) + 1.0) / 1000.0;
        assert_eq!(macos_event_milliseconds(round + 0.06), 60);
    }

    #[test]
    fn modifier_flags_map_command_to_super_and_option_to_alt() {
        let mods = macos_modifier_flags(MACOS_FLAG_COMMAND | MACOS_FLAG_SHIFT | MACOS_FLAG_OPTION);
        assert!(mods.super_key);
        assert!(mods.shift);
        assert!(mods.alt);
        assert!(!mods.control);
        assert_eq!(macos_modifier_flags(0), ViewportModifiers::default());
        assert!(macos_modifier_flags(MACOS_FLAG_CONTROL).control);
    }

    #[test]
    fn appkit_coordinates_flip_y_and_scale_for_retina() {
        assert_eq!(
            appkit_point_to_physical([10.0, 20.0], 100.0, 2.0),
            [20, 160]
        );
        assert_eq!(appkit_point_to_physical([5.0, 100.0], 100.0, 1.0), [5, 0]);
        assert_eq!(appkit_point_to_physical([5.0, 0.0], 100.0, 0.0), [5, 100]);
        assert_eq!(
            physical_to_logical_size([1280, 960], 2.0).unwrap(),
            [640.0, 480.0]
        );
        assert!(physical_to_logical_size([0, 480], 2.0).is_err());
    }

    #[test]
    fn scroll_accumulator_handles_discrete_and_precise_trackpad_deltas() {
        let mut acc = ScrollAccumulator::default();
        assert_eq!(acc.push(1.0, false), 1);
        assert_eq!(acc.push(-2.0, false), -2);
        assert_eq!(acc.push(6.0, true), 0);
        assert_eq!(acc.push(6.0, true), 1);
        assert_eq!(acc.push(0.0, true), 0);
        acc.reset();
        assert_eq!(acc.push(-12.0, true), -1);
    }

    #[test]
    fn keycode_table_and_text_filter_cover_ansi_navigation_and_shortcuts() {
        assert_eq!(
            macos_keycode_to_physical(0x00),
            Some(ViewportPhysicalKey::A)
        );
        assert_eq!(
            macos_keycode_to_physical(0x35),
            Some(ViewportPhysicalKey::Escape)
        );
        assert_eq!(
            macos_keycode_to_physical(0x7A),
            Some(ViewportPhysicalKey::F1)
        );
        assert_eq!(
            macos_keycode_to_physical(0x37),
            Some(ViewportPhysicalKey::LeftSuper)
        );
        assert_eq!(
            macos_keycode_to_physical(0x52),
            Some(ViewportPhysicalKey::Keypad0)
        );
        assert_eq!(macos_keycode_to_physical(0xFFFF), None);

        let plain = ViewportModifiers::default();
        let cmd = ViewportModifiers {
            super_key: true,
            ..plain
        };
        assert_eq!(macos_text_chars("ab", plain), vec!['a', 'b']);
        assert_eq!(macos_text_chars("\u{F700}\n", plain), Vec::<char>::new());
        assert_eq!(macos_text_chars("s", cmd), Vec::<char>::new());
    }

    #[test]
    fn open_document_filter_admits_all_oblikovati_extensions() {
        for name in [
            "a.opd", "b.OAD", "c.odd", "d.ord", "e.oif", "f.obk", "g.opj",
        ] {
            assert!(is_supported_open_document(Path::new(name)), "{name}");
        }
        assert!(!is_supported_open_document(Path::new("readme.txt")));
        assert!(!is_supported_open_document(Path::new("noext")));
    }
}
