// SPDX-License-Identifier: GPL-2.0-only
//! Polygon in the window (#4430): the settings for its next use, and the two messages for a number
//! of sides that no polygon can have.

use super::DesktopRuntime;
use oblikovati_gui::{GuiConstraintDialogKind, GuiSheetNotice};
use oblikovati_workspace::DocumentFiles;

pub(super) const POLYGON: &str = "Sketch.Polygon";
const SIDES: &str = "sides";
/// The switch between a size point at a corner and one in the middle of a side.
pub(super) const POLYGON_MODE: &str = "circumscribed";
const OUT_OF_RANGE: &str = "The expression evaluates out of the expected range.";

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn polygon_is_active(&self) -> bool {
        self.active_sketch_tool().as_deref() == Some(POLYGON)
    }

    /// The next polygon starts with the sides and the mode of this one. A wrong number of sides is
    /// not kept.
    pub(super) fn keep_polygon_settings(&mut self) {
        // Each edit of a tool panel comes here, thus Chamfer, Equation Curve, and Offset
        // also keep their settings here.
        self.keep_offset_switches();
        self.keep_chamfer_settings();
        self.keep_equation_settings();
        if self.polygon_is_active() && self.workspace.polygon_refusal().is_none() {
            self.frame.sketch_input.polygon = self.kept_sizes();
        }
    }

    pub(super) fn restore_polygon_settings(&mut self, command: &str) {
        self.restore_offset_switches(command);
        if command != POLYGON {
            return;
        }
        for (field, value) in self.frame.sketch_input.polygon.clone() {
            self.workspace.edit_active_tool_field(&field, value);
        }
        self.show_sketch_tool_panel();
    }

    /// The size point cannot make a polygon with a wrong number of sides: tell the range and then
    /// the failure, and start again at the center. False when the click can go to the tool.
    pub(super) fn refuses_polygon(&mut self, command: &str) -> bool {
        let has_center = command == POLYGON && !self.sketch_picks("points").is_empty();
        let Some(refusal) = self.workspace.polygon_refusal().filter(|_| has_center) else {
            return false;
        };
        self.restart_sketch_tool(command, Some(self.kept_sizes()));
        self.show_sketch_tool_panel();
        self.frame.sketch_input.failed_polygon = Some(match refusal.is_gt() {
            true => GuiConstraintDialogKind::TooManyPolygonSides,
            false => GuiConstraintDialogKind::TooFewPolygonSides,
        });
        self.frame.sheet_notice = Some(GuiSheetNotice {
            title: "Polygon",
            text: OUT_OF_RANGE.into(),
            answer: "OK",
        });
        true
    }

    /// After the message about the range, tell that there is no polygon.
    pub(super) fn show_failed_polygon(&mut self) {
        if let Some(kind) = self.frame.sketch_input.failed_polygon.take() {
            self.open_constraint_dialog(kind);
        }
    }

    /// The user types a new number of sides without a click on the field.
    pub(super) fn select_refused_sides(&mut self) {
        if self.workspace.polygon_refusal().is_some() {
            self.shell.property_panel_mut().focus_field(SIDES);
        }
    }

    /// Remove the center that Polygon has. False when another tool is active.
    pub(super) fn restarts_polygon(&mut self) -> bool {
        if !self.polygon_is_active() {
            return false;
        }
        self.frame.sketch_input.typing = Default::default();
        self.frame.scene_dirty = true;
        self.restart_sketch_tool(POLYGON, Some(self.kept_sizes()));
        self.show_sketch_tool_panel();
        true
    }
}
