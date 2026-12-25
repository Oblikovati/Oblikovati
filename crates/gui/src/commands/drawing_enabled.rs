// SPDX-License-Identifier: GPL-2.0-only
//! The drawing commands that read the model of the drawing (#4422).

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
