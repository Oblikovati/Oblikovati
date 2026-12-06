// SPDX-License-Identifier: GPL-2.0-only
//! Headless `InteractiveTool` contract driven identically by viewport picks, panel edits, and Command Bar tokens.

use crate::{
    cmdline::CommandToken,
    panel::{PanelValue, PropertyPanelSpec},
};

/// Normalized geometry/canvas pick delivered to an active [`InteractiveTool`].
#[derive(Clone, Debug, PartialEq)]
pub enum ToolPick {
    Point2D([f64; 2]),
    Point3D([f64; 3]),
    Entity { id: String, role: String },
}

/// Outcome of one step inside an [`InteractiveTool`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ToolStepOutcome {
    /// Tool stays active with an updated prompt and optional output message.
    Continue {
        prompt: String,
        message: Option<String>,
    },
    /// Tool committed its operation and finished cleanly.
    Committed { message: String },
    /// Tool cancelled cleanly and returned focus to the Command Bar.
    Cancelled { message: String },
    /// Input was declined without aborting the tool.
    Rejected { reason: String },
}

/// Interactive CAD tool driven identically from viewport picks, [`PropertyPanelSpec`] edits,
/// and Command Bar REPL tokens.
pub trait InteractiveTool {
    fn command_id(&self) -> &str;
    fn prompt(&self) -> &str;
    fn options(&self) -> &[&str];
    fn panel_spec(&self) -> PropertyPanelSpec;
    fn on_viewport_pick(&mut self, pick: ToolPick) -> ToolStepOutcome;
    fn on_panel_edit(&mut self, field_id: &str, value: PanelValue) -> ToolStepOutcome;
    fn on_command_token(&mut self, token: &CommandToken) -> ToolStepOutcome;
    fn on_enter(&mut self) -> ToolStepOutcome;
    fn on_escape(&mut self) -> ToolStepOutcome;

    /// Report whether this tool currently owns a focused in-canvas dimension input box
    /// so [`crate::KeyboardRouter`] routes typed digits, `Tab`, and `Enter` here before the Command Bar.
    fn dimension_input_focused(&self) -> bool {
        false
    }
}
