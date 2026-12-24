// SPDX-License-Identifier: GPL-2.0-only

//! The menus of the sketch dimensions: what the active Dimension tool measures, the switch
//! between a driving and a driven dimension, and the selection priority (#4439).

use super::{
    DesktopRuntime, marking_menu::OpenMenu, prompt_modals::constraint_dialog_kind_for_error,
};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{
    GuiConstraintDialogKind, GuiDimensionAction, GuiShellAction, GuiSketchSelectionPriority,
    GuiViewportMenuRow,
};
use oblikovati_workspace::DocumentFiles;

const SKETCH_DIMENSION: &str = "Sketch.Dimension";
/// The command that opens the menu of the selection priority.
const PRIORITY_COMMAND: &str = "Sketch.SelectionPriority";
const PRIORITIES: [(&str, GuiSketchSelectionPriority); 2] = [
    ("Sketch Priority", GuiSketchSelectionPriority::Sketch),
    (
        "Annotation Priority",
        GuiSketchSelectionPriority::Annotation,
    ),
];

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn dimension_action(&mut self, action: &GuiDimensionAction) -> Result<(), String> {
        match action {
            GuiDimensionAction::Start => {
                self.start_sketch_relation(SKETCH_DIMENSION);
                Ok(())
            }
            GuiDimensionAction::SetMeasure(measure) => self.set_dimension_measure(measure),
            GuiDimensionAction::ToggleSelectedDriven => self.toggle_driven_dimensions(),
            GuiDimensionAction::SetSelectionPriority(priority) => {
                self.frame.marks.priority = *priority;
                Ok(())
            }
        }
    }

    pub(super) fn dimension_tool_is_active(&self) -> bool {
        self.active_sketch_tool().as_deref() == Some(SKETCH_DIMENSION)
    }

    /// Open the menu of the measures; false when the tool has nothing to choose now.
    pub(super) fn open_measure_menu(&mut self, position: [i32; 2]) -> bool {
        if self.workspace.dimension_measures().is_empty() || self.pixel_is_over_ui(position) {
            return false;
        }
        self.frame.viewport_menu.show(OpenMenu::Measure, None);
        true
    }

    pub(super) fn measure_rows(&self) -> Vec<GuiViewportMenuRow> {
        let measures = self.workspace.dimension_measures().into_iter();
        let row = |(measure, chosen): (&str, bool)| {
            checked_row(
                measure,
                chosen,
                GuiDimensionAction::SetMeasure(measure.into()),
            )
        };
        measures.map(row).collect()
    }

    fn set_dimension_measure(&mut self, measure: &str) -> Result<(), String> {
        let value = PanelValue::Choice(measure.to_owned());
        let step = self.workspace.edit_active_tool_field("measure", value);
        if !step.error.is_empty() {
            return Err(step.error);
        }
        self.frame.scene_dirty = true;
        self.show_sketch_tool_panel();
        Ok(())
    }

    /// The row for the selected dimensions; `None` when no dimension is selected.
    pub(super) fn driven_row(&self) -> Option<GuiViewportMenuRow> {
        let selected = self.workspace.selected_sketch_dimensions();
        let driven = selected.iter().all(|(_, driven)| *driven);
        let action = GuiDimensionAction::ToggleSelectedDriven;
        (!selected.is_empty()).then(|| checked_row("Driven Dimension", driven, action))
    }

    fn toggle_driven_dimensions(&mut self) -> Result<(), String> {
        let driven = self.workspace.toggle_driven_dimensions().map_err(|cause| {
            let reason = cause.to_string();
            let kind = constraint_dialog_kind_for_error(&reason);
            if kind == Some(GuiConstraintDialogKind::OverConstrained) {
                self.open_constraint_dialog(GuiConstraintDialogKind::DimensionStaysDriven);
            }
            reason
        })?;
        self.sync_display_from_workspace()?;
        let state = if driven { "driven" } else { "driving" };
        self.status_message = format!("The selected dimension is {state}");
        Ok(())
    }

    /// Open the menu of the selection priority at the cursor; false for each other command.
    pub(super) fn try_open_priority_menu(&mut self, command: &str) -> Result<bool, String> {
        if command != PRIORITY_COMMAND {
            return Ok(false);
        }
        if !self.marks_take_the_mouse() {
            return Err(format!(
                "{PRIORITY_COMMAND}: expected an open sketch without an active tool"
            ));
        }
        self.frame.viewport_menu.show(OpenMenu::Priority, None);
        Ok(true)
    }

    pub(super) fn priority_rows(&self) -> Vec<GuiViewportMenuRow> {
        let current = self.frame.marks.priority;
        let row = |(label, priority)| {
            let action = GuiDimensionAction::SetSelectionPriority(priority);
            checked_row(label, priority == current, action)
        };
        PRIORITIES.map(row).to_vec()
    }

    /// True when an entity at `position` gets the click in place of a dimension label there.
    pub(super) fn entity_has_priority(&mut self, position: [i32; 2]) -> bool {
        if self.frame.marks.priority == GuiSketchSelectionPriority::Annotation
            || !self.marks_take_the_mouse()
            || !self.marks_at(position).iter().any(|mark| mark.dimension)
        {
            return false;
        }
        let place = self.sketch_position(position);
        place
            .is_ok_and(|(point, radius)| self.workspace.sketch_entity_near(point, radius).is_some())
    }
}

fn checked_row(label: &str, checked: bool, action: GuiDimensionAction) -> GuiViewportMenuRow {
    GuiViewportMenuRow {
        label: label.into(),
        checked,
        enabled: true,
        action: GuiShellAction::Dimension(action),
    }
}
