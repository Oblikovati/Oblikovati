// SPDX-License-Identifier: GPL-2.0-only
//! The operations of the shell that no document command registers.
use super::{BindableOperation, BindingScope, ShortcutChord, TriggerMode};
use crate::keymap::PhysicalKey;
use oblikovati_api::types::{
    BASE_ENVIRONMENT, Environment, SKETCH_ENVIRONMENT, SKETCH3_D_ENVIRONMENT,
};

/// Ctrl, Alt, and Shift.
type Held = [bool; 3];
const PLAIN: Held = [false, false, false];
const CTRL: Held = [true, false, false];
const SHIFT: Held = [false, false, true];
const CTRL_SHIFT: Held = [true, false, true];
const ALT: Held = [false, true, false];

const DEFAULT_GLOBAL_OPS: &[(&str, &str, &str, TriggerMode, ShortcutChord)] = &[
    (
        "Edit.Undo",
        "Edit.Undo",
        "Undo",
        TriggerMode::Repeatable,
        ShortcutChord::constant(PhysicalKey::Z, CTRL),
    ),
    (
        "Edit.Redo",
        "Edit.Redo",
        "Redo",
        TriggerMode::Repeatable,
        ShortcutChord::constant(PhysicalKey::Y, CTRL),
    ),
    (
        "Edit.RedoAlt",
        "Edit.Redo",
        "Redo (Alt)",
        TriggerMode::Repeatable,
        ShortcutChord::constant(PhysicalKey::Z, CTRL_SHIFT),
    ),
    (
        "File.Save",
        "File.Save",
        "Save",
        TriggerMode::PressOnce,
        ShortcutChord::constant(PhysicalKey::S, CTRL),
    ),
    (
        "Tool.Cancel",
        "Tool.Cancel",
        "Cancel",
        TriggerMode::PressOnce,
        ShortcutChord::constant(PhysicalKey::Escape, PLAIN),
    ),
    (
        "View.Pan",
        "View.Pan",
        "Pan",
        TriggerMode::HoldContinuous,
        ShortcutChord::constant(PhysicalKey::F2, PLAIN),
    ),
    (
        "View.Zoom",
        "View.Zoom",
        "Zoom",
        TriggerMode::HoldContinuous,
        ShortcutChord::constant(PhysicalKey::F3, PLAIN),
    ),
    (
        "View.Orbit",
        "View.Orbit",
        "Orbit",
        TriggerMode::HoldContinuous,
        ShortcutChord::constant(PhysicalKey::F4, PLAIN),
    ),
    (
        "View.Previous",
        "View.Previous",
        "Previous View",
        TriggerMode::PressOnce,
        ShortcutChord::constant(PhysicalKey::F5, PLAIN),
    ),
    (
        "View.Home",
        "View.Home",
        "Home View",
        TriggerMode::PressOnce,
        ShortcutChord::constant(PhysicalKey::F6, PLAIN),
    ),
    (
        "View.FindInBrowser",
        "View.FindInBrowser",
        "Find in Browser",
        TriggerMode::PressOnce,
        ShortcutChord::constant(PhysicalKey::B, CTRL),
    ),
    (
        "File.New",
        "File.New",
        "New",
        TriggerMode::PressOnce,
        ShortcutChord::constant(PhysicalKey::N, CTRL),
    ),
    (
        "View.Close",
        "View.Close",
        "Close",
        TriggerMode::PressOnce,
        ShortcutChord::constant(PhysicalKey::W, CTRL),
    ),
    (
        "Drawing.PreviousSheet",
        "Drawing.PreviousSheet",
        "Previous Sheet",
        TriggerMode::PressOnce,
        ShortcutChord::constant(PhysicalKey::PageUp, CTRL),
    ),
    (
        "Drawing.NextSheet",
        "Drawing.NextSheet",
        "Next Sheet",
        TriggerMode::PressOnce,
        ShortcutChord::constant(PhysicalKey::PageDown, CTRL),
    ),
];

const DEFAULT_ENVIRONMENT_OPS: &[(&str, &str, Environment, ShortcutChord)] = &[
    (
        "Sketch.ShowAllConstraints",
        "Show All Constraints",
        SKETCH_ENVIRONMENT,
        ShortcutChord::constant(PhysicalKey::F8, PLAIN),
    ),
    (
        "Sketch.HideAllConstraints",
        "Hide All Constraints",
        SKETCH_ENVIRONMENT,
        ShortcutChord::constant(PhysicalKey::F9, PLAIN),
    ),
    (
        "View.SliceGraphics",
        "Slice Graphics",
        SKETCH_ENVIRONMENT,
        ShortcutChord::constant(PhysicalKey::F7, PLAIN),
    ),
    (
        "Sketch3D.ShowAllConstraints",
        "Show All Constraints",
        SKETCH3_D_ENVIRONMENT,
        ShortcutChord::constant(PhysicalKey::F8, PLAIN),
    ),
    (
        "Sketch3D.HideAllConstraints",
        "Hide All Constraints",
        SKETCH3_D_ENVIRONMENT,
        ShortcutChord::constant(PhysicalKey::F9, PLAIN),
    ),
    (
        "Sketch.SelectionPriority",
        "Selection Priority",
        SKETCH_ENVIRONMENT,
        ShortcutChord::constant(PhysicalKey::F10, SHIFT),
    ),
    (
        "Assembly.FreeMove",
        "Free Move",
        BASE_ENVIRONMENT,
        ShortcutChord::constant(PhysicalKey::V, SHIFT),
    ),
    (
        "Edit.Copy",
        "Copy",
        BASE_ENVIRONMENT,
        ShortcutChord::constant(PhysicalKey::C, CTRL),
    ),
    (
        "Edit.Cut",
        "Cut",
        BASE_ENVIRONMENT,
        ShortcutChord::constant(PhysicalKey::X, CTRL),
    ),
    (
        "Edit.Paste",
        "Paste",
        BASE_ENVIRONMENT,
        ShortcutChord::constant(PhysicalKey::V, CTRL),
    ),
];

/// The operation, its name, the title of its dialog, and its chord.
const DEFAULT_DIALOG_OPS: &[(&str, &str, &str, ShortcutChord)] = &[(
    "Tools.ApplyApplicationOptions",
    "Apply Application Options",
    "Application Options",
    ShortcutChord::constant(PhysicalKey::A, ALT),
)];

pub(super) fn canonical_default_operations() -> Vec<BindableOperation> {
    let mut ops: Vec<BindableOperation> = DEFAULT_GLOBAL_OPS
        .iter()
        .map(|&(id, cmd, name, trigger, chord)| {
            bind(id, cmd, name, BindingScope::Global, trigger, chord)
        })
        .collect();
    ops.extend(
        DEFAULT_ENVIRONMENT_OPS
            .iter()
            .map(|&(id, name, environment, chord)| {
                let scope = BindingScope::Environment(environment);
                bind(id, id, name, scope, TriggerMode::PressOnce, chord)
            }),
    );
    ops.extend(dialog_operations());
    ops
}

fn dialog_operations() -> impl Iterator<Item = BindableOperation> {
    DEFAULT_DIALOG_OPS.iter().map(|&(id, name, dialog, chord)| {
        let scope = BindingScope::Dialog(dialog.into());
        bind(id, id, name, scope, TriggerMode::PressOnce, chord)
    })
}

fn bind(
    operation_id: &str,
    command_id: &str,
    display_name: &str,
    scope: BindingScope,
    trigger: TriggerMode,
    chord: ShortcutChord,
) -> BindableOperation {
    BindableOperation {
        operation_id: operation_id.into(),
        command_id: command_id.into(),
        display_name: display_name.into(),
        scope,
        trigger,
        default_chord: Some(chord),
    }
}

#[cfg(test)]
#[path = "defaults_tests.rs"]
mod tests;
