// SPDX-License-Identifier: GPL-2.0-only
//! What the window does for Place Tool: a picked point gives its place, and the last target ends
//! the tool (#4405).

use crate::runtime::DesktopRuntime;
use oblikovati_command_core::PanelValue;
use oblikovati_workspace::DocumentFiles;

const COMMAND: &str = "Surface.PlaceTool";
const FROM: &str = "from";
const TO: &str = "to";

impl<F: DocumentFiles> DesktopRuntime<F> {
    fn places_an_object(&self) -> bool {
        let tool = self.workspace.repl().active_tool();
        tool.is_some_and(|tool| tool.command_id() == COMMAND)
    }

    /// The places of the picked points. The move has no link to a point, and its panel shows the
    /// coordinates. The items of other fields stay.
    pub(in crate::runtime) fn places_of(
        &mut self,
        field: &str,
        items: Vec<String>,
    ) -> Result<Vec<String>, String> {
        if ![FROM, TO].contains(&field) || !self.places_an_object() {
            return Ok(items);
        }
        let place = |item: String| {
            let outline = self.outline_of(&item)?;
            let [[x, y, z], _] = *outline.first().ok_or(format!("{item}: expected a point"))?;
            Ok(format!("{x},{y},{z}"))
        };
        items.into_iter().map(place).collect()
    }

    /// Next and Reset change the points that the clicks give, thus the field of these points becomes
    /// active. False for another button or another tool.
    pub(in crate::runtime) fn press_placement_step(&mut self, button: &str) -> bool {
        let field = match button {
            "next" => TO,
            "reset" => FROM,
            _ => return false,
        };
        if !self.places_an_object() {
            return false;
        }
        let pressed = PanelValue::Toggle(true);
        let edited = self.workspace.edit_active_tool_field(button, pressed);
        self.show_tool_panel();
        let panel = self.shell.property_panel_mut();
        panel.set_active_selector(Some(field.into()));
        self.status_message = edited.error;
        true
    }

    /// Move the object when each From point has its To point. A refused place stays open.
    pub(super) fn finish_placement(&mut self, field: &str) {
        if field != TO || !self.places_an_object() {
            return;
        }
        let count = self.selected_items(TO).len();
        let tool = self.workspace.repl().active_tool();
        let is_valid = tool.is_some_and(|tool| tool.panel_spec().is_valid());
        if is_valid && count == self.selected_items(FROM).len() {
            self.commit_panel_tool(false);
        }
    }
}

#[cfg(test)]
#[path = "place_tool_tests.rs"]
mod tests;
