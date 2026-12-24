// SPDX-License-Identifier: GPL-2.0-only
//! The panel of the Measure command: the report on the picked items (#4430).

use crate::accessible_controls::AccessibleControls;
use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::{GuiCommandState, GuiShellAction};
use imgui::{Condition, Ui, WindowFlags};

const TITLE: &str = "Measure";
const PROMPT: &str = "Select a point or a curve.";
/// Space between the panel and the corner of the view.
const MARGIN: f32 = 12.0;

/// What Measure reports now.
///
/// # Example
/// ```
/// let panel = oblikovati_gui::GuiMeasurePanel {
///     rows: vec!["Selection 1: Curve".into(), "Length 8.000 mm".into()],
/// };
/// assert_eq!(panel.rows[1], "Length 8.000 mm");
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiMeasurePanel {
    /// The lines of the report; empty before the first pick.
    pub rows: Vec<String>,
}

/// What the user does with the panel; example: `GuiMeasureChoice::Done` ends the command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiMeasureChoice {
    ClearSelections,
    Done,
}

pub(crate) fn draw(
    ui: &Ui,
    commands: &GuiCommandState,
    area: WorkspaceArea,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(panel) = &commands.measure_panel else {
        return;
    };
    ui.window(TITLE)
        .position(
            [area.left + MARGIN, area.top + MARGIN],
            Condition::Appearing,
        )
        .flags(WindowFlags::ALWAYS_AUTO_RESIZE | WindowFlags::NO_SAVED_SETTINGS)
        .build(|| {
            crate::accessibility::record_dialog(ui, TITLE);
            actions.extend(draw_body(ui, panel).map(GuiShellAction::Measure));
        });
}

fn draw_body(ui: &Ui, panel: &GuiMeasurePanel) -> Option<GuiMeasureChoice> {
    if panel.rows.is_empty() {
        ui.plain_text(PROMPT);
    }
    for (index, row) in panel.rows.iter().enumerate() {
        if index > 0 && row.starts_with("Selection ") {
            ui.separator();
        }
        ui.plain_text(row);
    }
    ui.separator();
    let button = |label| {
        let pressed = ui.button(label);
        crate::accessibility::record_button(ui, label, true);
        pressed
    };
    let cleared = button("Clear Selections");
    ui.same_line();
    let done = button("Done");
    let clear = cleared.then_some(GuiMeasureChoice::ClearSelections);
    done.then_some(GuiMeasureChoice::Done).or(clear)
}
