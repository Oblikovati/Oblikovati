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

impl ToolPick {
    /// The text of this pick in the selection field of a property panel.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::ToolPick;
    /// assert_eq!(ToolPick::Point2D([1.0, 2.5]).field_text(), "pt2:1.000,2.500");
    /// ```
    pub fn field_text(&self) -> String {
        match self {
            Self::Point2D([x, y]) => format!("pt2:{x:.3},{y:.3}"),
            Self::Point3D([x, y, z]) => format!("pt3:{x:.3},{y:.3},{z:.3}"),
            Self::Entity { id, role } => format!("{role}:{id}"),
        }
    }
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

    /// Tell the tool which selector of its panel the user activated.
    fn focus_selector(&mut self, _field_id: Option<&str>) {}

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
    let entry = match control {
        PanelControlSpec::QuantityInput { id, expression, .. } => {
            Some((id, PanelValue::Expression(expression.clone())))
        }
        PanelControlSpec::EnumChoice { id, selected, .. } => {
            Some((id, PanelValue::Choice(selected.clone())))
        }
        PanelControlSpec::Toggle { id, checked, .. } => Some((id, PanelValue::Toggle(*checked))),
        PanelControlSpec::TextInput { id, value, .. } => {
            Some((id, PanelValue::Text(value.clone())))
        }
        // The tool itself has the state of a table.
        _ => None,
    };
    if let Some((id, value)) = entry {
        out.insert(id.clone(), value);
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
