// SPDX-License-Identifier: GPL-2.0-only
//! Desktop owner commands and projection post-processing for drawing Slice operations.
use super::*;
use oblikovati_drawing::build_slice_lines;
use oblikovati_gui::{
    GuiDrawingProjection, GuiDrawingSliceAction, GuiDrawingSliceCreateRequest,
    GuiDrawingSliceDeleteRequest, GuiDrawingSliceEditRequest, GuiDrawingSliceLine,
};
use oblikovati_model::drawing::{DrawingBaseViewDefinition, DrawingSliceEdit, DrawingSliceSpec};

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(crate) fn drawing_slice_action(
        &mut self,
        action: &GuiDrawingSliceAction,
    ) -> Result<bool, String> {
        match action {
            GuiDrawingSliceAction::Create(request) => self.create_drawing_slice(request),
            GuiDrawingSliceAction::Edit(request) => self.edit_drawing_slice(request),
            GuiDrawingSliceAction::Delete(request) => self.delete_drawing_slice(request),
        }
    }

    fn create_drawing_slice(
        &mut self,
        request: &GuiDrawingSliceCreateRequest,
    ) -> Result<bool, String> {
        self.require_editable_drawing(request.drawing)?;
        let spec = DrawingSliceSpec {
            name: String::new(),
            source_view: request.source_view.clone(),
            source_sketch: request.source_sketch.clone(),
            slice_line_mm: request.slice_line_mm,
            slice_whole_part: request.slice_whole_part,
        };
        self.files
            .commands(request.drawing)
            .map_err(|cause| cause.to_string())?
            .run("Slice", |snapshot, _| {
                let drawing = snapshot
                    .drawing
                    .as_mut()
                    .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                let active = drawing.active_sheet();
                drawing
                    .add_view_slice(active, &request.view_name, spec.clone())
                    .map(|_| ())
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }

    fn edit_drawing_slice(&mut self, request: &GuiDrawingSliceEditRequest) -> Result<bool, String> {
        self.require_editable_drawing(request.drawing)?;
        let edit = DrawingSliceEdit {
            slice_whole_part: Some(request.slice_whole_part),
        };
        self.files
            .commands(request.drawing)
            .map_err(|cause| cause.to_string())?
            .run("Edit Slice", |snapshot, _| {
                let drawing = snapshot
                    .drawing
                    .as_mut()
                    .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                let active = drawing.active_sheet();
                drawing
                    .edit_view_slice(
                        active,
                        &request.view_name,
                        &request.slice_name,
                        edit.clone(),
                    )
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }

    fn delete_drawing_slice(
        &mut self,
        request: &GuiDrawingSliceDeleteRequest,
    ) -> Result<bool, String> {
        self.require_editable_drawing(request.drawing)?;
        self.files
            .commands(request.drawing)
            .map_err(|cause| cause.to_string())?
            .run("Delete Slice", |snapshot, _| {
                let drawing = snapshot
                    .drawing
                    .as_mut()
                    .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                let active = drawing.active_sheet();
                drawing
                    .remove_view_slice(active, &request.view_name, &request.slice_name)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }
}

/// Emit sheet-space slice lines for all authored Slice operations on `definition`.
pub(crate) fn append_slice_lines(
    output: &mut GuiDrawingProjection,
    sheet_views: &[DrawingBaseViewDefinition],
    definition: &DrawingBaseViewDefinition,
) {
    if definition.slices.is_empty() {
        return;
    }
    let lines = build_slice_lines(sheet_views, &definition.slices);
    output
        .slice_lines
        .extend(lines.into_iter().map(|line| GuiDrawingSliceLine {
            view_name: definition.name.clone(),
            slice_name: line.slice_name,
            source_view: line.source_view,
            start_mm: line.start_mm,
            end_mm: line.end_mm,
        }));
}
