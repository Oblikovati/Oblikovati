// SPDX-License-Identifier: GPL-2.0-only
//! Desktop owner commands and projection for creating, previewing, and editing drawing section views.
use super::*;
use oblikovati_api::types::{
    FROM_BASE_VIEW_STYLE, SHADED_HIDDEN_LINE_VIEW_STYLE, SHADED_VIEW_STYLE,
};
use oblikovati_drawing::{project_evaluated_part, project_section_view};
use oblikovati_gui::{
    GuiDrawingLine, GuiDrawingProjection, GuiDrawingSectionAction,
    GuiDrawingSectionPropertiesEditRequest, GuiDrawingSectionViewRequest, GuiDrawingShadedTriangle,
};
use oblikovati_model::drawing::{
    DrawingBaseViewDefinition, DrawingDocument, DrawingSectionPropertiesEdit, DrawingSectionSpec,
    DrawingViewLabelEdit, drawing_view_bounds,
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
    pub(crate) fn drawing_section_action(
        &mut self,
        action: &GuiDrawingSectionAction,
    ) -> Result<bool, String> {
        match action {
            GuiDrawingSectionAction::Create(request) => self.create_drawing_section_view(request),
            GuiDrawingSectionAction::Preview(request) => {
                self.set_drawing_section_preview(request.as_deref())
            }
            GuiDrawingSectionAction::EditProperties(request) => {
                self.edit_drawing_section_properties(request)
            }
        }
    }

    fn create_drawing_section_view(
        &mut self,
        request: &GuiDrawingSectionViewRequest,
    ) -> Result<bool, String> {
        self.drawing_view_preview = None;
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
        let (section, parent_scale, reference) = build_section_view(&drawing_snapshot, request)?;
        let source = self.resolve_attached_drawing_source(request.drawing, &reference)?;
        let spec = section
            .section
            .as_ref()
            .ok_or("section view: expected section specification")?;
        let style = section
            .resolved_style(&drawing_snapshot.sheets()[drawing_snapshot.active_sheet()].views);
        self.with_drawing_part(source, |part, history, document| {
            project_evaluated_part(history, document, &section, part)?;
            project_section_view(&section, parent_scale, spec, style, part)?;
            Ok(())
        })?;
        self.files
            .commands(request.drawing)
            .map_err(|cause| cause.to_string())?
            .run("Add Section View", |snapshot, _| {
                let drawing = snapshot
                    .drawing
                    .as_mut()
                    .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                let active = drawing.active_sheet();
                drawing
                    .add_base_view_definition(active, section.clone())
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }

    fn set_drawing_section_preview(
        &mut self,
        request: Option<&GuiDrawingSectionViewRequest>,
    ) -> Result<bool, String> {
        let changed = self.drawing_view_preview.take().is_some();
        let Some(request) = request else {
            return Ok(changed);
        };
        self.require_editable_drawing(request.drawing)?;
        let content = self
            .files
            .workspace()
            .session(request.drawing)
            .map_err(|cause| cause.to_string())?
            .snapshot()
            .drawing
            .clone()
            .ok_or("section preview: expected drawing content")?;
        let (section, parent_scale, reference) = build_section_view(&content, request)?;
        let source = self.resolve_attached_drawing_source(request.drawing, &reference)?;
        let spec = section
            .section
            .as_ref()
            .ok_or("section preview: expected section specification")?;
        let style = section.resolved_style(&content.sheets()[content.active_sheet()].views);
        let mut projection = self.with_drawing_part(source, |part, history, document| {
            project_evaluated_part(history, document, &section, part)?;
            let mut output = GuiDrawingProjection::default();
            append_section_projection(
                &mut output,
                &section,
                spec,
                parent_scale,
                style,
                part,
                true,
            )?;
            let points = output
                .lines
                .iter()
                .flat_map(|line| line.points.iter().copied());
            output.preview_bounds_mm = drawing_view_bounds(points);
            Ok(output)
        })?;
        for line in &mut projection.lines {
            line.preview = true;
        }
        self.install_drawing_preview(request.drawing, source, None, projection)?;
        Ok(true)
    }

    fn edit_drawing_section_properties(
        &mut self,
        request: &GuiDrawingSectionPropertiesEditRequest,
    ) -> Result<bool, String> {
        self.require_editable_drawing(request.drawing)?;
        let edit = DrawingSectionPropertiesEdit {
            reversed: request.reversed,
            show_entire_line: request.show_entire_line,
            depth_mode: request.depth_mode,
            depth_distance_mm: request.depth_distance_mm,
            include_slice: request.include_slice,
            slice_whole_part: request.slice_whole_part,
            method: request.method,
            cut_edges: request.cut_edges,
            view_projection: request.view_projection,
            first_arrowhead: request.first_arrowhead,
            second_arrowhead: request.second_arrowhead,
            line_points_mm: request.line_points_mm.clone(),
        };
        self.files
            .commands(request.drawing)
            .map_err(|cause| cause.to_string())?
            .run("Edit Section Properties", |snapshot, _| {
                let drawing = snapshot
                    .drawing
                    .as_mut()
                    .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                let active = drawing.active_sheet();
                drawing
                    .edit_section_properties(active, &request.view_name, edit.clone())
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }
}

fn build_section_view(
    drawing: &DrawingDocument,
    request: &GuiDrawingSectionViewRequest,
) -> Result<(DrawingBaseViewDefinition, f64, String), String> {
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    let parent = sheet
        .views
        .iter()
        .find(|v| v.name == request.parent_view)
        .ok_or_else(|| {
            format!(
                "section parent {:?}: expected an existing view on active sheet",
                request.parent_view
            )
        })?;
    let style = if request.style.is_empty() || request.style == "fromBase" {
        FROM_BASE_VIEW_STYLE
    } else {
        super::parse_view_style(&request.style)?
    };
    let scale = if request.scale_from_base {
        parent.scale
    } else {
        request.scale
    };
    let (internal_name, sketch_name) = next_section_names(drawing);
    let spec = DrawingSectionSpec {
        identifier: request.identifier.trim().to_owned(),
        sketch_name,
        line_points_mm: request.line_points_mm.clone(),
        reversed: request.reversed,
        show_entire_line: request.show_entire_line,
        depth_mode: request.depth_mode,
        depth_distance_mm: request.depth_distance_mm,
        include_slice: request.include_slice,
        slice_whole_part: request.slice_whole_part,
        method: request.method,
        cut_edges: request.cut_edges,
        view_projection: request.view_projection,
        first_arrowhead: request.first_arrowhead,
        second_arrowhead: request.second_arrowhead,
        scale_from_base: request.scale_from_base,
    };
    let mut section = DrawingBaseViewDefinition::new_section(
        &internal_name,
        &parent.name,
        parent.orientation,
        scale,
        style,
        request.center,
        spec,
        parent
            .source_model
            .clone()
            .or_else(|| parent.model_reference.clone()),
    )
    .map_err(|cause| cause.to_string())?;
    section.model_reference = section.source_model.clone();
    section.rotation_deg = parent.rotation_deg;
    if !request.show_label {
        let mut doc_copy = drawing.clone();
        let active = doc_copy.active_sheet();
        doc_copy
            .add_base_view_definition(active, section)
            .map_err(|cause| cause.to_string())?;
        doc_copy
            .set_view_label(
                active,
                &internal_name,
                DrawingViewLabelEdit {
                    show_label: Some(false),
                    ..Default::default()
                },
            )
            .map_err(|cause| cause.to_string())?;
        section = doc_copy.sheets()[active]
            .views
            .iter()
            .find(|v| v.name == internal_name)
            .cloned()
            .ok_or("section view: expected newly created view")?;
    }
    let reference = parent
        .resolved_model_reference(&sheet.views, drawing.model_reference())
        .to_owned();
    Ok((section, parent.scale, reference))
}

fn next_section_names(drawing: &DrawingDocument) -> (String, String) {
    let existing = &drawing.sheets()[drawing.active_sheet()].views;
    let mut index = 1usize;
    while existing
        .iter()
        .any(|view| view.name == format!("SECTION:{index}"))
    {
        index += 1;
    }
    (format!("SECTION:{index}"), format!("Sketch{index}"))
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn append_section_projection(
    output: &mut GuiDrawingProjection,
    definition: &DrawingBaseViewDefinition,
    spec: &DrawingSectionSpec,
    parent_scale: f64,
    style: oblikovati_api::types::DrawingViewStyle,
    part: &oblikovati_model::feature::part::PartFeatureEvaluation<
        oblikovati_martensite::NamedSolid,
        oblikovati_martensite::EvaluationFailure,
    >,
    preview: bool,
) -> Result<(), String> {
    let projected = project_section_view(definition, parent_scale, spec, style, part)?;
    let first = output.lines.len();
    output
        .lines
        .extend(projected.lines.into_iter().map(|line| GuiDrawingLine {
            points: line.points,
            hidden: line.hidden,
            preview,
            view_name: (!preview).then(|| definition.name.clone()),
        }));
    if matches!(style, SHADED_VIEW_STYLE | SHADED_HIDDEN_LINE_VIEW_STYLE) {
        output
            .shaded_triangles
            .extend(projected.shaded_triangles.into_iter().map(|triangle| {
                GuiDrawingShadedTriangle {
                    points: triangle.points,
                    shade: triangle.shade,
                    preview,
                    view_name: (!preview).then(|| definition.name.clone()),
                }
            }));
    }
    if !preview {
        let points = output.lines[first..]
            .iter()
            .flat_map(|line| line.points.iter().copied());
        if let Some(bounds) = drawing_view_bounds(points) {
            output
                .view_bounds_mm
                .insert(definition.name.clone(), bounds);
        }
    }
    Ok(())
}
