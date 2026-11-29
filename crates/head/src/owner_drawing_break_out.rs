// SPDX-License-Identifier: GPL-2.0-only
//! Desktop owner commands and projection post-processing for drawing Break Out operations.
use super::*;
use oblikovati_drawing::build_break_out_boundaries;
use oblikovati_gui::{
    GuiDrawingBreakOutAction, GuiDrawingBreakOutBoundary, GuiDrawingBreakOutCreateRequest,
    GuiDrawingBreakOutDeleteRequest, GuiDrawingBreakOutEditRequest, GuiDrawingProjection,
};
use oblikovati_model::drawing::{
    DrawingBaseViewDefinition, DrawingBreakOutEdit, DrawingBreakOutSpec,
};

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(crate) fn drawing_break_out_action(
        &mut self,
        action: &GuiDrawingBreakOutAction,
    ) -> Result<bool, String> {
        match action {
            GuiDrawingBreakOutAction::Create(request) => self.create_drawing_break_out(request),
            GuiDrawingBreakOutAction::Edit(request) => self.edit_drawing_break_out(request),
            GuiDrawingBreakOutAction::Delete(request) => self.delete_drawing_break_out(request),
        }
    }

    fn create_drawing_break_out(
        &mut self,
        request: &GuiDrawingBreakOutCreateRequest,
    ) -> Result<bool, String> {
        self.require_editable_drawing(request.drawing)?;
        let spec = DrawingBreakOutSpec {
            name: String::new(),
            boundary: request.boundary.clone(),
            source_sketch: request.source_sketch.clone(),
            depth_mode: request.depth_mode,
            depth_mm: request.depth_mm,
            depth_point_mm: request.depth_point_mm,
            target_part: request.target_part.clone(),
            section_all_parts: request.section_all_parts,
            components_within_section_cut: request.components_within_section_cut,
        };
        self.files
            .commands(request.drawing)
            .map_err(|cause| cause.to_string())?
            .run("Break Out", |snapshot, _| {
                let drawing = snapshot
                    .drawing
                    .as_mut()
                    .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                let active = drawing.active_sheet();
                drawing
                    .add_view_break_out(active, &request.view_name, spec.clone())
                    .map(|_| ())
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }

    fn edit_drawing_break_out(
        &mut self,
        request: &GuiDrawingBreakOutEditRequest,
    ) -> Result<bool, String> {
        self.require_editable_drawing(request.drawing)?;
        let edit = DrawingBreakOutEdit {
            depth_mode: Some(request.depth_mode),
            depth_mm: Some(request.depth_mm),
            depth_point_mm: Some(request.depth_point_mm),
            target_part: Some(request.target_part.clone()),
            section_all_parts: Some(request.section_all_parts),
            components_within_section_cut: Some(request.components_within_section_cut),
        };
        self.files
            .commands(request.drawing)
            .map_err(|cause| cause.to_string())?
            .run("Edit Break Out", |snapshot, _| {
                let drawing = snapshot
                    .drawing
                    .as_mut()
                    .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                let active = drawing.active_sheet();
                drawing
                    .edit_view_break_out(
                        active,
                        &request.view_name,
                        &request.break_out_name,
                        edit.clone(),
                    )
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }

    fn delete_drawing_break_out(
        &mut self,
        request: &GuiDrawingBreakOutDeleteRequest,
    ) -> Result<bool, String> {
        self.require_editable_drawing(request.drawing)?;
        self.files
            .commands(request.drawing)
            .map_err(|cause| cause.to_string())?
            .run("Delete Break Out", |snapshot, _| {
                let drawing = snapshot
                    .drawing
                    .as_mut()
                    .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                let active = drawing.active_sheet();
                drawing
                    .remove_view_break_out(active, &request.view_name, &request.break_out_name)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }
}

/// Emit sheet-space closed polylines for all authored Break Out operations on `definition`.
pub(crate) fn append_break_out_boundaries(
    output: &mut GuiDrawingProjection,
    definition: &DrawingBaseViewDefinition,
) {
    if definition.break_outs.is_empty() {
        return;
    }
    let boundaries = build_break_out_boundaries(
        [definition.center_x_mm, definition.center_y_mm],
        &definition.break_outs,
    );
    output
        .break_out_boundaries
        .extend(boundaries.into_iter().map(|b| GuiDrawingBreakOutBoundary {
            view_name: definition.name.clone(),
            break_out_name: b.break_out_name,
            polyline: b.polyline,
        }));
}
