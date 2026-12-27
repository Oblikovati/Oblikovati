// SPDX-License-Identifier: GPL-2.0-only
//! The public action ids of the built-in operations.
//!
//! The API contract (`types::ActionID`) gives a registered command its own id and a built-in
//! operation a reserved id, for example `edit.undo`. The router has one id form for both.

/// (operation of the router, reserved action id)
const RESERVED: &[(&str, &str)] = &[
    ("Edit.Undo", "edit.undo"),
    ("Edit.Redo", "edit.redo"),
    ("Edit.RedoAlt", "edit.redo_alternate"),
    ("File.Save", "file.save"),
    ("Tool.Cancel", "tool.cancel"),
    ("View.Pan", "view.pan"),
    ("View.Zoom", "view.zoom"),
    ("View.Orbit", "view.orbit"),
    ("View.Previous", "view.previous"),
    ("View.Home", "view.home"),
];

pub(super) fn action_id(operation: &str) -> &str {
    let entry = RESERVED.iter().find(|(name, _)| *name == operation);
    entry.map_or(operation, |(_, action)| action)
}

pub(super) fn operation_id(action: &str) -> &str {
    let entry = RESERVED.iter().find(|(_, name)| *name == action);
    entry.map_or(action, |(operation, _)| operation)
}
