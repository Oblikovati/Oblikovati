// SPDX-License-Identifier: GPL-2.0-only
//! Desktop owner commands for drawing general dimensions and local dimension styles.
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
    pub(crate) fn drawing_dimension_action(
        &mut self,
        action: &GuiDrawingDimensionAction,
    ) -> Result<bool, String> {
        match action {
            GuiDrawingDimensionAction::Create { drawing, dimension } => {
                self.require_editable_drawing(*drawing)?;
                let dim = (**dimension).clone();
                self.files
                    .commands(*drawing)
                    .map_err(|cause| cause.to_string())?
                    .run("General Dimension", |snapshot, _| {
                        let doc = snapshot
                            .drawing
                            .as_mut()
                            .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                        let active = doc.active_sheet();
                        doc.add_drawing_dimension(active, dim.clone())
                            .map(|_| ())
                            .map_err(|cause| cause.to_string())
                    })
                    .map_err(|cause| cause.to_string())?;
                Ok(true)
            }
            GuiDrawingDimensionAction::CreateBatch {
                drawing,
                dimensions,
            } => {
                self.require_editable_drawing(*drawing)?;
                let batch = dimensions.clone();
                self.files
                    .commands(*drawing)
                    .map_err(|cause| cause.to_string())?
                    .run("Baseline Dimension", |snapshot, _| {
                        let doc = snapshot
                            .drawing
                            .as_mut()
                            .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                        let active = doc.active_sheet();
                        for mut dim in batch.clone() {
                            dim.name = doc.next_dimension_name(active);
                            doc.add_drawing_dimension(active, dim)
                                .map_err(|cause| cause.to_string())?;
                        }
                        Ok::<(), String>(())
                    })
                    .map_err(|cause| cause.to_string())?;
                Ok(true)
            }
            GuiDrawingDimensionAction::Update { drawing, dimension } => {
                self.require_editable_drawing(*drawing)?;
                let dim = (**dimension).clone();
                self.files
                    .commands(*drawing)
                    .map_err(|cause| cause.to_string())?
                    .run("Edit Dimension", |snapshot, _| {
                        let doc = snapshot
                            .drawing
                            .as_mut()
                            .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                        let active = doc.active_sheet();
                        doc.update_drawing_dimension(active, dim.clone())
                            .map_err(|cause| cause.to_string())
                    })
                    .map_err(|cause| cause.to_string())?;
                Ok(true)
            }
            GuiDrawingDimensionAction::UpdateBatch {
                drawing,
                label,
                dimensions,
            } => {
                self.require_editable_drawing(*drawing)?;
                let batch = dimensions.clone();
                self.files
                    .commands(*drawing)
                    .map_err(|cause| cause.to_string())?
                    .run(label, |snapshot, _| {
                        let doc = snapshot
                            .drawing
                            .as_mut()
                            .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                        let active = doc.active_sheet();
                        doc.update_drawing_dimensions(active, batch.clone())
                            .map_err(|cause| cause.to_string())
                    })
                    .map_err(|cause| cause.to_string())?;
                Ok(true)
            }
            GuiDrawingDimensionAction::Delete { drawing, name } => {
                self.require_editable_drawing(*drawing)?;
                let target = name.clone();
                self.files
                    .commands(*drawing)
                    .map_err(|cause| cause.to_string())?
                    .run("Delete Dimension", |snapshot, _| {
                        let doc = snapshot
                            .drawing
                            .as_mut()
                            .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                        let active = doc.active_sheet();
                        doc.delete_drawing_dimension(active, &target)
                            .map(|_| ())
                            .map_err(|cause| cause.to_string())
                    })
                    .map_err(|cause| cause.to_string())?;
                Ok(true)
            }
            GuiDrawingDimensionAction::SaveStyle { drawing, style } => {
                self.require_editable_drawing(*drawing)?;
                let style = (**style).clone();
                self.files
                    .commands(*drawing)
                    .map_err(|cause| cause.to_string())?
                    .run("Edit Dimension Style", |snapshot, _| {
                        let doc = snapshot
                            .drawing
                            .as_mut()
                            .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                        doc.save_dimension_style(style.clone())
                            .map_err(|cause| cause.to_string())
                    })
                    .map_err(|cause| cause.to_string())?;
                Ok(true)
            }
            GuiDrawingDimensionAction::CopyStyle {
                drawing,
                source_name,
                new_name,
                add_to_standard,
            } => {
                self.require_editable_drawing(*drawing)?;
                let src = source_name.clone();
                let dst = new_name.clone();
                let add = *add_to_standard;
                self.files
                    .commands(*drawing)
                    .map_err(|cause| cause.to_string())?
                    .run("Copy Dimension Style", |snapshot, _| {
                        let doc = snapshot
                            .drawing
                            .as_mut()
                            .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                        doc.copy_dimension_style(&src, &dst, add)
                            .map(|_| ())
                            .map_err(|cause| cause.to_string())
                    })
                    .map_err(|cause| cause.to_string())?;
                Ok(true)
            }
        }
    }
}
