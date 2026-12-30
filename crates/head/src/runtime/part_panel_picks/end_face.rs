// SPDX-License-Identifier: GPL-2.0-only
//! The Extrude panel must know if an end face is curved (#4432).
use crate::runtime::DesktopRuntime;
use oblikovati_command_core::PanelValue;
use oblikovati_workspace::DocumentFiles;

const COMMAND: &str = "Create.Extrude";
const CURVED: &str = "curved_end";
const FACE_FIELDS: [&str; 3] = ["from_face", "to_face", "to_face2"];

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Only a curved face has two sides where an extrusion can end, and the reference of a face
    /// does not tell its shape. The panel shows Alternate Solution for a curved face.
    pub(super) fn note_curved_end(&mut self, field: &str) -> Result<(), String> {
        let tool = self.workspace.repl().active_tool();
        let is_extrude = tool.is_some_and(|tool| tool.command_id() == COMMAND);
        if !is_extrude || !FACE_FIELDS.contains(&field) {
            return Ok(());
        }
        let is_curved = PanelValue::Toggle(self.has_curved_end());
        let edited = self.workspace.edit_active_tool_field(CURVED, is_curved);
        match edited.error.is_empty() {
            true => Ok(()),
            false => Err(edited.error),
        }
    }

    fn has_curved_end(&mut self) -> bool {
        let items: Vec<_> = FACE_FIELDS
            .iter()
            .flat_map(|field| self.selected_items(field))
            .collect();
        let Some(document) = self.workspace.active_document_id() else {
            return false;
        };
        let part = self.workspace.evaluate_part(document);
        part.is_ok_and(|part| items.iter().any(|item| part.is_curved_face(item)))
    }
}
