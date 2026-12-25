// SPDX-License-Identifier: GPL-2.0-only
//! Headless `InteractiveTool` contract driven identically by viewport picks, panel edits, and Command Bar tokens.

use crate::{
    cmdline::CommandToken,
    panel::{PanelControlSpec, PanelValue, PropertyPanelSpec},
    slice::ToolLaunchMode,
};
use std::collections::BTreeMap;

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

    /// Report whether this tool is creating a new feature or editing an existing feature.
    fn launch_mode(&self) -> ToolLaunchMode {
        ToolLaunchMode::Create
    }

    /// Snapshot current panel field values for transactional commit into the active document.
    fn commit_values(&self) -> BTreeMap<String, PanelValue> {
        extract_panel_values(&self.panel_spec())
    }
}

fn extract_panel_values(spec: &PropertyPanelSpec) -> BTreeMap<String, PanelValue> {
    let mut out = BTreeMap::new();
    for section in &spec.sections {
        for control in &section.controls {
            insert_control_value(control, &mut out);
        }
    }
    out
}

fn insert_control_value(control: &PanelControlSpec, out: &mut BTreeMap<String, PanelValue>) {
    match control {
        PanelControlSpec::QuantityInput { id, expression, .. } => {
            out.insert(id.clone(), PanelValue::Expression(expression.clone()));
        }
        PanelControlSpec::EnumChoice { id, selected, .. } => {
            out.insert(id.clone(), PanelValue::Choice(selected.clone()));
        }
        PanelControlSpec::Toggle { id, checked, .. } => {
            out.insert(id.clone(), PanelValue::Toggle(*checked));
        }
        PanelControlSpec::TextInput { id, value, .. } => {
            out.insert(id.clone(), PanelValue::Text(value.clone()));
        }
        // The tool itself has the state of a table.
        PanelControlSpec::Selector { .. }
        | PanelControlSpec::CustomView { .. }
        | PanelControlSpec::Button { .. }
        | PanelControlSpec::Note { .. }
        | PanelControlSpec::Table { .. } => {}
    }
}

/// What the active tool does with the next pick.
///
/// # Example
/// ```
/// use oblikovati_command_core::SketchPickCheck;
/// let zero_width = SketchPickCheck::Refused { field: Some("secondary"), reason: None };
/// assert_ne!(zero_width, SketchPickCheck::Fits);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SketchPickCheck {
    /// The tool takes the pick.
    Fits,
    /// The step stays active. `field` has a typed size that the shape cannot have.
    Refused {
        field: Option<&'static str>,
        reason: Option<String>,
    },
    /// The typed size needs a side, and the pick gives none: the tool asks for the pick before it
    /// again.
    StepsBack,
    /// The user typed a zero size for a rectangle: the tool starts again and draws nothing.
    DrawsNothing,
}
