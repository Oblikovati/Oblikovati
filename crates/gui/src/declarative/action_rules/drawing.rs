// SPDX-License-Identifier: GPL-2.0-only
//! The sheets of a drawing, and the drawing commands that read its model (#4422).

use crate::{GuiCommandState, GuiShellAction as Action, GuiStyleEditorAction, GuiTableAction};

/// These commands change only the sheet, thus a drawing with deferred updates keeps them.
const SHEET_ONLY: [&str; 8] = [
    "Drawing.NewSheet",
    "Drawing.StartSketch",
    "Drawing.SketchLine",
    "Drawing.SketchCircle",
    "Drawing.SketchRectangle",
    "Drawing.FinishSketch",
    "Drawing.Text",
    "Drawing.GeneralTable",
];

/// Whether a command needs the model of the drawing: a view, or an annotation that belongs to one.
///
/// # Example
/// ```
/// use oblikovati_gui::drawing_command_needs_model;
/// assert!(drawing_command_needs_model("Drawing.BaseView"));
/// assert!(!drawing_command_needs_model("Drawing.NewSheet"));
/// ```
pub fn drawing_command_needs_model(id: &str) -> bool {
    id.starts_with("Drawing.") && !SHEET_ONLY.contains(&id)
}

pub(super) fn offers(action: &Action, state: &GuiCommandState) -> Option<bool> {
    Some(match action {
        Action::DrawingSheet(_)
        | Action::PickSheet(_)
        | Action::OpenSheetMenu(_)
        | Action::AnswerDrawingPrompt(_)
        | Action::EditText(_)
        | Action::CancelModelFile
        | Action::PointAtSheet(..)
        | Action::CloseSheetNotice => true,
        Action::StyleEditor(GuiStyleEditorAction::Assign(_)) => state.sheet_tool.styles.can_assign,
        Action::StyleEditor(_) => state.style_editor.is_some(),
        Action::Table(GuiTableAction::Source(_)) => state.table_source_folder.is_some(),
        Action::Table(_) => state.table_editor.is_some(),
        _ => return None,
    })
}
