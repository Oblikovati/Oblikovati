// SPDX-License-Identifier: GPL-2.0-only
//! Change the active sheet of a drawing, and delete a sheet (#4308).

use super::WireRequest;
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::{
    METHOD_DRAWING_REMOVE_SHEET, METHOD_DRAWING_SET_ACTIVE_SHEET, RemoveSheetArgs,
    SetActiveSheetArgs,
};
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_foundation::{DocumentKind, FeatureId};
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
            } => self.open_format_panel(*drawing, *sheet_index),
            Sheet::NewSheet { drawing, format } => self.new_sheet(*drawing, format.as_deref()),
            Sheet::EditView { drawing, view } => {
                self.require_active(*drawing)?;
                self.edit_drawing_view(view).map(|_| ())
            }
            Sheet::FinishCommand { drawing } => {
                self.require_active(*drawing)?;
                if !self.finish_dimensions()
                    && !self.finish_leader_points()
                    && !self.finish_sheet_points()
                {
                    self.commit_panel_tool(false);
                }
                Ok(())
            }
            other => self.run_view_action(other),
        }
    }

    /// The commands of the menu of a view.
    fn run_view_action(&mut self, action: &Sheet) -> Result<(), String> {
        match action {
            Sheet::ShowViewLabel {
                drawing,
                view,
                show,
            } => {
                self.require_active(*drawing)?;
                self.show_view_label(view, *show)
            }
            Sheet::RotateView {
                drawing,
                view,
                by_deg,
            } => {
                self.require_active(*drawing)?;
                self.rotate_view(view, *by_deg)
            }
            Sheet::AlignView {
                drawing,
                view,
                alignment,
            } => {
                self.require_active(*drawing)?;
                self.start_alignment(view, *alignment)
            }
            Sheet::BreakAlignment { drawing, view } => {
                self.require_active(*drawing)?;
                self.break_alignment(view)
            }
            Sheet::EditNote { drawing, note } => {
                self.require_active(*drawing)?;
                self.edit_sheet_text(note)
            }
            Sheet::EditLeaderArrow { drawing, note } => {
                self.require_active(*drawing)?;
                self.edit_leader_arrow(note)
            }
            Sheet::EditUnitAttributes { drawing, note } => {
                self.require_active(*drawing)?;
                self.edit_unit_attributes(note)
            }
            Sheet::DeleteNote { drawing, note } => {
                self.require_active(*drawing)?;
                self.delete_sheet_text(note)
            }
            Sheet::EditDimension { drawing, dimension } => {
                self.require_active(*drawing)?;
                self.edit_sheet_dimension(dimension)
            }
            Sheet::SetDimension {
                drawing,
                dimension,
                fields,
            } => {
                self.require_active(*drawing)?;
                self.set_dimension(dimension, fields)
            }
            Sheet::ChangeDimension {
                drawing,
                dimension,
                change,
            } => {
                self.require_active(*drawing)?;
                self.change_sheet_dimension(dimension, *change)
            }
            Sheet::ChooseForOrdinates {
                drawing,
                dimension,
                row,
            } => {
                self.require_active(*drawing)?;
                self.choose_for_ordinates(dimension, row)
            }
            Sheet::ChooseForDimension { drawing, row } => {
                self.require_active(*drawing)?;
                self.choose_for_dimension(row)
            }
            Sheet::ToggleDimensionEditor { drawing } => {
                self.require_active(*drawing)?;
                self.frame.places_dimension_only = !self.frame.places_dimension_only;
                Ok(())
            }
            Sheet::RemoveLastPoint { drawing } => {
                self.require_active(*drawing)?;
                self.remove_last_leader_point()
            }
            Sheet::TurnNote {
                drawing,
                note,
                clockwise,
            } => {
                self.require_active(*drawing)?;
                self.turn_sheet_text(note, *clockwise)
            }
            Sheet::SelectItem { drawing, .. }
            | Sheet::EditItem { drawing, .. }
            | Sheet::DeleteItem { drawing, .. }
            | Sheet::ShowCropLines { drawing, .. } => {
                self.require_active(*drawing)?;
                self.run_item_action(action)
            }
            Sheet::SelectTable { drawing, .. }
            | Sheet::EditTable { drawing, .. }
            | Sheet::UpdateTable { drawing, .. }
            | Sheet::TurnTable { drawing, .. } => {
                self.require_active(*drawing)?;
                self.run_table_action(action)
            }
            other => self.run_section_action(other),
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

    /// The user types the name of the format, thus a panel opens (#4434).
    fn open_format_panel(&mut self, drawing: u64, index: usize) -> Result<(), String> {
        let (name, _) = self.sheet_at(drawing, |_| Some(index))?;
        self.dismiss_all_domain_panels(true);
        let opened = self.workspace.create_sheet_format_in_repl(index as u64 + 1);
        let panel = opened.map_err(|cause| cause.to_string())?;
        self.shell.open_property_panel(panel);
        self.status_message = format!("Type the name of the format of sheet {name}");
        Ok(())
    }

    /// A new sheet has the paper of the active sheet, or that of a format (#4427).
    fn new_sheet(&mut self, drawing: u64, format: Option<&str>) -> Result<(), String> {
        self.require_active(drawing)?;
        let id = self.workspace.active_document_id();
        let id = id.ok_or("New Sheet: expected an open drawing")?;
        let made = self.workspace.new_drawing_sheet(id, format);
        let name = made.map_err(|cause| cause.to_string())?;
        self.dismiss_all_domain_panels(true);
        self.sync_display_from_workspace()?;
        self.status_message = format!("Added sheet {name}");
        Ok(())
    }

    /// The commands of the ribbon and the keyboard that change the sheet of the active drawing.
    pub(in crate::runtime) fn try_sheet_command(&mut self, command: &str) -> Result<bool, String> {
        const COMMANDS: [&str; 3] = [
            "Drawing.NewSheet",
            "Drawing.PreviousSheet",
            "Drawing.NextSheet",
        ];
        if !COMMANDS.contains(&command) {
            return Ok(false);
        }
        let active = self.workspace.active_document();
        let drawing = active.filter(|document| document.kind() == DocumentKind::Drawing);
        let drawing = drawing.map(|document| document.id().raw());
        let drawing = drawing.ok_or_else(|| format!("{command}: expected an open drawing"))?;
        let action = match command {
            "Drawing.NewSheet" => Sheet::NewSheet {
                drawing,
                format: None,
            },
            "Drawing.PreviousSheet" => Sheet::PreviousSheet { drawing },
            _ => Sheet::NextSheet { drawing },
        };
        self.run_sheet_action(&action).map(|()| true)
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
