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
            GuiDrawingDimensionAction::CreateOrdinateBatch {
                drawing,
                origin,
                dimensions,
            } => {
                self.require_editable_drawing(*drawing)?;
                let origin = (**origin).clone();
                let batch = dimensions.clone();
                self.files
                    .commands(*drawing)
                    .map_err(|cause| cause.to_string())?
                    .run("Ordinate Dimension", |snapshot, _| {
                        let doc = snapshot
                            .drawing
                            .as_mut()
                            .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                        let active = doc.active_sheet();
                        let origin_name = doc
                            .add_ordinate_origin(active, origin.clone())
                            .map_err(|cause| cause.to_string())?;
                        for mut dim in batch.clone() {
                            dim.name = doc.next_ordinate_dimension_name(active);
                            dim.origin_name = origin_name.clone();
                            doc.add_ordinate_dimension(active, dim)
                                .map_err(|cause| cause.to_string())?;
                        }
                        Ok::<(), String>(())
                    })
                    .map_err(|cause| cause.to_string())?;
                Ok(true)
            }
            GuiDrawingDimensionAction::CreateOrdinateSet {
                drawing,
                origin,
                dimensions,
            } => {
                self.require_editable_drawing(*drawing)?;
                let maybe_origin = origin.as_deref().cloned();
                let batch = dimensions.clone();
                self.files
                    .commands(*drawing)
                    .map_err(|cause| cause.to_string())?
                    .run("Ordinate Dimension Set", |snapshot, _| {
                        let doc = snapshot
                            .drawing
                            .as_mut()
                            .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                        let active = doc.active_sheet();
                        let new_origin_name = match maybe_origin.clone() {
                            Some(orig) => Some(
                                doc.add_ordinate_origin(active, orig)
                                    .map_err(|cause| cause.to_string())?,
                            ),
                            None => None,
                        };
                        let set_id = doc.next_ordinate_set_id(active);
                        for mut dim in batch.clone() {
                            dim.name = doc.next_ordinate_dimension_name(active);
                            if let Some(ref orig_name) = new_origin_name {
                                dim.origin_name = orig_name.clone();
                            }
                            dim.ordinate_set_id = Some(set_id.clone());
                            doc.add_ordinate_dimension(active, dim)
                                .map_err(|cause| cause.to_string())?;
                        }
                        Ok::<(), String>(())
                    })
                    .map_err(|cause| cause.to_string())?;
                Ok(true)
            }
            GuiDrawingDimensionAction::CreateOrdinate { drawing, dimension } => {
                self.require_editable_drawing(*drawing)?;
                let dim = (**dimension).clone();
                self.files
                    .commands(*drawing)
                    .map_err(|cause| cause.to_string())?
                    .run("Ordinate Dimension", |snapshot, _| {
                        let doc = snapshot
                            .drawing
                            .as_mut()
                            .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                        let active = doc.active_sheet();
                        doc.add_ordinate_dimension(active, dim.clone())
                            .map(|_| ())
                            .map_err(|cause| cause.to_string())
                    })
                    .map_err(|cause| cause.to_string())?;
                Ok(true)
            }
            GuiDrawingDimensionAction::UpdateOrdinate { drawing, dimension } => {
                self.require_editable_drawing(*drawing)?;
                let dim = (**dimension).clone();
                self.files
                    .commands(*drawing)
                    .map_err(|cause| cause.to_string())?
                    .run("Edit Ordinate Dimension", |snapshot, _| {
                        let doc = snapshot
                            .drawing
                            .as_mut()
                            .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                        let active = doc.active_sheet();
                        doc.update_ordinate_dimension(active, dim.clone())
                            .map_err(|cause| cause.to_string())
                    })
                    .map_err(|cause| cause.to_string())?;
                Ok(true)
            }
            GuiDrawingDimensionAction::UpdateOrdinateBatch {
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
                        doc.update_ordinate_dimensions(active, batch.clone())
                            .map_err(|cause| cause.to_string())
                    })
                    .map_err(|cause| cause.to_string())?;
                Ok(true)
            }
            GuiDrawingDimensionAction::DeleteOrdinate { drawing, name } => {
                self.require_editable_drawing(*drawing)?;
                let target = name.clone();
                self.files
                    .commands(*drawing)
                    .map_err(|cause| cause.to_string())?
                    .run("Delete Ordinate Dimension", |snapshot, _| {
                        let doc = snapshot
                            .drawing
                            .as_mut()
                            .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                        let active = doc.active_sheet();
                        doc.delete_ordinate_dimension(active, &target)
                            .map(|_| ())
                            .map_err(|cause| cause.to_string())
                    })
                    .map_err(|cause| cause.to_string())?;
                Ok(true)
            }
            GuiDrawingDimensionAction::SetOrdinateOriginVisibility {
                drawing,
                origin_name,
                visible,
            } => {
                self.require_editable_drawing(*drawing)?;
                let target = origin_name.clone();
                let vis = *visible;
                self.files
                    .commands(*drawing)
                    .map_err(|cause| cause.to_string())?
                    .run("Hide Origin Indicator", |snapshot, _| {
                        let doc = snapshot
                            .drawing
                            .as_mut()
                            .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                        let active = doc.active_sheet();
                        doc.set_ordinate_origin_visibility(active, &target, vis)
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
            GuiDrawingDimensionAction::CreateLeaderText {
                drawing,
                leader_text,
            } => {
                self.require_editable_drawing(*drawing)?;
                let def = (**leader_text).clone();
                self.files
                    .commands(*drawing)
                    .map_err(|cause| cause.to_string())?
                    .run("Leader Text", |snapshot, _| {
                        let doc = snapshot
                            .drawing
                            .as_mut()
                            .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                        let active = doc.active_sheet();
                        doc.add_leader_text(active, def.clone())
                            .map(|_| ())
                            .map_err(|cause| cause.to_string())
                    })
                    .map_err(|cause| cause.to_string())?;
                Ok(true)
            }
            GuiDrawingDimensionAction::UpdateLeaderText {
                drawing,
                leader_text,
            } => {
                self.require_editable_drawing(*drawing)?;
                let def = (**leader_text).clone();
                self.files
                    .commands(*drawing)
                    .map_err(|cause| cause.to_string())?
                    .run("Edit Leader Text", |snapshot, _| {
                        let doc = snapshot
                            .drawing
                            .as_mut()
                            .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                        let active = doc.active_sheet();
                        doc.update_leader_text(active, def.clone())
                            .map_err(|cause| cause.to_string())
                    })
                    .map_err(|cause| cause.to_string())?;
                Ok(true)
            }
            GuiDrawingDimensionAction::DeleteLeaderText { drawing, name } => {
                self.require_editable_drawing(*drawing)?;
                let target = name.clone();
                self.files
                    .commands(*drawing)
                    .map_err(|cause| cause.to_string())?
                    .run("Delete Leader Text", |snapshot, _| {
                        let doc = snapshot
                            .drawing
                            .as_mut()
                            .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                        let active = doc.active_sheet();
                        doc.delete_leader_text(active, &target)
                            .map(|_| ())
                            .map_err(|cause| cause.to_string())
                    })
                    .map_err(|cause| cause.to_string())?;
                Ok(true)
            }
            GuiDrawingDimensionAction::CreateGeneralTable { .. }
            | GuiDrawingDimensionAction::UpdateGeneralTable { .. }
            | GuiDrawingDimensionAction::UpdateGeneralTablesFromCsv { .. }
            | GuiDrawingDimensionAction::DeleteGeneralTable { .. } => {
                self.drawing_general_table_action(action)
            }
            GuiDrawingDimensionAction::CreateTextNote { .. }
            | GuiDrawingDimensionAction::UpdateTextNote { .. }
            | GuiDrawingDimensionAction::DeleteTextNote { .. } => {
                self.drawing_text_note_action(action)
            }
        }
    }
}
