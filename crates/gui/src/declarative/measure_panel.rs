// SPDX-License-Identifier: GPL-2.0-only
//! The panel of the Measure command: the report on the picked items (#4430).

use crate::accessible_controls::AccessibleControls;
use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

const TITLE: &str = "Measure";
const PROMPT: &str = "Select a point or a curve.";
const MODEL_PROMPT: &str = "Select a face, an edge, or a curve.";
/// Space between the panel and the corner of the view.
const MARGIN: f32 = 12.0;
/// The longest report has two circles, and it fits without a scroll bar.
const SIZE: [f32; 2] = [330.0, 460.0];

/// The window is open while Measure runs.
#[derive(Default)]
pub(crate) struct MeasureWindow {
    open: DockableState,
}
impl DockableWindow for MeasureWindow {}

/// What Measure reports now.
///
/// # Example
/// ```
/// let panel = oblikovati_gui::GuiMeasurePanel {
///     rows: vec!["Selection 1: Curve".into(), "Length 8.000 mm".into()],
///     on_model: false,
/// };
/// assert_eq!(panel.rows[1], "Length 8.000 mm");
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiMeasurePanel {
    /// The lines of the report; empty before the first pick.
    pub rows: Vec<String>,
    /// The command measures faces and edges of the model, not items of a sketch.
    pub on_model: bool,
}

/// What the user does with the panel; example: `GuiMeasureChoice::Done` ends the command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiMeasureChoice {
    ClearSelections,
    Done,
}

impl MeasureWindow {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(TITLE, &self.open)
    }

    pub(crate) fn draw(
        &self,
        ui: &Ui,
        commands: &GuiCommandState,
        area: WorkspaceArea,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.open.set_open(commands.measure_panel.is_some());
        let Some(panel) = &commands.measure_panel else {
            return;
        };
        Self::fit_dockable(ui, TITLE, [area.left + MARGIN, area.top + MARGIN], SIZE);
        let mut open = true;
        Self::dockable_window(ui, TITLE, &mut open).build(|| {
            actions.extend(draw_body(ui, panel).map(GuiShellAction::Measure));
        });
        if !open {
            actions.push(GuiShellAction::Measure(GuiMeasureChoice::Done));
        }
    }
}

fn draw_body(ui: &Ui, panel: &GuiMeasurePanel) -> Option<GuiMeasureChoice> {
    if panel.rows.is_empty() {
        ui.plain_text(if panel.on_model { MODEL_PROMPT } else { PROMPT });
    }
    for (index, row) in panel.rows.iter().enumerate() {
        if index > 0 && row.starts_with("Selection ") {
            ui.separator();
        }
        ui.plain_text(row);
    }
    ui.separator();
    let cleared = ui.push_button("Clear Selections");
    ui.same_line();
    let done = ui.push_button("Done");
    let clear = cleared.then_some(GuiMeasureChoice::ClearSelections);
    done.then_some(GuiMeasureChoice::Done).or(clear)
}
