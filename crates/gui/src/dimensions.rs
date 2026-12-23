// SPDX-License-Identifier: GPL-2.0-only
//! The choices of the user about the dimensions of the open sketch.

/// What a click selects first where a sketch entity is under a dimension label.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSketchSelectionPriority {
    #[default]
    Sketch,
    Annotation,
}

/// One choice about dimensions; example: `GuiDimensionAction::Start` starts the Dimension tool.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiDimensionAction {
    Start,
    /// The size that the active tool measures, for example "Horizontal" or "Radius".
    SetMeasure(String),
    /// Make the selected dimensions driven, or let them set their sizes again.
    ToggleSelectedDriven,
    SetSelectionPriority(GuiSketchSelectionPriority),
}
