// SPDX-License-Identifier: GPL-2.0-only
//! The choices in the menu of the active Line, sketch pattern, and Offset commands.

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

/// One choice in the menu of the active Offset command; example: `GuiOffsetChoice::LoopSelect`
/// changes the switch for full loops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiOffsetChoice {
    /// End the selection of the source curves.
    Continue,
    /// One click takes the full connected chain, or only one curve.
    LoopSelect,
    /// The result keeps its distance from the source, or is free.
    ConstrainOffset,
}
