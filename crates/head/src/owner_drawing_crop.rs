// SPDX-License-Identifier: GPL-2.0-only
//! Desktop owner commands and projection post-processing for drawing crop views and view sketches.
use crate::runtime::gui_dto_bridge::FromGui;
use oblikovati_drawing::apply_view_crop;
use oblikovati_gui::{
    GuiDrawingCropAction, GuiDrawingCropBoundary, GuiDrawingCropCreateRequest,
    GuiDrawingCropCutLinesRequest, GuiDrawingCropDeleteRequest, GuiDrawingProjection,
    GuiDrawingViewSketchSaveRequest,
};
use oblikovati_model::drawing::{
    DrawingBaseViewDefinition, DrawingCropSpec, DrawingViewSketchSpec,
};

impl_desktop_owner! {
    pub(crate) fn drawing_crop_action(
        &mut self,
        action: &GuiDrawingCropAction,
    ) -> Result<bool, String> {
        match action {
            GuiDrawingCropAction::Create(request) => self.create_drawing_view_crop(request),
            GuiDrawingCropAction::SetCutLines(request) => self.set_drawing_crop_cut_lines(request),
            GuiDrawingCropAction::Delete(request) => self.delete_drawing_view_crop(request),
            GuiDrawingCropAction::SaveSketch(request) => self.save_drawing_view_sketch(request),
        }
    }

    fn create_drawing_view_crop(
        &mut self,
        request: &GuiDrawingCropCreateRequest,
    ) -> Result<bool, String> {
        self.require_editable_drawing(request.drawing)?;
        let spec = DrawingCropSpec {
            name: String::new(),
            boundary: request.boundary.clone().from_gui(),
            source_sketch: request.source_sketch.clone(),
            display_cut_lines: request.display_cut_lines,
        };
        self.files
            .commands(request.drawing)
            .map_err(|cause| cause.to_string())?
            .run("Crop View", |snapshot, _| {
                let drawing = snapshot
                    .drawing
                    .as_mut()
                    .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                let active = drawing.active_sheet();
                drawing
                    .set_view_crop(active, &request.view_name, spec.clone())
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }

    fn set_drawing_crop_cut_lines(
        &mut self,
        request: &GuiDrawingCropCutLinesRequest,
    ) -> Result<bool, String> {
        self.require_editable_drawing(request.drawing)?;
        self.files
            .commands(request.drawing)
            .map_err(|cause| cause.to_string())?
            .run("Display Crop Cut Lines", |snapshot, _| {
                let drawing = snapshot
                    .drawing
                    .as_mut()
                    .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                let active = drawing.active_sheet();
                drawing
                    .set_view_crop_cut_lines(active, &request.view_name, request.display_cut_lines)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }

    fn delete_drawing_view_crop(
        &mut self,
        request: &GuiDrawingCropDeleteRequest,
    ) -> Result<bool, String> {
        self.require_editable_drawing(request.drawing)?;
        self.files
            .commands(request.drawing)
            .map_err(|cause| cause.to_string())?
            .run("Delete Crop", |snapshot, _| {
                let drawing = snapshot
                    .drawing
                    .as_mut()
                    .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                let active = drawing.active_sheet();
                drawing
                    .remove_view_crop(active, &request.view_name)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }

    fn save_drawing_view_sketch(
        &mut self,
        request: &GuiDrawingViewSketchSaveRequest,
    ) -> Result<bool, String> {
        self.require_editable_drawing(request.drawing)?;
        self.files
            .commands(request.drawing)
            .map_err(|cause| cause.to_string())?
            .run("Drawing View Sketch", |snapshot, _| {
                let drawing = snapshot
                    .drawing
                    .as_mut()
                    .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                let active = drawing.active_sheet();
                if let Some(sketch_name) = request.sketch_name.as_deref() {
                    drawing
                        .update_view_sketch(
                            active,
                            &request.view_name,
                            sketch_name,
                            request.entities.clone().from_gui(),
                        )
                        .map_err(|cause| cause.to_string())
                } else {
                    drawing
                        .add_view_sketch(
                            active,
                            &request.view_name,
                            DrawingViewSketchSpec {
                                name: String::new(),
                                entities: request.entities.clone().from_gui(),
                            },
                        )
                        .map(|_| ())
                        .map_err(|cause| cause.to_string())
                }
            })
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }
}

/// Apply any authored crop on `definition` to its newly appended lines and shaded triangles.
pub(crate) fn apply_crop_to_view_output(
    output: &mut GuiDrawingProjection,
    definition: &DrawingBaseViewDefinition,
    first_line: usize,
    first_shaded: usize,
) {
    let Some(crop) = definition.crop.as_ref() else {
        return;
    };
    let boundary = super::drawing_break::transform_view_output(
        output,
        &definition.name,
        first_line,
        first_shaded,
        |lines, shaded| {
            apply_view_crop(
                [definition.center_x_mm, definition.center_y_mm],
                crop,
                lines,
                shaded,
            )
        },
    );
    output.crop_boundaries.push(GuiDrawingCropBoundary {
        view_name: definition.name.clone(),
        crop_name: boundary.crop_name,
        display_cut_lines: boundary.display_cut_lines,
        polyline: boundary.polyline,
    });
}
