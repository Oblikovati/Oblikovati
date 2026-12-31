// SPDX-License-Identifier: GPL-2.0-only
//! Fillet and Chamfer in the window (#4430): the method and the values for the next chamfer, the
//! message for a value that no chamfer can have, and OK without a pick.

use super::{DesktopRuntime, sketch_pick_cue::PickedItem};
use oblikovati_gui::GuiSheetNotice;
use oblikovati_workspace::DocumentFiles;

pub(super) const CHAMFER: &str = "Sketch.Chamfer";
const FILLET: &str = "Sketch.Fillet";
/// The choice between one distance, two distances, and a distance with an angle.
pub(super) const CHAMFER_METHOD: &str = "method";
/// The switch for the dimensions of a new chamfer.
pub(super) const CHAMFER_DIMENSIONS: &str = "create_dimensions";
const OUT_OF_RANGE: &str = "The expression evaluates out of the expected range.";

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn chamfer_is_active(&self) -> bool {
        self.active_sketch_tool().as_deref() == Some(CHAMFER)
    }

    /// The next chamfer starts with the method and the values of this one, also after Escape. The
    /// values of the other methods stay too. A wrong value is not kept.
    pub(super) fn keep_chamfer_settings(&mut self) {
        if self.chamfer_is_active() && self.workspace.refused_sketch_tool_field().is_none() {
            let shown = self.kept_sizes();
            self.frame.sketch_input.chamfer.extend(shown);
        }
    }

    /// The method comes last, because a value of another method selects that method.
    pub(super) fn restore_chamfer_settings(&mut self, command: &str) {
        if command != CHAMFER {
            return;
        }
        let kept = self.frame.sketch_input.chamfer.clone().into_iter();
        let (method, values): (Vec<_>, Vec<_>) = kept.partition(|(id, _)| id == CHAMFER_METHOD);
        for (field, value) in values.into_iter().chain(method) {
            self.workspace.edit_active_tool_field(&field, value);
        }
        self.show_sketch_tool_panel();
    }

    /// The last edge cannot make a chamfer with a wrong value: tell the range, and start again at
    /// the first edge. False when the click can go to the tool.
    pub(super) fn refuses_chamfer(&mut self, command: &str) -> bool {
        let is_last = command == CHAMFER && !self.sketch_picks("entities").is_empty();
        if !is_last || self.workspace.refused_sketch_tool_field().is_none() {
            return false;
        }
        self.restart_sketch_tool(command, Some(self.kept_sizes()));
        self.show_sketch_tool_panel();
        self.frame.sheet_notice = Some(GuiSheetNotice {
            title: "Chamfer",
            text: OUT_OF_RANGE.into(),
            answer: "OK",
        });
        true
    }

    /// The user types a new value without a click on the field.
    pub(super) fn select_refused_chamfer_value(&mut self) {
        if !self.chamfer_is_active() {
            return;
        }
        if let Some(field) = self.workspace.refused_sketch_tool_field() {
            self.shell.property_panel_mut().focus_field(field);
        }
    }

    /// True after the last edge of a chamfer: the tool waits for the next first edge.
    pub(super) fn chamfer_is_complete(&self) -> bool {
        self.chamfer_is_active() && self.sketch_picks("entities").is_empty()
    }

    /// The edge that completed the chamfer. The tool has no pick then, but the cue of the click
    /// stays (chamfer-08).
    pub(super) fn chamfered_candidate(&self, items: &[(PickedItem, String)]) -> Option<usize> {
        let is_entity = |(item, _): &(PickedItem, String)| matches!(item, PickedItem::Entity(_));
        let first = items.iter().position(is_entity);
        first.filter(|_| self.chamfer_is_complete())
    }

    /// Escape first closes the list of candidates, and Chamfer goes on.
    pub(super) fn closes_chamfer_list(&mut self) -> bool {
        self.chamfer_is_active() && self.close_sketch_pick_list()
    }

    /// OK without a pick only closes Fillet and Chamfer, because each corner is complete at its
    /// last pick. False when the tool has a pick, or is another one.
    pub(super) fn closes_corner_tool(&mut self, command: &str) -> bool {
        if !matches!(command, FILLET | CHAMFER) || !self.sketch_picks("").is_empty() {
            return false;
        }
        drop(self.workspace.escape_command_line());
        self.frame.scene_dirty = true;
        self.show_sketch_tool_panel();
        true
    }
}
