// SPDX-License-Identifier: GPL-2.0-only
//! Desktop owner commands for creating and editing drawing detail views.
use super::*;
use oblikovati_api::types::{SHADED_HIDDEN_LINE_VIEW_STYLE, SHADED_VIEW_STYLE};
use oblikovati_drawing::{
    clip_detail_lines, clip_detail_shaded, detail_extents_mm, detail_projection_view,
    project_evaluated_part, sample_shaded_triangles,
};
use oblikovati_gui::{GuiDrawingLine, GuiDrawingProjection, GuiDrawingShadedTriangle};
use oblikovati_model::drawing::{
    DrawingBaseViewDefinition, DrawingDetailPropertiesEdit, DrawingDetailSpec, DrawingDocument,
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
    pub(crate) fn create_drawing_detail_view(
        &mut self,
        request: &oblikovati_gui::GuiDetailViewRequest,
    ) -> Result<bool, String> {
        self.require_editable_drawing(request.drawing)?;
        let drawing_snapshot = self
            .files
            .workspace()
            .session(request.drawing)
            .map_err(|cause| cause.to_string())?
            .snapshot()
            .drawing
            .clone()
            .ok_or("active drawing: expected drawing content")?;
        let sheet = &drawing_snapshot.sheets()[drawing_snapshot.active_sheet()];
        let parent = sheet
            .views
            .iter()
            .find(|v| v.name == request.parent_view)
            .cloned()
            .ok_or_else(|| {
                format!(
                    "detail parent {:?}: expected an existing view on active sheet",
                    request.parent_view
                )
            })?;
        let style = super::parse_view_style(&request.style)?;
        let scale = if request.scale_from_base {
            parent.scale
        } else {
            request.scale
        };
        let spec = DrawingDetailSpec {
            identifier: request.identifier.trim().to_owned(),
            fence_shape: request.fence_shape,
            cutout_shape: request.cutout_shape,
            fence_center_mm: request.fence_center_mm,
            fence_extents_mm: request.fence_extents_mm,
            attach_fence: request.attach_fence,
            full_boundary: request.full_boundary,
            connection_line: request.connection_line,
            scale_from_base: request.scale_from_base,
        };
        let internal_name = next_detail_internal_name(&drawing_snapshot);
        let mut detail = DrawingBaseViewDefinition::new_detail(
            &internal_name,
            &parent.name,
            parent.orientation,
            scale,
            style,
            request.center,
            spec.clone(),
            parent
                .source_model
                .clone()
                .or_else(|| parent.model_reference.clone()),
        )
        .map_err(|cause| cause.to_string())?;
        detail.model_reference = detail.source_model.clone();
        detail.rotation_deg = parent.rotation_deg;

        let reference = parent
            .resolved_model_reference(&sheet.views, drawing_snapshot.model_reference())
            .to_owned();
        let source = self
            .files
            .drawing_reference(request.drawing, &reference)
            .or(self
                .files
                .resolve_parameter_source(&reference)
                .map_err(|cause| cause.to_string())?)
            .ok_or_else(|| {
                format!("drawing model {reference:?}: expected an open or attached part")
            })?;
        let shifted = detail_projection_view(&detail, parent.scale, &spec);
        self.with_drawing_part(source, |part, history, document| {
            project_evaluated_part(history, document, &shifted, part)?;
            Ok(())
        })?;

        self.files
            .commands(request.drawing)
            .map_err(|cause| cause.to_string())?
            .run("Add Detail View", |snapshot, _| {
                let drawing = snapshot
                    .drawing
                    .as_mut()
                    .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                let active = drawing.active_sheet();
                drawing
                    .add_base_view_definition(active, detail.clone())
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }

    pub(crate) fn edit_drawing_detail_properties(
        &mut self,
        request: &oblikovati_gui::GuiDetailPropertiesEditRequest,
    ) -> Result<bool, String> {
        self.require_editable_drawing(request.drawing)?;
        self.files
            .commands(request.drawing)
            .map_err(|cause| cause.to_string())?
            .run("Edit Detail Properties", |snapshot, _| {
                let drawing = snapshot
                    .drawing
                    .as_mut()
                    .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                let active = drawing.active_sheet();
                drawing
                    .edit_detail_properties(
                        active,
                        &request.view_name,
                        DrawingDetailPropertiesEdit {
                            fence_shape: Some(request.fence_shape),
                            cutout_shape: Some(request.cutout_shape),
                            attach_fence: Some(request.attach_fence),
                            full_boundary: Some(request.full_boundary),
                            connection_line: Some(request.connection_line),
                        },
                    )
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }
}

fn next_detail_internal_name(drawing: &DrawingDocument) -> String {
    let existing = &drawing.sheets()[drawing.active_sheet()].views;
    let mut index = 1usize;
    while existing
        .iter()
        .any(|view| view.name == format!("DETAIL:{index}"))
    {
        index += 1;
    }
    format!("DETAIL:{index}")
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn append_detail_projection(
    output: &mut GuiDrawingProjection,
    definition: &DrawingBaseViewDefinition,
    spec: &DrawingDetailSpec,
    parent_scale: f64,
    style: oblikovati_api::types::DrawingViewStyle,
    part: &oblikovati_model::feature::part::PartFeatureEvaluation<
        oblikovati_martensite::NamedSolid,
        oblikovati_martensite::EvaluationFailure,
    >,
    history: &oblikovati_model::history::DocumentEditHistory,
    document: oblikovati_model::identity::DocumentGuid,
) -> Result<(), String> {
    let shifted = detail_projection_view(definition, parent_scale, spec);
    let extents = detail_extents_mm(definition, parent_scale, spec);
    let center = [definition.center_x_mm, definition.center_y_mm];
    let projected = project_evaluated_part(history, document, &shifted, part)?;
    let lines = oblikovati_drawing::sample_projection(&projected, style, history, document)?;
    let clipped = clip_detail_lines(lines, center, extents, spec.fence_shape);
    output
        .lines
        .extend(clipped.into_iter().map(|line| GuiDrawingLine {
            points: line.points,
            hidden: line.hidden,
            preview: false,
            view_name: Some(definition.name.clone()),
        }));
    if matches!(style, SHADED_VIEW_STYLE | SHADED_HIDDEN_LINE_VIEW_STYLE) {
        let tris = sample_shaded_triangles(&shifted, part)?;
        let clipped_tris = clip_detail_shaded(tris, center, extents, spec.fence_shape);
        output
            .shaded_triangles
            .extend(
                clipped_tris
                    .into_iter()
                    .map(|triangle| GuiDrawingShadedTriangle {
                        points: triangle.points,
                        shade: triangle.shade,
                        preview: false,
                        view_name: Some(definition.name.clone()),
                    }),
            );
    }
    output.view_bounds_mm.insert(
        definition.name.clone(),
        [
            [center[0] - extents[0], center[1] - extents[1]],
            [center[0] + extents[0], center[1] + extents[1]],
        ],
    );
    Ok(())
}
