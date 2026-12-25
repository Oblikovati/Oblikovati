// SPDX-License-Identifier: GPL-2.0-only
//! GUI shell actions for creating, navigating, copying, and deleting drawing sheets.

use oblikovati_command_core::PanelValue;

/// Actions dispatched by drawing sheet ribbon, browser, shortcut, and dialog controls.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiDrawingSheetAction {
    /// Add a sheet with the paper of the active sheet, or with the paper of a named format.
    NewSheet {
        drawing: u64,
        format: Option<String>,
    },
    Activate {
        drawing: u64,
        sheet_index: usize,
    },
    PreviousSheet {
        drawing: u64,
    },
    NextSheet {
        drawing: u64,
    },
    DeleteSheet {
        drawing: u64,
        sheet_index: usize,
    },
    CopySheet {
        drawing: u64,
        sheet_index: usize,
    },
    PasteSheet {
        drawing: u64,
    },
    /// Open the panel of a sheet, to change its paper and its name.
    EditSheet {
        drawing: u64,
        sheet_index: usize,
    },
    /// Keep the paper of a sheet as a named format.
    CreateFormat {
        drawing: u64,
        sheet_index: usize,
    },
    /// Open the panel of the view with this name.
    EditView {
        drawing: u64,
        view: String,
    },
    /// Do the work of the open command, as OK in its panel does.
    FinishCommand {
        drawing: u64,
    },
    /// Show or hide the caption under a view.
    ShowViewLabel {
        drawing: u64,
        view: String,
        show: bool,
    },
    /// Turn a view around its middle; a positive angle is counterclockwise.
    RotateView {
        drawing: u64,
        view: String,
        by_deg: f64,
    },
    /// Put a view in line with the view that the user clicks next.
    AlignView {
        drawing: u64,
        view: String,
        alignment: GuiViewAlignment,
    },
    /// Let a view move away from the view that it is in line with.
    BreakAlignment {
        drawing: u64,
        view: String,
    },
    /// Open the text editor of the caption of a view.
    EditViewLabel {
        drawing: u64,
        view: String,
    },
    /// Open the text editor of a note or of a leader text of the active sheet.
    EditNote {
        drawing: u64,
        note: String,
    },
    /// Open the editor of a dimension of the active sheet.
    EditDimension {
        drawing: u64,
        dimension: String,
    },
    /// Give fields of a dimension new values, as in its editor.
    SetDimension {
        drawing: u64,
        dimension: String,
        fields: Vec<(&'static str, PanelValue)>,
    },
    /// Do a command of the menu of a dimension.
    ChangeDimension {
        drawing: u64,
        dimension: String,
        change: GuiSheetDimensionChange,
    },
    /// Choose an option or a precision for an ordinate dimension and its set.
    ChooseForOrdinates {
        drawing: u64,
        dimension: String,
        row: &'static str,
    },
    /// Choose the type of the next dimension, its arrowheads, or what a click snaps to.
    ChooseForDimension {
        drawing: u64,
        row: &'static str,
    },
    /// Open the editor for each new dimension, or place new dimensions without it.
    ToggleDimensionEditor {
        drawing: u64,
    },
    /// Take back the last point of the leader that the user places.
    RemoveLastPoint {
        drawing: u64,
    },
    /// Open the window for the arrowhead of a leader text.
    EditLeaderArrow {
        drawing: u64,
        note: String,
    },
    /// Open the window for the notation of the values in a note or in a leader text.
    EditUnitAttributes {
        drawing: u64,
        note: String,
    },
    /// Remove a note or a leader text from the sheet.
    DeleteNote {
        drawing: u64,
        note: String,
    },
    /// Turn a note a quarter of a turn around its position.
    TurnNote {
        drawing: u64,
        note: String,
        clockwise: bool,
    },
    /// Let a section look to the other side of its cutting line.
    ReverseSection {
        drawing: u64,
        view: String,
    },
    /// Show the entire cutting line of a section, or only its ends.
    ShowSectionLine {
        drawing: u64,
        view: String,
        entire: bool,
    },
    /// Open the sketch of the cutting line of a section.
    EditSectionLine {
        drawing: u64,
        view: String,
    },
    /// Open the window for the depth of a section.
    EditSection {
        drawing: u64,
        view: String,
    },
    /// Open the window for the first or for the last arrowhead of a cutting line.
    EditSectionArrow {
        drawing: u64,
        view: String,
        is_first: bool,
    },
    /// Open the window for the shapes and the lines of a detail.
    EditDetail {
        drawing: u64,
        view: String,
    },
    /// Show where a change of a view is on the sheet, for example a break.
    SelectItem {
        drawing: u64,
        view: String,
        item: String,
    },
    /// Open the panel of a change of a view.
    EditItem {
        drawing: u64,
        view: String,
        item: String,
    },
    DeleteItem {
        drawing: u64,
        view: String,
        item: String,
    },
    /// Mark a table on the sheet, and look if its source file changed.
    SelectTable {
        drawing: u64,
        table: String,
    },
    EditTable {
        drawing: u64,
        table: String,
    },
    /// Take the rows of the source file.
    UpdateTable {
        drawing: u64,
        table: String,
    },
    /// Turn a table a quarter of a turn.
    TurnTable {
        drawing: u64,
        table: String,
        clockwise: bool,
    },
    /// Show or hide the lines of the crop of a view.
    ShowCropLines {
        drawing: u64,
        view: String,
        show: bool,
    },
}

/// A message about the sheet that the user must confirm.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiSheetNotice {
    pub title: &'static str,
    pub text: String,
    /// The label of the only button.
    pub answer: &'static str,
}

/// The commands of the menu of a dimension. Those from `MakeOrigin` to `Arrange` need a baseline
/// set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSheetDimensionChange {
    /// Measure the set from the far end of this member.
    MakeOrigin,
    /// The next clicks add members to the set.
    AddMember,
    DetachMember,
    DeleteMember,
    /// Put the lines of the set in equal steps.
    Arrange,
    /// Open the window for the text around the value.
    Text,
    /// The next click is the new view of the dimension, or the new place in its view.
    Move,
    /// Open the window for the form of the first arrowhead.
    FirstArrowhead,
    SecondArrowhead,
    /// Open the editor with the style of the dimension.
    Style,
}

/// How a view stays in line with a different view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiViewAlignment {
    /// The two views have the same height on the sheet.
    Horizontal,
    /// One view is above the other view.
    Vertical,
    /// The view keeps its distance in the two directions.
    InPosition,
}
