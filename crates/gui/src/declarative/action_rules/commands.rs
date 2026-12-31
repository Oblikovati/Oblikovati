// SPDX-License-Identifier: GPL-2.0-only
//! Commands by name, menus, and the history.

use super::drawing::drawing_command_needs_model;
use crate::{GuiCommandState, GuiShellAction as Action, declarative::in_place_return};

pub(super) fn offers(action: &Action, state: &GuiCommandState) -> Option<bool> {
    Some(match action {
        Action::Command(id) => command(id, state),
        Action::RunCommand(_) | Action::Home => true,
        // The menu of the add-in tells if its own row is on; this question is only for commands.
        Action::RunAddInRow(_) => false,
        Action::Undo => state.undo_label.is_some() && !state.active_express(),
        Action::Redo => state.redo_label.is_some() && !state.active_express(),
        Action::OpenHistoryBrowser => !state.histories.is_empty(),
        Action::JumpHistoryTo { document, position } => has_step(state, *document, *position),
        _ => return None,
    })
}

fn command(id: &str, state: &GuiCommandState) -> bool {
    if is_sketch_edit_command(id) {
        return state.active_sketch.is_some() && !state.transaction_open;
    }
    if id == "View.SliceGraphics" {
        // The cut is at the plane of the sketch, and a 3D sketch has none.
        return state.active_sketch.is_some() && !state.transaction_open;
    }
    if id == "Freeform.AddDistance" && !state.freeform_display.smooth {
        return false;
    }
    if matches!(id, "Edit.Copy" | "Edit.Cut") && !state.can_copy {
        return false;
    }
    let target = in_place_return::has_target(id, state).unwrap_or(true);
    let held = state.drawing_updates_deferred && drawing_command_needs_model(id);
    let blocked_in_express =
        state.active_express() && matches!(id, "Modify.Finish" | "Assembly.Simplify");
    state.document.is_some() && !held && !blocked_in_express && !state.transaction_open && target
}

/// The rows of the button Project Geometry.
fn is_projection_command(id: &str) -> bool {
    matches!(
        id,
        "Sketch.ProjectGeometry" | "Sketch.ProjectCutEdges" | "Sketch.ProjectTo3DSketch"
    )
}

fn is_sketch_edit_command(id: &str) -> bool {
    let is_edit = matches!(
        id,
        "Sketch.CreateBlock"
            | "Sketch.Move"
            | "Sketch.Copy"
            | "Sketch.Rotate"
            | "Sketch.Scale"
            | "Sketch.Stretch"
            | "Sketch.Trim"
            | "Sketch.Extend"
            | "Sketch.Split"
            | "Sketch.Offset"
            | "Sketch.AutoDimension"
            | "Sketch.ShowConstraints"
            | "Sketch.ShowFormat"
    );
    is_edit || is_projection_command(id)
}

fn has_step(state: &GuiCommandState, document: u64, position: i64) -> bool {
    let mut histories = state.histories.iter();
    !state.transaction_open && position >= 0 && histories.any(|it| it.document == document)
}

#[cfg(test)]
#[path = "commands_tests.rs"]
mod tests;
