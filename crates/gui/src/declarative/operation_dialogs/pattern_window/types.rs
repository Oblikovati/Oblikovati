// SPDX-License-Identifier: GPL-2.0-only
//! What the Pattern Component window shows, and what the user asks for there.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiPatternMode {
    /// The components follow a pattern feature of a part.
    #[default]
    Associative,
    Rectangular,
    Circular,
}

/// The selection button that gets the next click.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiPatternPick {
    Component,
    PartPattern,
    Column,
    Row,
    Axis,
    RadiusPoint,
}

/// The inputs that the user changes in the window. The numbers are texts with units.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiPatternDraft {
    pub mode: GuiPatternMode,
    pub active: Option<GuiPatternPick>,
    /// The columns, the rows, and the turn go in the other direction.
    pub reversed: [bool; 3],
    /// Columns, rows, and elements about the axis.
    pub counts: [String; 3],
    pub spacings: [String; 2],
    pub angle: String,
    /// The angle is the one of all elements together.
    pub fitted: bool,
    /// Each element keeps the orientation of the first one.
    pub keeps_orientation: bool,
}

impl Default for GuiPatternDraft {
    fn default() -> Self {
        Self {
            mode: GuiPatternMode::default(),
            active: Some(GuiPatternPick::Component),
            reversed: [false; 3],
            counts: ["2", "1", "4"].map(str::to_owned),
            spacings: ["2 mm", "2 mm"].map(str::to_owned),
            angle: "90 deg".into(),
            fitted: false,
            keeps_orientation: false,
        }
    }
}

/// The Pattern Component window; it edits a pattern when `is_edit` is on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiPatternWindow {
    pub is_edit: bool,
    pub draft: GuiPatternDraft,
    /// The names of the selected items; empty for a button without one.
    pub component: String,
    /// The pattern feature that the components follow.
    pub followed: String,
    /// The column, the row, and the turn axis.
    pub directions: [String; 3],
    pub radius_point: String,
    pub can_accept: bool,
    pub refusal: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiPatternAction {
    Change(Box<GuiPatternDraft>),
    Accept,
    Close,
}
