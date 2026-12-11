// SPDX-License-Identifier: GPL-2.0-only
//! Desktop owner commands for drawing general dimensions and local dimension styles.
use crate::runtime::gui_dto_bridge::FromGui;
use oblikovati_gui::GuiDrawingDimensionAction;

impl_desktop_owner! {
    pub fn drawing_dimension_action(
        &mut self,
        action: &GuiDrawingDimensionAction,
    ) -> Result<bool, String> {
        match action {
            GuiDrawingDimensionAction::Create { drawing, dimension } => {
                let dim = (**dimension).clone().from_gui();
                self.edit_active_drawing_sheet(*drawing, "General Dimension", |doc, active| {
                    doc.add_drawing_dimension(active, dim)
                        .map(|_| ())
                        .map_err(|cause| cause.to_string())
                })
            }
            GuiDrawingDimensionAction::CreateBatch {
                drawing,
                dimensions,
            } => {
                let batch = dimensions.clone().from_gui();
                self.edit_active_drawing_sheet(*drawing, "Baseline Dimension", |doc, active| {
                    for mut dim in batch {
                        dim.name = doc.next_dimension_name(active);
                        doc.add_drawing_dimension(active, dim)
                            .map_err(|cause| cause.to_string())?;
                    }
                    Ok(())
                })
            }
            GuiDrawingDimensionAction::Update { drawing, dimension } => {
                let dim = (**dimension).clone().from_gui();
                self.edit_active_drawing_sheet(*drawing, "Edit Dimension", |doc, active| {
                    doc.update_drawing_dimension(active, dim)
                        .map_err(|cause| cause.to_string())
                })
            }
            GuiDrawingDimensionAction::UpdateBatch {
                drawing,
                label,
                dimensions,
            } => {
                let batch = dimensions.clone().from_gui();
                self.edit_active_drawing_sheet(*drawing, label, |doc, active| {
                    doc.update_drawing_dimensions(active, batch)
                        .map_err(|cause| cause.to_string())
                })
            }
            GuiDrawingDimensionAction::Delete { drawing, name } => {
                let target = name.clone();
                self.edit_active_drawing_sheet(*drawing, "Delete Dimension", |doc, active| {
                    doc.delete_drawing_dimension(active, &target)
                        .map(|_| ())
                        .map_err(|cause| cause.to_string())
                })
            }
            GuiDrawingDimensionAction::CreateOrdinateBatch {
                drawing,
                origin,
                dimensions,
            } => {
                let origin = (**origin).clone().from_gui();
                let batch = dimensions.clone().from_gui();
                self.edit_active_drawing_sheet(*drawing, "Ordinate Dimension", |doc, active| {
                    let origin_name = doc
                        .add_ordinate_origin(active, origin)
                        .map_err(|cause| cause.to_string())?;
                    for mut dim in batch {
                        dim.name = doc.next_ordinate_dimension_name(active);
                        dim.origin_name = origin_name.clone();
                        doc.add_ordinate_dimension(active, dim)
                            .map_err(|cause| cause.to_string())?;
                    }
                    Ok(())
                })
            }
            GuiDrawingDimensionAction::CreateOrdinateSet {
                drawing,
                origin,
                dimensions,
            } => {
                let maybe_origin = origin.as_deref().cloned().from_gui();
                let batch = dimensions.clone().from_gui();
                self.edit_active_drawing_sheet(*drawing, "Ordinate Dimension Set", |doc, active| {
                    let new_origin_name = match maybe_origin {
                        Some(orig) => Some(
                            doc.add_ordinate_origin(active, orig)
                                .map_err(|cause| cause.to_string())?,
                        ),
                        None => None,
                    };
                    let set_id = doc.next_ordinate_set_id(active);
                    for mut dim in batch {
                        dim.name = doc.next_ordinate_dimension_name(active);
                        if let Some(ref orig_name) = new_origin_name {
                            dim.origin_name = orig_name.clone();
                        }
                        dim.ordinate_set_id = Some(set_id.clone());
                        doc.add_ordinate_dimension(active, dim)
                            .map_err(|cause| cause.to_string())?;
                    }
                    Ok(())
                })
            }
            GuiDrawingDimensionAction::CreateOrdinate { drawing, dimension } => {
                let dim = (**dimension).clone().from_gui();
                self.edit_active_drawing_sheet(*drawing, "Ordinate Dimension", |doc, active| {
                    doc.add_ordinate_dimension(active, dim)
                        .map(|_| ())
                        .map_err(|cause| cause.to_string())
                })
            }
            GuiDrawingDimensionAction::UpdateOrdinate { drawing, dimension } => {
                let dim = (**dimension).clone().from_gui();
                self.edit_active_drawing_sheet(
                    *drawing,
                    "Edit Ordinate Dimension",
                    |doc, active| {
                        doc.update_ordinate_dimension(active, dim)
                            .map_err(|cause| cause.to_string())
                    },
                )
            }
            GuiDrawingDimensionAction::UpdateOrdinateBatch {
                drawing,
                label,
                dimensions,
            } => {
                let batch = dimensions.clone().from_gui();
                self.edit_active_drawing_sheet(*drawing, label, |doc, active| {
                    doc.update_ordinate_dimensions(active, batch)
                        .map_err(|cause| cause.to_string())
                })
            }
            GuiDrawingDimensionAction::DeleteOrdinate { drawing, name } => {
                let target = name.clone();
                self.edit_active_drawing_sheet(
                    *drawing,
                    "Delete Ordinate Dimension",
                    |doc, active| {
                        doc.delete_ordinate_dimension(active, &target)
                            .map(|_| ())
                            .map_err(|cause| cause.to_string())
                    },
                )
            }
            GuiDrawingDimensionAction::SetOrdinateOriginVisibility {
                drawing,
                origin_name,
                visible,
            } => {
                let target = origin_name.clone();
                let vis = *visible;
                self.edit_active_drawing_sheet(
                    *drawing,
                    "Hide Origin Indicator",
                    |doc, active| {
                        doc.set_ordinate_origin_visibility(active, &target, vis)
                            .map_err(|cause| cause.to_string())
                    },
                )
            }
            GuiDrawingDimensionAction::SaveStyle { drawing, style } => {
                let style = (**style).clone().from_gui();
                self.edit_active_drawing_sheet(*drawing, "Edit Dimension Style", |doc, _| {
                    doc.save_dimension_style(style)
                        .map_err(|cause| cause.to_string())
                })
            }
            GuiDrawingDimensionAction::CopyStyle {
                drawing,
                source_name,
                new_name,
                add_to_standard,
            } => {
                let src = source_name.clone();
                let dst = new_name.clone();
                let add = *add_to_standard;
                self.edit_active_drawing_sheet(*drawing, "Copy Dimension Style", |doc, _| {
                    doc.copy_dimension_style(&src, &dst, add)
                        .map(|_| ())
                        .map_err(|cause| cause.to_string())
                })
            }
            GuiDrawingDimensionAction::CreateLeaderText {
                drawing,
                leader_text,
            } => {
                let def = (**leader_text).clone().from_gui();
                self.edit_active_drawing_sheet(*drawing, "Leader Text", |doc, active| {
                    doc.add_leader_text(active, def)
                        .map(|_| ())
                        .map_err(|cause| cause.to_string())
                })
            }
            GuiDrawingDimensionAction::UpdateLeaderText {
                drawing,
                leader_text,
            } => {
                let def = (**leader_text).clone().from_gui();
                self.edit_active_drawing_sheet(*drawing, "Edit Leader Text", |doc, active| {
                    doc.update_leader_text(active, def)
                        .map_err(|cause| cause.to_string())
                })
            }
            GuiDrawingDimensionAction::DeleteLeaderText { drawing, name } => {
                let target = name.clone();
                self.edit_active_drawing_sheet(*drawing, "Delete Leader Text", |doc, active| {
                    doc.delete_leader_text(active, &target)
                        .map(|_| ())
                        .map_err(|cause| cause.to_string())
                })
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
