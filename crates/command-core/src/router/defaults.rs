// SPDX-License-Identifier: GPL-2.0-only
//! The operations of the shell that no document command registers.
use super::{BindableOperation, BindingScope, ShortcutChord, TriggerMode};
use oblikovati_api::types::{
    BASE_ENVIRONMENT, Environment, SKETCH_ENVIRONMENT, SKETCH3_D_ENVIRONMENT,
};

const DEFAULT_GLOBAL_OPS: &[(&str, &str, &str, TriggerMode, &str)] = &[
    (
        "Edit.Undo",
        "Edit.Undo",
        "Undo",
        TriggerMode::Repeatable,
        "Ctrl+Z",
    ),
    (
        "Edit.Redo",
        "Edit.Redo",
        "Redo",
        TriggerMode::Repeatable,
        "Ctrl+Y",
    ),
    (
        "Edit.RedoAlt",
        "Edit.Redo",
        "Redo (Alt)",
        TriggerMode::Repeatable,
        "Ctrl+Shift+Z",
    ),
    (
        "File.Save",
        "File.Save",
        "Save",
        TriggerMode::PressOnce,
        "Ctrl+S",
    ),
    (
        "Tool.Cancel",
        "Tool.Cancel",
        "Cancel",
        TriggerMode::PressOnce,
        "Escape",
    ),
    (
        "View.Pan",
        "View.Pan",
        "Pan",
        TriggerMode::HoldContinuous,
        "F2",
    ),
    (
        "View.Zoom",
        "View.Zoom",
        "Zoom",
        TriggerMode::HoldContinuous,
        "F3",
    ),
    (
        "View.Orbit",
        "View.Orbit",
        "Orbit",
        TriggerMode::HoldContinuous,
        "F4",
    ),
    (
        "View.Previous",
        "View.Previous",
        "Previous View",
        TriggerMode::PressOnce,
        "F5",
    ),
    (
        "View.Home",
        "View.Home",
        "Home View",
        TriggerMode::PressOnce,
        "F6",
    ),
    (
        "GetStarted.NewPart",
        "GetStarted.NewPart",
        "New Part",
        TriggerMode::PressOnce,
        "Ctrl+N",
    ),
    (
        "View.Close",
        "View.Close",
        "Close",
        TriggerMode::PressOnce,
        "Ctrl+W",
    ),
    (
        "Drawing.PreviousSheet",
        "Drawing.PreviousSheet",
        "Previous Sheet",
        TriggerMode::PressOnce,
        "Ctrl+PageUp",
    ),
    (
        "Drawing.NextSheet",
        "Drawing.NextSheet",
        "Next Sheet",
        TriggerMode::PressOnce,
        "Ctrl+PageDown",
    ),
];

const DEFAULT_ENVIRONMENT_OPS: &[(&str, &str, Environment, &str)] = &[
    (
        "Sketch.ShowAllConstraints",
        "Show All Constraints",
        SKETCH_ENVIRONMENT,
        "F8",
    ),
    (
        "Sketch.HideAllConstraints",
        "Hide All Constraints",
        SKETCH_ENVIRONMENT,
        "F9",
    ),
    (
        "Sketch3D.ShowAllConstraints",
        "Show All Constraints",
        SKETCH3_D_ENVIRONMENT,
        "F8",
    ),
    (
        "Sketch3D.HideAllConstraints",
        "Hide All Constraints",
        SKETCH3_D_ENVIRONMENT,
        "F9",
    ),
    (
        "Sketch.SelectionPriority",
        "Selection Priority",
        SKETCH_ENVIRONMENT,
        "Shift+F10",
    ),
    (
        "Assembly.FreeMove",
        "Free Move",
        BASE_ENVIRONMENT,
        "Shift+V",
    ),
];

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
    ops
}

fn bind(
    operation_id: &str,
    command_id: &str,
    display_name: &str,
    scope: BindingScope,
    trigger: TriggerMode,
    chord: &str,
) -> BindableOperation {
    BindableOperation {
        operation_id: operation_id.into(),
        command_id: command_id.into(),
        display_name: display_name.into(),
        scope,
        trigger,
        default_chord: Some(ShortcutChord::parse(chord).expect("valid default chord")),
    }
}
