// SPDX-License-Identifier: GPL-2.0-only
//! Desktop owner transactions for drawing sheet management commands.
use super::*;
use oblikovati_gui::GuiDrawingSheetAction;
use oblikovati_model::drawing::DrawingSheetEdit;

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(crate) fn drawing_sheet_action(
        &mut self,
        action: &GuiDrawingSheetAction,
    ) -> Result<bool, String> {
        match action {
            GuiDrawingSheetAction::NewSheet { drawing } => {
                self.require_editable_drawing(*drawing)?;
                self.files
                    .commands(*drawing)
                    .map_err(|cause| cause.to_string())?
                    .run("New Sheet", |snapshot, _| {
                        let doc = snapshot
                            .drawing
                            .as_mut()
                            .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                        doc.add_sheet_like_active()
                            .map(|_| ())
                            .map_err(|cause| cause.to_string())
                    })
                    .map_err(|cause| cause.to_string())?;
                Ok(true)
            }
            GuiDrawingSheetAction::Activate {
                drawing,
                sheet_index,
            } => {
                self.require_editable_drawing(*drawing)?;
                let target = *sheet_index;
                self.files
                    .commands(*drawing)
                    .map_err(|cause| cause.to_string())?
                    .run("Activate Sheet", |snapshot, _| {
                        let doc = snapshot
                            .drawing
                            .as_mut()
                            .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                        doc.set_active_sheet(target)
                            .map_err(|cause| cause.to_string())
                    })
                    .map_err(|cause| cause.to_string())?;
                Ok(true)
            }
            GuiDrawingSheetAction::PreviousSheet { drawing } => {
                self.require_editable_drawing(*drawing)?;
                self.files
                    .commands(*drawing)
                    .map_err(|cause| cause.to_string())?
                    .run("Previous Sheet", |snapshot, _| {
                        let doc = snapshot
                            .drawing
                            .as_mut()
                            .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                        doc.activate_previous_sheet();
                        Ok::<(), String>(())
                    })
                    .map_err(|cause| cause.to_string())?;
                Ok(true)
            }
            GuiDrawingSheetAction::NextSheet { drawing } => {
                self.require_editable_drawing(*drawing)?;
                self.files
                    .commands(*drawing)
                    .map_err(|cause| cause.to_string())?
                    .run("Next Sheet", |snapshot, _| {
                        let doc = snapshot
                            .drawing
                            .as_mut()
                            .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                        doc.activate_next_sheet();
                        Ok::<(), String>(())
                    })
                    .map_err(|cause| cause.to_string())?;
                Ok(true)
            }
            GuiDrawingSheetAction::EditSheet(request) => {
                self.require_editable_drawing(request.drawing)?;
                let sheet_index = request.sheet_index;
                let edit = DrawingSheetEdit {
                    name: request.name.clone(),
                    size: request.size,
                    size_preset: request.size_preset.clone(),
                    orientation: request.orientation,
                    width_mm: request.width_mm,
                    height_mm: request.height_mm,
                    revision: request.revision.clone(),
                    title_block_at: request.title_block_at,
                    exclude_from_count: request.exclude_from_count,
                    exclude_from_printing: request.exclude_from_printing,
                };
                self.files
                    .commands(request.drawing)
                    .map_err(|cause| cause.to_string())?
                    .run("Edit Sheet", |snapshot, _| {
                        let doc = snapshot
                            .drawing
                            .as_mut()
                            .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                        doc.edit_sheet(sheet_index, edit.clone())
                            .map_err(|cause| cause.to_string())
                    })
                    .map_err(|cause| cause.to_string())?;
                Ok(true)
            }
            GuiDrawingSheetAction::DeleteSheet {
                drawing,
                sheet_index,
            } => {
                self.require_editable_drawing(*drawing)?;
                let target = *sheet_index;
                self.files
                    .commands(*drawing)
                    .map_err(|cause| cause.to_string())?
                    .run("Delete Sheet", |snapshot, _| {
                        let doc = snapshot
                            .drawing
                            .as_mut()
                            .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                        let name = doc
                            .sheets()
                            .get(target)
                            .map(|sheet| sheet.name.clone())
                            .ok_or_else(|| format!("sheet index {target}: out of range"))?;
                        doc.remove_sheet(&name).map_err(|cause| cause.to_string())
                    })
                    .map_err(|cause| cause.to_string())?;
                Ok(true)
            }
            GuiDrawingSheetAction::PasteSheet { drawing, source } => {
                self.require_editable_drawing(*drawing)?;
                let copied = (**source).clone();
                self.files
                    .commands(*drawing)
                    .map_err(|cause| cause.to_string())?
                    .run("Paste Sheet", |snapshot, _| {
                        let doc = snapshot
                            .drawing
                            .as_mut()
                            .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                        doc.paste_sheet_copy(&copied)
                            .map(|_| ())
                            .map_err(|cause| cause.to_string())
                    })
                    .map_err(|cause| cause.to_string())?;
                Ok(true)
            }
            GuiDrawingSheetAction::CreateSheetFormat {
                drawing,
                sheet_index,
                name,
                ..
            } => {
                self.require_editable_drawing(*drawing)?;
                let target = *sheet_index;
                let format_name = name.clone();
                self.files
                    .commands(*drawing)
                    .map_err(|cause| cause.to_string())?
                    .run("Create Sheet Format", |snapshot, _| {
                        let doc = snapshot
                            .drawing
                            .as_mut()
                            .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                        doc.create_sheet_format_from_sheet(target, &format_name)
                            .map_err(|cause| cause.to_string())
                    })
                    .map_err(|cause| cause.to_string())?;
                Ok(true)
            }
        }
    }
}
