// SPDX-License-Identifier: GPL-2.0-only
//! Desktop owner transactions for drawing general tables.
use crate::runtime::gui_dto_bridge::FromGui;
use oblikovati_gui::GuiDrawingDimensionAction;

impl_desktop_owner! {
    pub(crate) fn drawing_general_table_action(
        &mut self,
        action: &GuiDrawingDimensionAction,
    ) -> Result<bool, String> {
        match action {
            GuiDrawingDimensionAction::CreateGeneralTable { drawing, table } => {
                let def = (**table).clone().from_gui();
                self.run_active_drawing_command(*drawing, "General Table", |doc, active| {
                    doc.add_general_table(active, def.clone())
                        .map(|_| ())
                        .map_err(|cause| cause.to_string())
                })
            }
            GuiDrawingDimensionAction::UpdateGeneralTable { drawing, table } => {
                let def = (**table).clone().from_gui();
                self.run_active_drawing_command(*drawing, "Edit General Table", |doc, active| {
                    doc.update_general_table(active, def.clone())
                        .map_err(|cause| cause.to_string())
                })
            }
            GuiDrawingDimensionAction::UpdateGeneralTablesFromCsv {
                drawing,
                csv_path,
                content,
            } => {
                let path = csv_path.clone();
                let data = content.clone();
                self.run_active_drawing_command(*drawing, "Update Table", |doc, active| {
                    doc.update_general_tables_for_csv(active, &path, &data)
                        .map(|_| ())
                        .map_err(|cause| cause.to_string())
                })
            }
            GuiDrawingDimensionAction::DeleteGeneralTable { drawing, name } => {
                let target = name.clone();
                self.run_active_drawing_command(*drawing, "Delete General Table", |doc, active| {
                    doc.delete_general_table(active, &target)
                        .map(|_| ())
                        .map_err(|cause| cause.to_string())
                })
            }
            _ => Ok(false),
        }
    }
}
