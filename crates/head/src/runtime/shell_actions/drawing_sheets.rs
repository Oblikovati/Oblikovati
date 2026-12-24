// SPDX-License-Identifier: GPL-2.0-only
//! Change the active sheet of a drawing, and delete a sheet (#4308).

use super::{WireRequest, unavailable};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::{
    METHOD_DRAWING_REMOVE_SHEET, METHOD_DRAWING_SET_ACTIVE_SHEET, RemoveSheetArgs,
    SetActiveSheetArgs,
};
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_foundation::FeatureId;
use oblikovati_gui::{DrawingPanelKind, GuiDrawingSheetAction as Sheet};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn run_sheet_action(&mut self, action: &Sheet) -> Result<(), String> {
        match action {
            Sheet::Activate {
                drawing,
                sheet_index,
            } => self.activate_sheet(*drawing, |_| Some(*sheet_index)),
            Sheet::PreviousSheet { drawing } => {
                self.activate_sheet(*drawing, |active| active.checked_sub(1))
            }
            Sheet::NextSheet { drawing } => {
                self.activate_sheet(*drawing, |active| active.checked_add(1))
            }
            Sheet::DeleteSheet {
                drawing,
                sheet_index,
            } => self.delete_sheet(*drawing, *sheet_index),
            Sheet::CopySheet {
                drawing,
                sheet_index,
            } => self.copy_sheet(*drawing, *sheet_index),
            Sheet::PasteSheet { drawing } => self.paste_sheet(*drawing),
            Sheet::EditSheet {
                drawing,
                sheet_index,
            } => self.edit_sheet(*drawing, *sheet_index),
            Sheet::CreateFormat {
                drawing,
                sheet_index,
            } => self.create_sheet_format(*drawing, *sheet_index),
            Sheet::EditView { drawing, view } => {
                self.require_active(*drawing)?;
                self.edit_drawing_view(view).map(|_| ())
            }
            // The sheet panel makes a new sheet; the API cannot change a break.
            other @ (Sheet::NewSheet { .. } | Sheet::EditBreak { .. }) => Err(unavailable(other)),
        }
    }

    fn delete_sheet(&mut self, drawing: u64, index: usize) -> Result<(), String> {
        let (name, _) = self.sheet_at(drawing, |_| Some(index))?;
        let args = RemoveSheetArgs { name };
        self.run_request(&WireRequest::new(METHOD_DRAWING_REMOVE_SHEET, &args)?)
    }

    /// The API has no copy of a sheet, thus the workspace does it (#4427).
    fn copy_sheet(&mut self, drawing: u64, index: usize) -> Result<(), String> {
        let (name, _) = self.sheet_at(drawing, |_| Some(index))?;
        let id = self.workspace.active_document_id();
        let id = id.ok_or("Copy sheet: expected an open drawing")?;
        let copied = self.workspace.copy_drawing_sheet(id, index);
        copied.map_err(|cause| cause.to_string())?;
        self.status_message = format!("Copied sheet {name}");
        Ok(())
    }

    fn edit_sheet(&mut self, drawing: u64, index: usize) -> Result<(), String> {
        let (name, _) = self.sheet_at(drawing, |_| Some(index))?;
        let target_id = FeatureId::new(index as u64 + 1).map_err(|cause| cause.to_string())?;
        self.open_drawing_panel(DrawingPanelKind::Sheet, ToolLaunchMode::Edit { target_id });
        self.status_message = format!("Editing sheet {name}");
        Ok(())
    }

    fn create_sheet_format(&mut self, drawing: u64, index: usize) -> Result<(), String> {
        self.require_active(drawing)?;
        let id = self.workspace.active_document_id();
        let id = id.ok_or("Create sheet format: expected an open drawing")?;
        let made = self.workspace.create_sheet_format(id, index);
        let name = made.map_err(|cause| cause.to_string())?;
        self.status_message = format!("Created sheet format {name}");
        Ok(())
    }

    fn paste_sheet(&mut self, drawing: u64) -> Result<(), String> {
        self.require_active(drawing)?;
        let id = self.workspace.active_document_id();
        let id = id.ok_or("Paste sheet: expected an open drawing")?;
        let pasted = self.workspace.paste_drawing_sheet(id);
        let name = pasted.map_err(|cause| cause.to_string())?;
        self.sync_display_from_workspace()?;
        self.status_message = format!("Pasted sheet {name}");
        Ok(())
    }

    fn activate_sheet(
        &mut self,
        drawing: u64,
        choose: impl Fn(usize) -> Option<usize>,
    ) -> Result<(), String> {
        let (name, active) = self.sheet_at(drawing, choose)?;
        if active {
            return Ok(());
        }
        let args = SetActiveSheetArgs { name };
        self.run_request(&WireRequest::new(METHOD_DRAWING_SET_ACTIVE_SHEET, &args)?)
    }

    /// The name of the sheet that `choose` gives for the active index, and if it is active.
    fn sheet_at(
        &mut self,
        drawing: u64,
        choose: impl Fn(usize) -> Option<usize>,
    ) -> Result<(String, bool), String> {
        self.require_active(drawing)?;
        self.refresh_document_projection();
        let document = self.frame.projection.drawing();
        let document = document.ok_or("Drawing sheet: expected an open drawing")?;
        let index = choose(document.active_sheet());
        let sheet = index.and_then(|index| document.sheets().get(index));
        let sheet = sheet.ok_or_else(|| {
            let count = document.sheets().len();
            format!("Drawing sheet {index:?}: expected one of {count} sheets")
        })?;
        Ok((sheet.name.clone(), index == Some(document.active_sheet())))
    }
}
