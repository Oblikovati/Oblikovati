// SPDX-License-Identifier: GPL-2.0-only
//! What the menu at the right mouse button offers for a selected face or edge of a part (#4429,
//! #4432).

use super::{DesktopRuntime, model_selection::ClickMode};
use oblikovati_command_core::ModelItem;
use oblikovati_gui::{GuiPickCueChoice, GuiShellAction, GuiViewportMenuRow as Row};
use oblikovati_workspace::DocumentFiles;

/// Select the faces that continue the selected ones without a corner.
const SELECT_TANGENCIES: &str = "Select.Tangencies";
/// Open the list of the items at the place of the selected face.
const SELECT_OTHER: &str = "Select.Other";

/// A face replaces the commands that have no use for it: Fillet needs an edge, and Revolve needs a
/// profile. A command that the user put into the menu stays.
pub(super) fn face_sector_row(command: &str) -> Option<Row> {
    match command {
        "Modify.Fillet" => Some(tangencies_row()),
        "Create.Revolve" => Some(select_other_row()),
        _ => None,
    }
}

fn tangencies_row() -> Row {
    let action = GuiShellAction::RunCommand(SELECT_TANGENCIES.into());
    Row::new("Select Tangencies", action)
}

fn select_other_row() -> Row {
    // The rules of the menus permit the action of the cue only in a sketch.
    let action = GuiShellAction::RunCommand(SELECT_OTHER.into());
    Row::new("Select Other...", action)
}

fn face_rows() -> Vec<Row> {
    let own = [
        Row::new("New Sketch", GuiShellAction::Command("Sketch.Start2D")),
        select_other_row(),
        tangencies_row(),
        Row::new("Properties", GuiShellAction::OpenIProperties),
        Row::new("Export Face As...", GuiShellAction::Command("File.Export")),
    ];
    own.into_iter().chain(view_rows()).collect()
}

/// The view commands that can use a face or an edge.
fn view_rows() -> Vec<Row> {
    vec![
        Row::new("Look At", GuiShellAction::LookAtSelection),
        Row::new("Home View", GuiShellAction::RunCommand("View.Home".into())),
    ]
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The rows for the selected item, after the rows that the user configured.
    pub(super) fn selected_item_rows(&self) -> Vec<Row> {
        if self.has_selected_face() {
            return face_rows();
        }
        match self.selected_model_items() {
            [only] if only.starts_with("edge:") => view_rows(),
            _ => Vec::new(),
        }
    }

    /// Do Select Tangencies or Select Other; false for each other command.
    pub(super) fn try_select_tangencies(&mut self, command: &str) -> Result<bool, String> {
        match command {
            SELECT_TANGENCIES => self.select_tangencies()?,
            SELECT_OTHER => self.use_sketch_pick_cue(GuiPickCueChoice::ShowList(true))?,
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn select_tangencies(&mut self) -> Result<(), String> {
        let items = self.selected_model_items().iter();
        let is_face = |item: &&String| ModelItem::of(item).is_own_face();
        let faces: Vec<String> = items.filter(is_face).cloned().collect();
        if faces.is_empty() {
            return Err("Select Tangencies: select a face first".into());
        }
        for face in self.tangent_faces(&faces)? {
            if !self.selected_model_items().contains(&face) {
                self.model_selection().click(face, ClickMode::Toggle);
            }
        }
        self.report_model_selection();
        Ok(())
    }

    /// A flat face continues only into flat faces, and a curved face also into the flat ones.
    fn tangent_faces(&mut self, faces: &[String]) -> Result<Vec<String>, String> {
        let same = self.workspace.face_chain(faces);
        let mut found = same.map_err(|cause| cause.to_string())?;
        let all = self.workspace.face_chain_shell(faces);
        found.extend(all.map_err(|cause| cause.to_string())?);
        Ok(found)
    }
}
