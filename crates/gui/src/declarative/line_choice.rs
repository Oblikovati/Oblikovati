// SPDX-License-Identifier: GPL-2.0-only
//! The choices in the menu of the active Line command and of an active sketch pattern command.

/// One choice; example: `GuiLineChoice::Close` draws a segment to the first corner of the chain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiLineChoice {
    /// End the command. The segments that the user drew stay.
    Finish,
    /// Start a new chain. The segments that the user drew stay.
    Restart,
    /// Draw the segment to the first corner of the chain.
    Close,
}

/// One choice in the menu of a sketch pattern; example: `GuiPatternMenuChoice::Continue` keeps the
/// command open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiPatternMenuChoice {
    /// Make the pattern and end the command, the same as OK in its panel.
    Finish,
    /// Close the menu and go on with the command.
    Continue,
}
