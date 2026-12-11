// SPDX-License-Identifier: GPL-2.0-only
//! Desktop owner commands for creating, editing, and deleting drawing Overlay views.
use crate::runtime::gui_dto_bridge::FromGui;
use oblikovati_gui::{
    GuiDrawingOverlayAction, GuiDrawingOverlayCreateRequest, GuiDrawingOverlayDeleteRequest,
    GuiDrawingOverlayEditRequest,
};
use oblikovati_model::drawing::{DrawingOverlayEdit, DrawingOverlaySpec};

impl_desktop_owner! {
    pub(crate) fn drawing_overlay_action(
        &mut self,
        action: &GuiDrawingOverlayAction,
    ) -> Result<bool, String> {
        match action {
            GuiDrawingOverlayAction::Create(request) => self.create_drawing_overlay(request),
            GuiDrawingOverlayAction::Edit(request) => self.edit_drawing_overlay(request),
            GuiDrawingOverlayAction::Delete(request) => self.delete_drawing_overlay(request),
        }
    }

    fn create_drawing_overlay(
        &mut self,
        request: &GuiDrawingOverlayCreateRequest,
    ) -> Result<bool, String> {
        self.require_editable_drawing(request.drawing)?;
        let spec = DrawingOverlaySpec {
            name: request.name.clone(),
            model_state: request.model_state.clone(),
            design_view: request.design_view.clone(),
            tangent_edges: request.tangent_edges,
            foreshortened: request.foreshortened,
            user_work_features: request.user_work_features,
            show_label: request.show_label,
            label_format: request.label_format.clone(),
            style: request.style,
            layer: request.layer.from_gui(),
        };
        self.run_active_drawing_command(request.drawing, "Overlay View", |drawing, active| {
            drawing
                .add_view_overlay(active, &request.parent_view, spec.clone())
                .map(|_| ())
                .map_err(|cause| cause.to_string())
        })
    }

    fn edit_drawing_overlay(
        &mut self,
        request: &GuiDrawingOverlayEditRequest,
    ) -> Result<bool, String> {
        self.require_editable_drawing(request.drawing)?;
        let edit = DrawingOverlayEdit {
            name: Some(request.name.clone()),
            model_state: Some(request.model_state.clone()),
            design_view: Some(request.design_view.clone()),
            tangent_edges: Some(request.tangent_edges),
            foreshortened: Some(request.foreshortened),
            user_work_features: Some(request.user_work_features),
            show_label: Some(request.show_label),
            label_format: Some(request.label_format.clone()),
            style: Some(request.style),
            layer: Some(request.layer.from_gui()),
        };
        self.files
            .commands(request.drawing)
            .map_err(|cause| cause.to_string())?
            .run("Edit Overlay View", |snapshot, _| {
                let drawing = snapshot
                    .drawing
                    .as_mut()
                    .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                let active = drawing.active_sheet();
                drawing
                    .edit_view_overlay(
                        active,
                        &request.parent_view,
                        &request.overlay_name,
                        edit.clone(),
                    )
                    .map(|_| ())
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }

    fn delete_drawing_overlay(
        &mut self,
        request: &GuiDrawingOverlayDeleteRequest,
    ) -> Result<bool, String> {
        self.require_editable_drawing(request.drawing)?;
        self.files
            .commands(request.drawing)
            .map_err(|cause| cause.to_string())?
            .run("Delete Overlay View", |snapshot, _| {
                let drawing = snapshot
                    .drawing
                    .as_mut()
                    .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                let active = drawing.active_sheet();
                drawing
                    .remove_view_overlay(active, &request.parent_view, &request.overlay_name)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }
}
