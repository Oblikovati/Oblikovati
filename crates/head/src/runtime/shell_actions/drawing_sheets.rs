// SPDX-License-Identifier: GPL-2.0-only
//! Change the active sheet of a drawing, and delete a sheet (#4308).

use super::{WireRequest, unavailable};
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
            Sheet::PreviousSheet { drawing } => self.activate_sheet(*drawing, |a| a.checked_sub(1)),
            Sheet::NextSheet { drawing } => self.activate_sheet(*drawing, |a| a.checked_add(1)),
            Sheet::PasteSheet { drawing } => self.paste_sheet(*drawing),
            Sheet::NewSheet { drawing, format } => self.new_sheet(*drawing, format.as_deref()),
            Sheet::EditView { drawing, view } => self.edit_sheet_view(*drawing, view),
            Sheet::FinishCommand { drawing } => self.finish_active_sheet_command(*drawing),
            other => self.run_sheet_index_action(other),
        }
    }

    fn run_sheet_index_action(&mut self, action: &Sheet) -> Result<(), String> {
        match action {
            Sheet::Activate {
                drawing,
                sheet_index,
            } => self.activate_sheet(*drawing, |_| Some(*sheet_index)),
            Sheet::DeleteSheet {
                drawing,
                sheet_index,
            } => self.delete_sheet(*drawing, *sheet_index),
            Sheet::CopySheet {
                drawing,
                sheet_index,
            } => self.copy_sheet(*drawing, *sheet_index),
            other => self.run_sheet_edit_action(other),
        }
    }

    fn run_sheet_edit_action(&mut self, action: &Sheet) -> Result<(), String> {
        match action {
            Sheet::EditSheet {
                drawing,
                sheet_index,
            } => self.edit_sheet(*drawing, *sheet_index),
            Sheet::CreateFormat {
                drawing,
                sheet_index,
            } => self.open_format_panel(*drawing, *sheet_index),
            other => self.run_view_action(other),
        }
    }

    fn edit_sheet_view(&mut self, drawing: u64, view: &str) -> Result<(), String> {
        self.require_active(drawing)?;
        self.edit_drawing_view(view).map(|_| ())
    }

    fn finish_active_sheet_command(&mut self, drawing: u64) -> Result<(), String> {
        self.require_active(drawing)?;
        if !self.finish_dimensions() && !self.finish_leader_points() && !self.finish_sheet_points()
        {
            self.commit_panel_tool(false);
        }
        Ok(())
    }

    /// The commands of the menu of a view.
    fn run_view_action(&mut self, action: &Sheet) -> Result<(), String> {
        let (Sheet::ShowViewLabel { drawing, .. }
        | Sheet::RotateView { drawing, .. }
        | Sheet::AlignView { drawing, .. }
        | Sheet::BreakAlignment { drawing, .. }) = action
        else {
            return self.run_text_action(action);
        };
        self.require_active(*drawing)?;
        match action {
            Sheet::ShowViewLabel { view, show, .. } => self.show_view_label(view, *show),
            Sheet::RotateView { view, by_deg, .. } => self.rotate_view(view, *by_deg),
            Sheet::AlignView {
                view, alignment, ..
            } => self.start_alignment(view, *alignment),
            Sheet::BreakAlignment { view, .. } => self.break_alignment(view),
            _ => Err(unavailable(action)),
        }
    }

    /// The commands of the menu of a note and of a leader text.
    fn run_text_action(&mut self, action: &Sheet) -> Result<(), String> {
        let Some(drawing) = text_action_drawing(action) else {
            return self.run_dimension_action(action);
        };
        self.require_active(drawing)?;
        match action {
            Sheet::EditNote { note, .. } => self.edit_sheet_text(note),
            Sheet::EditLeaderArrow { note, .. } => self.edit_leader_arrow(note),
            Sheet::EditUnitAttributes { note, .. } => self.edit_unit_attributes(note),
            Sheet::DeleteNote { note, .. } => self.delete_sheet_text(note),
            Sheet::TurnNote {
                note, clockwise, ..
            } => self.turn_sheet_text(note, *clockwise),
            Sheet::RemoveLastPoint { .. } => self.remove_last_leader_point(),
            _ => Err(unavailable(action)),
        }
    }

    /// The commands of the menu of a dimension.
    fn run_dimension_action(&mut self, action: &Sheet) -> Result<(), String> {
        let (Sheet::EditDimension { drawing, dimension }
        | Sheet::SetDimension {
            drawing, dimension, ..
        }
        | Sheet::ChangeDimension {
            drawing, dimension, ..
        }) = action
        else {
            return self.run_dimension_choice(action);
        };
        self.require_active(*drawing)?;
        match action {
            Sheet::SetDimension { fields, .. } => self.set_dimension(dimension, fields),
            Sheet::ChangeDimension { change, .. } => {
                self.change_sheet_dimension(dimension, *change)
            }
            _ => self.edit_sheet_dimension(dimension),
        }
    }

    /// The options of a set of ordinates, and those of the next dimension.
    fn run_dimension_choice(&mut self, action: &Sheet) -> Result<(), String> {
        let (Sheet::ChooseForOrdinates { drawing, .. }
        | Sheet::ChooseForDimension { drawing, .. }
        | Sheet::ToggleDimensionEditor { drawing }) = action
        else {
            return self.run_placed_item_action(action);
        };
        self.require_active(*drawing)?;
        match action {
            Sheet::ChooseForOrdinates { dimension, row, .. } => {
                self.choose_for_ordinates(dimension, row)
            }
            Sheet::ChooseForDimension { row, .. } => self.choose_for_dimension(row),
            _ => {
                self.frame.places_dimension_only = !self.frame.places_dimension_only;
                Ok(())
            }
        }
    }

    /// The commands of the changes of a view, of the tables, and of the sections.
    fn run_placed_item_action(&mut self, action: &Sheet) -> Result<(), String> {
        match action {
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
        let drawing = self
            .workspace
            .active_document()
            .filter(|d| d.kind() == DocumentKind::Drawing)
            .map(|d| d.id().raw())
            .ok_or_else(|| format!("{command}: expected an open drawing"))?;
        self.run_sheet_action(&sheet_command_action(command, drawing))
            .map(|()| true)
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

fn sheet_command_action(command: &str, drawing: u64) -> Sheet {
    match command {
        "Drawing.NewSheet" => Sheet::NewSheet {
            drawing,
            format: None,
        },
        "Drawing.PreviousSheet" => Sheet::PreviousSheet { drawing },
        _ => Sheet::NextSheet { drawing },
    }
}

fn text_action_drawing(action: &Sheet) -> Option<u64> {
    match action {
        Sheet::EditNote { drawing, .. }
        | Sheet::EditLeaderArrow { drawing, .. }
        | Sheet::EditUnitAttributes { drawing, .. }
        | Sheet::DeleteNote { drawing, .. }
        | Sheet::TurnNote { drawing, .. }
        | Sheet::RemoveLastPoint { drawing } => Some(*drawing),
        _ => None,
    }
}
