// SPDX-License-Identifier: GPL-2.0-only
//! Desktop owner commands and projection post-processing for drawing break views.
use super::*;
use oblikovati_drawing::{ShadedDrawingTriangle, apply_view_breaks};
use oblikovati_gui::{
    GuiDrawingBreakAction, GuiDrawingBreakBoundary, GuiDrawingBreakCreateRequest,
    GuiDrawingBreakDeleteRequest, GuiDrawingBreakEditRequest, GuiDrawingLine, GuiDrawingProjection,
    GuiDrawingShadedTriangle,
};
use oblikovati_model::drawing::{DrawingBaseViewDefinition, DrawingBreakEdit, DrawingBreakSpec};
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
    pub(crate) fn drawing_break_action(
        &mut self,
        action: &GuiDrawingBreakAction,
    ) -> Result<bool, String> {
        match action {
            GuiDrawingBreakAction::Create(request) => self.create_drawing_view_break(request),
            GuiDrawingBreakAction::Edit(request) => self.edit_drawing_view_break(request),
            GuiDrawingBreakAction::Delete(request) => self.delete_drawing_view_break(request),
        }
    }

    fn create_drawing_view_break(
        &mut self,
        request: &GuiDrawingBreakCreateRequest,
    ) -> Result<bool, String> {
        self.require_editable_drawing(request.drawing)?;
        let spec = DrawingBreakSpec {
            name: String::new(),
            style: request.style,
            orientation: request.orientation,
            start_offset_mm: request.start_offset_mm,
            end_offset_mm: request.end_offset_mm,
            gap_mm: request.gap_mm,
            display_amplitude: request.display_amplitude,
            symbols: request.symbols,
            propagate_to_parent: request.propagate_to_parent,
        };
        self.files
            .commands(request.drawing)
            .map_err(|cause| cause.to_string())?
            .run("Break View", |snapshot, _| {
                let drawing = snapshot
                    .drawing
                    .as_mut()
                    .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                let active = drawing.active_sheet();
                drawing
                    .add_view_break(active, &request.view_name, spec.clone())
                    .map(|_| ())
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }

    fn edit_drawing_view_break(
        &mut self,
        request: &GuiDrawingBreakEditRequest,
    ) -> Result<bool, String> {
        self.require_editable_drawing(request.drawing)?;
        let edit = DrawingBreakEdit {
            style: Some(request.style),
            orientation: Some(request.orientation),
            gap_mm: Some(request.gap_mm),
            display_amplitude: Some(request.display_amplitude),
            symbols: Some(request.symbols),
        };
        self.files
            .commands(request.drawing)
            .map_err(|cause| cause.to_string())?
            .run("Edit Break", |snapshot, _| {
                let drawing = snapshot
                    .drawing
                    .as_mut()
                    .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                let active = drawing.active_sheet();
                drawing
                    .edit_view_break(
                        active,
                        &request.view_name,
                        &request.break_name,
                        edit.clone(),
                    )
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }

    fn delete_drawing_view_break(
        &mut self,
        request: &GuiDrawingBreakDeleteRequest,
    ) -> Result<bool, String> {
        self.require_editable_drawing(request.drawing)?;
        self.files
            .commands(request.drawing)
            .map_err(|cause| cause.to_string())?
            .run("Delete Break", |snapshot, _| {
                let drawing = snapshot
                    .drawing
                    .as_mut()
                    .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                let active = drawing.active_sheet();
                drawing
                    .remove_view_break(active, &request.view_name, &request.break_name)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }
}

/// Apply any authored breaks on `definition` to its newly appended lines and shaded triangles.
pub(crate) fn apply_breaks_to_view_output(
    output: &mut GuiDrawingProjection,
    definition: &DrawingBaseViewDefinition,
    first_line: usize,
    first_shaded: usize,
) {
    if definition.breaks.is_empty() {
        return;
    }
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
    let boundaries = apply_view_breaks(
        [definition.center_x_mm, definition.center_y_mm],
        &definition.breaks,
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
    output
        .break_boundaries
        .extend(
            boundaries
                .into_iter()
                .map(|boundary| GuiDrawingBreakBoundary {
                    view_name: definition.name.clone(),
                    break_name: boundary.break_name,
                    style: boundary.style,
                    orientation: boundary.orientation,
                    polylines: boundary.polylines,
                }),
        );
}

pub(in crate::owner) fn append_curves(
    output: &mut GuiDrawingProjection,
    view: &oblikovati_martensite::DrawingBaseProjection,
    style: oblikovati_api::types::DrawingViewStyle,
    history: &oblikovati_model::history::DocumentEditHistory,
    document: oblikovati_model::identity::DocumentGuid,
    view_name: Option<&str>,
) -> Result<(), String> {
    let lines = oblikovati_drawing::sample_projection(view, style, history, document)?;
    let name = view_name.map(str::to_owned);
    output
        .lines
        .extend(lines.into_iter().map(|line| GuiDrawingLine {
            points: line.points,
            hidden: line.hidden,
            preview: false,
            view_name: name.clone(),
        }));
    Ok(())
}
