// SPDX-License-Identifier: GPL-2.0-only
//! Desktop owner transactions for drawing general tables.
use super::*;
use oblikovati_gui::GuiDrawingDimensionAction;

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(crate) fn drawing_general_table_action(
        &mut self,
        action: &GuiDrawingDimensionAction,
    ) -> Result<bool, String> {
        match action {
            GuiDrawingDimensionAction::CreateGeneralTable { drawing, table } => {
                self.require_editable_drawing(*drawing)?;
                let def = (**table).clone();
                self.files
                    .commands(*drawing)
                    .map_err(|cause| cause.to_string())?
                    .run("General Table", |snapshot, _| {
                        let doc = snapshot
                            .drawing
                            .as_mut()
                            .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                        let active = doc.active_sheet();
                        doc.add_general_table(active, def.clone())
                            .map(|_| ())
                            .map_err(|cause| cause.to_string())
                    })
                    .map_err(|cause| cause.to_string())?;
                Ok(true)
            }
            GuiDrawingDimensionAction::UpdateGeneralTable { drawing, table } => {
                self.require_editable_drawing(*drawing)?;
                let def = (**table).clone();
                self.files
                    .commands(*drawing)
                    .map_err(|cause| cause.to_string())?
                    .run("Edit General Table", |snapshot, _| {
                        let doc = snapshot
                            .drawing
                            .as_mut()
                            .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                        let active = doc.active_sheet();
                        doc.update_general_table(active, def.clone())
                            .map_err(|cause| cause.to_string())
                    })
                    .map_err(|cause| cause.to_string())?;
                Ok(true)
            }
            GuiDrawingDimensionAction::UpdateGeneralTablesFromCsv {
                drawing,
                csv_path,
                content,
            } => {
                self.require_editable_drawing(*drawing)?;
                let path = csv_path.clone();
                let data = content.clone();
                self.files
                    .commands(*drawing)
                    .map_err(|cause| cause.to_string())?
                    .run("Update Table", |snapshot, _| {
                        let doc = snapshot
                            .drawing
                            .as_mut()
                            .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                        let active = doc.active_sheet();
                        doc.update_general_tables_for_csv(active, &path, &data)
                            .map(|_| ())
                            .map_err(|cause| cause.to_string())
                    })
                    .map_err(|cause| cause.to_string())?;
                Ok(true)
            }
            GuiDrawingDimensionAction::DeleteGeneralTable { drawing, name } => {
                self.require_editable_drawing(*drawing)?;
                let target = name.clone();
                self.files
                    .commands(*drawing)
                    .map_err(|cause| cause.to_string())?
                    .run("Delete General Table", |snapshot, _| {
                        let doc = snapshot
                            .drawing
                            .as_mut()
                            .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                        let active = doc.active_sheet();
                        doc.delete_general_table(active, &target)
                            .map(|_| ())
                            .map_err(|cause| cause.to_string())
                    })
                    .map_err(|cause| cause.to_string())?;
                Ok(true)
            }
            _ => Ok(false),
        }
    }
}
