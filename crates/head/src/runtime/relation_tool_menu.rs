// SPDX-License-Identifier: GPL-2.0-only
//! The menu of the right mouse button while a relation command of a 2D sketch runs (#4430).

use super::{DesktopRuntime, find_in_browser::FIND_IN_BROWSER, marking_menu::OpenMenu};
use oblikovati_api::types::SKETCH_ENVIRONMENT;
use oblikovati_gui::{GuiShellAction, GuiViewportMenuRow};
use oblikovati_workspace::DocumentFiles;

/// The commands of the group Create Constraint, in the order of the ribbon.
const RELATIONS: [&str; 12] = [
    "Sketch.Coincident",
    "Sketch.Collinear",
    "Sketch.Concentric",
    "Sketch.Fix",
    "Sketch.Parallel",
    "Sketch.Perpendicular",
    "Sketch.Horizontal",
    "Sketch.Vertical",
    "Sketch.Tangent",
    "Sketch.Smooth",
    "Sketch.Symmetric",
    "Sketch.Equal",
];

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The relation command that has the mouse.
    fn active_relation(&self) -> Option<&'static str> {
        let tool = self.active_sketch_tool()?;
        RELATIONS.into_iter().find(|command| *command == tool)
    }

    /// Open the menu of the active relation command; false when another command has the mouse.
    pub(super) fn open_relation_menu(&mut self, position: [i32; 2]) -> bool {
        if self.active_relation().is_none() || self.pixel_is_over_ui(position) {
            return false;
        }
        self.frame.viewport_menu.show(OpenMenu::Relation, None);
        true
    }

    /// Restart drops the picks, because it starts the same command again. Only a picked item has a
    /// row to find.
    pub(super) fn relation_tool_rows(&self) -> Vec<GuiViewportMenuRow> {
        let Some(active) = self.active_relation() else {
            return Vec::new();
        };
        let relations = RELATIONS.map(|command| GuiViewportMenuRow {
            checked: command == active,
            ..self.command_row(SKETCH_ENVIRONMENT, command)
        });
        let restart = GuiShellAction::RunCommand(active.into());
        let show = GuiShellAction::SetSketchConstraintMarks(true);
        let rows = [
            GuiViewportMenuRow::new("Restart", restart),
            GuiViewportMenuRow::new("Show Constraints", show),
            GuiViewportMenuRow::group("Create Constraint", relations.to_vec()),
        ];
        rows.into_iter().chain(self.find_row()).collect()
    }

    fn find_row(&self) -> Option<GuiViewportMenuRow> {
        let find = GuiShellAction::RunCommand(FIND_IN_BROWSER.into());
        let has_pick = !self.sketch_picks("").is_empty();
        has_pick.then(|| GuiViewportMenuRow::new("Find In Browser", find))
    }
}
