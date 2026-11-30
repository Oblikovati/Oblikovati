// SPDX-License-Identifier: GPL-2.0-only
//! Desktop owner commands and projection post-processing for drawing crop views and view sketches.
use super::*;
use oblikovati_drawing::{ShadedDrawingTriangle, apply_view_crop};
use oblikovati_gui::{
    GuiDrawingCropAction, GuiDrawingCropBoundary, GuiDrawingCropCreateRequest,
    GuiDrawingCropCutLinesRequest, GuiDrawingCropDeleteRequest, GuiDrawingLine,
    GuiDrawingProjection, GuiDrawingShadedTriangle, GuiDrawingViewSketchSaveRequest,
};
use oblikovati_model::drawing::{
    DrawingBaseViewDefinition, DrawingCropSpec, DrawingViewSketchSpec,
};
use oblikovati_persistence::package::SavedDrawingLine;

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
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
            boundary: request.boundary.clone(),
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
                            request.entities.clone(),
                        )
                        .map_err(|cause| cause.to_string())
                } else {
                    drawing
                        .add_view_sketch(
                            active,
                            &request.view_name,
                            DrawingViewSketchSpec {
                                name: String::new(),
                                entities: request.entities.clone(),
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
    let mut lines: Vec<SavedDrawingLine> = output
        .lines
        .drain(first_line..)
        .map(|line| SavedDrawingLine {
            points: line.points,
            hidden: line.hidden,
        })
        .collect();
    let mut shaded: Vec<ShadedDrawingTriangle> = output
        .shaded_triangles
        .drain(first_shaded..)
        .map(|tri| ShadedDrawingTriangle {
            points: tri.points,
            shade: tri.shade,
        })
        .collect();
    let boundary = apply_view_crop(
        [definition.center_x_mm, definition.center_y_mm],
        crop,
        &mut lines,
        &mut shaded,
    );
    output
        .lines
        .extend(lines.into_iter().map(|line| GuiDrawingLine {
            points: line.points,
            hidden: line.hidden,
            preview: false,
            view_name: Some(definition.name.clone()),
        }));
    output
        .shaded_triangles
        .extend(shaded.into_iter().map(|tri| GuiDrawingShadedTriangle {
            points: tri.points,
            shade: tri.shade,
            preview: false,
            view_name: Some(definition.name.clone()),
        }));
    output.crop_boundaries.push(GuiDrawingCropBoundary {
        view_name: definition.name.clone(),
        crop_name: boundary.crop_name,
        display_cut_lines: boundary.display_cut_lines,
        polyline: boundary.polyline,
    });
}
