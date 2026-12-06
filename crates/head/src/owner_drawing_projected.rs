// SPDX-License-Identifier: GPL-2.0-only
//! Desktop owner commands for projected drawing view previews, batch creation, and alignment.
use oblikovati_automation::drawing_projection::project_evaluated_part;
use oblikovati_gui::{
    GuiDrawingProjection, GuiDrawingViewAlignmentMode, GuiDrawingViewAlignmentRequest,
    GuiProjectedViewsCreateRequest,
};
use oblikovati_model::drawing::{
    DrawingBaseViewDefinition, DrawingDocument, ProjectedDirection, drawing_view_bounds,
    projected_orientation,
};

impl_desktop_owner! {
    pub(crate) fn set_drawing_projected_preview(
        &mut self,
        request: Option<&GuiProjectedViewsCreateRequest>,
    ) -> Result<bool, String> {
        let changed = self.drawing_view_preview.take().is_some();
        let Some(request) = request else {
            return Ok(changed);
        };
        if request.staged.is_empty() {
            return Ok(changed);
        }
        self.require_editable_drawing(request.drawing)?;
        let content = self.workspace_snapshot(request.drawing)?
            .drawing
            .clone()
            .ok_or("projected preview: expected drawing content")?;
        let views = build_projected_views(&content, request)?;
        let sheet_views = &content.sheets()[content.active_sheet()].views;
        let reference = views[0]
            .resolved_model_reference(sheet_views, content.model_reference())
            .to_owned();
        let source = self.resolve_attached_drawing_source(request.drawing, &reference)?;
        let effective_style = views[0].resolved_style(sheet_views);
        let last_index = views.len().saturating_sub(1);
        let projection = self.with_drawing_part(source, |part, history, document| {
            let mut output = GuiDrawingProjection::default();
            for (index, view) in views.iter().enumerate() {
                let projected = project_evaluated_part(history, document, view, part)?;
                let lines = oblikovati_automation::drawing_projection::sample_projection(
                    &projected,
                    effective_style,
                    history,
                    document,
                )?;
                let points = lines.iter().flat_map(|line| line.points.iter().copied());
                if let Some(bounds) = drawing_view_bounds(points) {
                    output.staged_preview_bounds_mm.push(bounds);
                    if index == last_index {
                        output.preview_bounds_mm = Some(bounds);
                    }
                }
                if index == last_index {
                    super::auxiliary::append_preview_lines_and_shade(
                        &mut output,
                        view,
                        effective_style,
                        lines,
                        part,
                    )?;
                }
            }
            Ok(output)
        })?;
        self.install_drawing_preview(request.drawing, source, None, projection)?;
        Ok(true)
    }

    pub(crate) fn create_drawing_projected_views(
        &mut self,
        request: &GuiProjectedViewsCreateRequest,
    ) -> Result<bool, String> {
        self.drawing_view_preview = None;
        let drawing_snapshot = self.editable_drawing_snapshot(
            request.drawing,
            "active drawing: expected drawing content",
        )?;
        let views = build_projected_views(&drawing_snapshot, request)?;
        let sheet_views = &drawing_snapshot.sheets()[drawing_snapshot.active_sheet()].views;
        let reference = views[0]
            .resolved_model_reference(sheet_views, drawing_snapshot.model_reference())
            .to_owned();
        let source = self.resolve_attached_drawing_source(request.drawing, &reference)?;
        self.validate_drawing_views(source, &views)?;
        self.run_active_drawing_command(request.drawing, "Add Projected View", |drawing, sheet| {
            for view in &views {
                drawing
                    .add_base_view_definition(sheet, view.clone())
                    .map_err(|cause| cause.to_string())?;
            }
            Ok(())
        })
    }

    pub(crate) fn set_drawing_view_alignment(
        &mut self,
        request: &GuiDrawingViewAlignmentRequest,
    ) -> Result<bool, String> {
        let (broken, mode, label) = match request.mode {
            GuiDrawingViewAlignmentMode::Break => (true, "break", "Break Alignment"),
            GuiDrawingViewAlignmentMode::Vertical => (false, "vertical", "Align View Vertical"),
            GuiDrawingViewAlignmentMode::Horizontal => {
                (false, "horizontal", "Align View Horizontal")
            }
            GuiDrawingViewAlignmentMode::InPosition => {
                (false, "inPosition", "Align View In Position")
            }
        };
        self.run_active_drawing_command(request.drawing, label, |drawing, sheet| {
            drawing
                .set_projected_view_alignment(
                    sheet,
                    &request.view_name,
                    broken,
                    mode,
                    request.base_view.as_deref(),
                )
                .map_err(|cause| cause.to_string())
        })
    }
}

fn build_projected_views(
    drawing: &DrawingDocument,
    request: &GuiProjectedViewsCreateRequest,
) -> Result<Vec<DrawingBaseViewDefinition>, String> {
    let parent = crate::owner::drawing_create::active_sheet_parent_view(
        drawing,
        &request.parent_view,
        "projected",
    )?;
    let standard = drawing.recipe().standard;
    let parent_center = [parent.center_x_mm, parent.center_y_mm];
    let mut temp = drawing.clone();
    if temp.model_reference().is_empty() {
        let _ = temp.set_model_reference("preview");
    }
    let sheet_idx = temp.active_sheet();
    let mut views = Vec::with_capacity(request.staged.len());
    for (offset, staged) in request.staged.iter().enumerate() {
        let direction = ProjectedDirection::parse(&staged.direction)
            .unwrap_or_else(|| ProjectedDirection::from_offset(parent_center, staged.center));
        let orientation = projected_orientation(parent.orientation, direction, standard);
        let child_name = crate::owner::drawing_create::next_projected_name(&temp, offset + 1);
        let mut projected = DrawingBaseViewDefinition::new_projected(
            &child_name,
            &parent.name,
            orientation,
            parent.scale,
            staged.center,
        )
        .map_err(|cause| cause.to_string())?;
        projected.model_reference = parent.model_reference.clone();
        projected.source_model = parent.source_model.clone();
        temp.add_base_view_definition(sheet_idx, projected.clone())
            .map_err(|cause| cause.to_string())?;
        views.push(projected);
    }
    Ok(views)
}
