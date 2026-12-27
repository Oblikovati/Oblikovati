// SPDX-License-Identifier: GPL-2.0-only
//! Encapsulated `ShortcutChord` enforcing the ADR-0048 mandatory printable-key modifier rule.

use crate::keymap::{PhysicalKey, format_chord, parse_chord};
use oblikovati_api::types::KeyChord;
use std::{error::Error, fmt};

/// Structured error returned when constructing, registering, or customizing shortcut chords.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BindingError {
    BarePrintableShortcut {
        key: PhysicalKey,
    },
    ModifierOnlyKey {
        key: PhysicalKey,
    },
    InvalidChord {
        input: String,
        detail: String,
    },
    DuplicateOperation {
        operation_id: String,
    },
    UnknownOperation {
        operation_id: String,
    },
    ScopeConflict {
        chord: String,
        existing_operation: String,
        incoming_operation: String,
    },
}

impl fmt::Display for BindingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BarePrintableShortcut { key } => write!(
                f,
                "shortcut {key:?}: printable key requires Shift, Ctrl, or Alt"
            ),
            Self::ModifierOnlyKey { key } => {
                write!(f, "shortcut {key:?}: modifier key cannot be trigger key")
            }
            Self::InvalidChord { input, detail } => write!(f, "chord {input:?}: {detail}"),
            other => fmt_operation_binding_error(other, f),
        }
    }
}

fn fmt_operation_binding_error(err: &BindingError, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match err {
        BindingError::DuplicateOperation { operation_id } => {
            write!(f, "operation {operation_id:?}: already registered")
        }
        BindingError::UnknownOperation { operation_id } => {
            write!(f, "operation {operation_id:?}: not registered")
        }
        BindingError::ScopeConflict {
            chord,
            existing_operation,
            incoming_operation,
        } => write!(
            f,
            "chord {chord:?}: conflicts between {existing_operation:?} and {incoming_operation:?}"
        ),
        _ => Ok(()),
    }
}

impl Error for BindingError {}

/// Validated keyboard shortcut chord with private fields (construct only via [`ShortcutChord::try_new`] or [`ShortcutChord::parse`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ShortcutChord {
    key: PhysicalKey,
    ctrl: bool,
    alt: bool,
    shift: bool,
}

impl ShortcutChord {
    /// Construct a validated shortcut chord; rejects modifier-only keys and unmodified printable keys.
    pub fn try_new(
        key: PhysicalKey,
        ctrl: bool,
        alt: bool,
        shift: bool,
    ) -> Result<Self, BindingError> {
        if is_modifier_key(key) {
            return Err(BindingError::ModifierOnlyKey { key });
        }
        if is_printable_key(key) && !(ctrl || alt || shift) {
            return Err(BindingError::BarePrintableShortcut { key });
        }
        Ok(Self {
            key,
            ctrl,
            alt,
            shift,
        })
    }

    /// A chord of a constant table. `held` is Ctrl, Alt, and Shift. The compiler evaluates it, thus
    /// a chord that [`Self::try_new`] refuses stops the build and never the application.
    pub(super) const fn constant(key: PhysicalKey, held: [bool; 3]) -> Self {
        let [ctrl, alt, shift] = held;
        assert!(!is_modifier_key(key), "expected a key that is no modifier");
        assert!(
            ctrl || alt || shift || !is_printable_key(key),
            "expected a modifier for a printable key"
        );
        Self {
            key,
            ctrl,
            alt,
            shift,
        }
    }

    /// Parse a canonical chord string (e.g. `"Ctrl+Z"`, `"Shift+L"`, `"F2"`, `"Escape"`).
    /// Rejects bare single-letter printable shortcuts such as `"E"` or `"R"`.
    pub fn parse(raw: &str) -> Result<Self, BindingError> {
        let parsed = parse_chord(raw).map_err(|detail| BindingError::InvalidChord {
            input: raw.to_owned(),
            detail,
        })?;
        if parsed.key.is_empty() {
            return Err(BindingError::InvalidChord {
                input: raw.to_owned(),
                detail: "expected a non-empty key token".into(),
            });
        }
        let key = parse_physical_key(&parsed.key).ok_or_else(|| BindingError::InvalidChord {
            input: raw.to_owned(),
            detail: format!("unrecognized key {:?}", parsed.key),
        })?;
        Self::try_new(key, parsed.ctrl, parsed.alt, parsed.shift)
    }

    /// Return the physical key of this chord.
    pub const fn key(self) -> PhysicalKey {
        self.key
    }

    /// Report whether the Control modifier is required.
    pub const fn ctrl(self) -> bool {
        self.ctrl
    }

    /// Report whether the Alt modifier is required.
    pub const fn alt(self) -> bool {
        self.alt
    }

    /// Report whether the Shift modifier is required.
    pub const fn shift(self) -> bool {
        self.shift
    }

    /// Convert to canonical `oblikovati_api::types::KeyChord`.
    pub fn to_wire(self) -> KeyChord {
        KeyChord {
            key: self.key.chord_token(),
            ctrl: self.ctrl,
            alt: self.alt,
            shift: self.shift,
        }
    }
}

impl fmt::Display for ShortcutChord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&format_chord(&self.to_wire()))
    }
}

/// Report whether a physical key is a pure modifier key.
pub const fn is_modifier_key(key: PhysicalKey) -> bool {
    matches!(
        key,
        PhysicalKey::LeftCtrl
            | PhysicalKey::RightCtrl
            | PhysicalKey::LeftShift
            | PhysicalKey::RightShift
            | PhysicalKey::LeftAlt
            | PhysicalKey::RightAlt
            | PhysicalKey::LeftSuper
            | PhysicalKey::RightSuper
    )
}

const PRINTABLE_KEYS: &[PhysicalKey] = &[
    PhysicalKey::A,
    PhysicalKey::B,
    PhysicalKey::C,
    PhysicalKey::D,
    PhysicalKey::E,
    PhysicalKey::F,
    PhysicalKey::G,
    PhysicalKey::H,
    PhysicalKey::I,
    PhysicalKey::J,
    PhysicalKey::K,
    PhysicalKey::L,
    PhysicalKey::M,
    PhysicalKey::N,
    PhysicalKey::O,
    PhysicalKey::P,
    PhysicalKey::Q,
    PhysicalKey::R,
    PhysicalKey::S,
    PhysicalKey::T,
    PhysicalKey::U,
    PhysicalKey::V,
    PhysicalKey::W,
    PhysicalKey::X,
    PhysicalKey::Y,
    PhysicalKey::Z,
    PhysicalKey::Alpha0,
    PhysicalKey::Alpha1,
    PhysicalKey::Alpha2,
    PhysicalKey::Alpha3,
    PhysicalKey::Alpha4,
    PhysicalKey::Alpha5,
    PhysicalKey::Alpha6,
    PhysicalKey::Alpha7,
    PhysicalKey::Alpha8,
    PhysicalKey::Alpha9,
    PhysicalKey::Keypad0,
    PhysicalKey::Keypad1,
    PhysicalKey::Keypad2,
    PhysicalKey::Keypad3,
    PhysicalKey::Keypad4,
    PhysicalKey::Keypad5,
    PhysicalKey::Keypad6,
    PhysicalKey::Keypad7,
    PhysicalKey::Keypad8,
    PhysicalKey::Keypad9,
    PhysicalKey::Space,
    PhysicalKey::Apostrophe,
    PhysicalKey::Comma,
    PhysicalKey::Minus,
    PhysicalKey::Period,
    PhysicalKey::Slash,
    PhysicalKey::Semicolon,
    PhysicalKey::Equal,
    PhysicalKey::LeftBracket,
    PhysicalKey::Backslash,
    PhysicalKey::RightBracket,
    PhysicalKey::GraveAccent,
    PhysicalKey::KeypadDecimal,
    PhysicalKey::KeypadDivide,
    PhysicalKey::KeypadMultiply,
    PhysicalKey::KeypadSubtract,
    PhysicalKey::KeypadAdd,
    PhysicalKey::KeypadEqual,
];

/// Report whether a physical key produces printable characters (`A-Z`, `0-9`, punctuation, space).
pub const fn is_printable_key(key: PhysicalKey) -> bool {
    let mut i = 0;
    while i < PRINTABLE_KEYS.len() {
        if PRINTABLE_KEYS[i] as u16 == key as u16 {
            return true;
        }
        i += 1;
    }
    false
}

/// Report whether a key routes to a focused in-canvas dimension input box ahead of Command Bar.
pub const fn is_dimension_input_key(key: PhysicalKey) -> bool {
    use PhysicalKey::*;
    is_printable_key(key)
        || matches!(
            key,
            Tab | Enter | KeypadEnter | Backspace | Delete | LeftArrow | RightArrow | Home | End
        )
}

fn parse_physical_key(token: &str) -> Option<PhysicalKey> {
    if let Some(punct) = parse_punctuation_or_alias_key(token) {
        return Some(punct);
    }
    PhysicalKey::ALL
        .iter()
        .copied()
        .find(|key| key.chord_token().eq_ignore_ascii_case(token))
}

fn parse_punctuation_or_alias_key(token: &str) -> Option<PhysicalKey> {
    use PhysicalKey::*;
    Some(match token {
        "-" => Minus,
        "=" => Equal,
        "/" => Slash,
        "," => Comma,
        "." => Period,
        ";" => Semicolon,
        "'" => Apostrophe,
        "[" => LeftBracket,
        "]" => RightBracket,
        "\\" => Backslash,
        "`" => GraveAccent,
        t if t.eq_ignore_ascii_case("Esc") => Escape,
        t if t.eq_ignore_ascii_case("Del") => Delete,
        _ => return None,
    })
}
