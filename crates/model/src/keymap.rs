// SPDX-License-Identifier: GPL-2.0-only
//! Strangler re-exports of keymap types moved to `oblikovati-command-core`.

pub use oblikovati_command_core::{
    ChordMatchOutcome, ChordSequenceMatcher, DEFAULT_CHORD_TIMEOUT, Keymap, KeymapAction,
    KeymapContext, KeymapPreferenceAccess, KeymapPreferences, PhysicalKey, format_chord,
    parse_chord,
};
