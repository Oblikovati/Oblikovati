// SPDX-License-Identifier: GPL-2.0-only
//! Auxiliary drawing view creation and live sheet preview with alignment guide.
use super::super::*;
use super::parse_view_style;
use oblikovati_api::types::{
    FROM_BASE_VIEW_STYLE, SHADED_HIDDEN_LINE_VIEW_STYLE, SHADED_VIEW_STYLE,
};
use oblikovati_drawing::{project_evaluated_part, sample_shaded_triangles};
use oblikovati_gui::{
    GuiAuxiliaryGuide, GuiAuxiliaryViewRequest, GuiDrawingLine, GuiDrawingProjection,
    GuiDrawingShadedTriangle,
};
use oblikovati_model::drawing::{
    DrawingBaseViewDefinition, DrawingDocument, DrawingViewLabelEdit,
    auxiliary_frame_from_parent_edge, drawing_view_bounds,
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
    pub(crate) fn create_drawing_auxiliary_view(
        &mut self,
        request: &GuiAuxiliaryViewRequest,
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
        let view = build_auxiliary_view(&drawing_snapshot, request)?;
        let sheet_views = &drawing_snapshot.sheets()[drawing_snapshot.active_sheet()].views;
        let reference = view
            .resolved_model_reference(sheet_views, drawing_snapshot.model_reference())
            .to_owned();
        let source = self.resolve_attached_drawing_source(request.drawing, &reference)?;
        self.with_drawing_part(source, |part, history, document| {
            project_evaluated_part(history, document, &view, part)?;
            Ok(())
        })?;
        self.files
            .commands(request.drawing)
            .map_err(|cause| cause.to_string())?
            .run("Add Auxiliary View", |snapshot, _| {
                let drawing = snapshot
                    .drawing
                    .as_mut()
                    .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                let sheet = drawing.active_sheet();
                drawing
                    .add_base_view_definition(sheet, view.clone())
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }

    pub(crate) fn set_drawing_auxiliary_preview(
        &mut self,
        request: Option<&GuiAuxiliaryViewRequest>,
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
            .ok_or("auxiliary preview: expected drawing content")?;
        let view = build_auxiliary_view(&content, request)?;
        let sheet_views = &content.sheets()[content.active_sheet()].views;
        let reference = view
            .resolved_model_reference(sheet_views, content.model_reference())
            .to_owned();
        let source = self.resolve_attached_drawing_source(request.drawing, &reference)?;
        let effective_style = view.resolved_style(sheet_views);
        let mut projection = self.with_drawing_part(source, |part, history, document| {
            let mut output = GuiDrawingProjection::default();
            let projected = project_evaluated_part(history, document, &view, part)?;
            let lines = oblikovati_drawing::sample_projection(
                &projected,
                effective_style,
                history,
                document,
            )?;
            output
                .lines
                .extend(lines.into_iter().map(|line| GuiDrawingLine {
                    points: line.points,
                    hidden: line.hidden,
                    preview: true,
                    view_name: None,
                }));
            if matches!(
                effective_style,
                SHADED_VIEW_STYLE | SHADED_HIDDEN_LINE_VIEW_STYLE
            ) {
                append_shaded(&mut output, &view, part, true)?;
            }
            let points = output
                .lines
                .iter()
                .flat_map(|line| line.points.iter().copied());
            output.preview_bounds_mm = drawing_view_bounds(points);
            output.auxiliary_guide = Some(GuiAuxiliaryGuide {
                edge_start: request.edge_start,
                edge_end: request.edge_end,
                anchor: request.edge_midpoint,
                preview_center: request.center,
            });
            Ok(output)
        })?;
        for line in &mut projection.lines {
            line.preview = true;
        }
        self.install_drawing_preview(request.drawing, source, None, projection)?;
        Ok(true)
    }

    pub(crate) fn resolve_attached_drawing_source(
        &self,
        drawing_id: u64,
        reference: &str,
    ) -> Result<u64, String> {
        self.files
            .drawing_reference(drawing_id, reference)
            .or(self
                .files
                .resolve_parameter_source(reference)
                .map_err(|cause| cause.to_string())?)
            .ok_or_else(|| {
                format!("drawing model {reference:?}: expected an open or attached part")
            })
    }
}

fn build_auxiliary_view(
    drawing: &DrawingDocument,
    request: &GuiAuxiliaryViewRequest,
) -> Result<DrawingBaseViewDefinition, String> {
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    let parent = sheet
        .views
        .iter()
        .find(|v| v.name == request.parent_view)
        .ok_or_else(|| {
            format!(
                "auxiliary parent {:?}: expected an existing view on the active sheet",
                request.parent_view
            )
        })?;
    let normal_2d = [-request.edge_dir[1], request.edge_dir[0]];
    let offset = [
        request.center[0] - request.edge_midpoint[0],
        request.center[1] - request.edge_midpoint[1],
    ];
    let side = offset[0] * normal_2d[0] + offset[1] * normal_2d[1];
    let frame = auxiliary_frame_from_parent_edge(parent.orientation, request.edge_dir, side)
        .map_err(|cause| cause.to_string())?;
    let name = if request.name.trim().is_empty() {
        next_auxiliary_name(sheet)
    } else {
        request.name.trim().to_owned()
    };
    let scale = if request.scale_from_base {
        parent.scale
    } else {
        request.scale
    };
    let mut view = DrawingBaseViewDefinition::new_auxiliary(
        &name,
        &parent.name,
        parent.orientation,
        frame,
        scale,
        request.center,
    )
    .map_err(|cause| cause.to_string())?;
    view.independent_scale = !request.scale_from_base;
    view.style = if request.style.is_empty() {
        FROM_BASE_VIEW_STYLE
    } else {
        parse_view_style(&request.style)?
    };
    view.model_reference = parent.model_reference.clone();
    let mut temp = drawing.clone();
    if temp.model_reference().is_empty() {
        let _ = temp.set_model_reference("preview");
    }
    let sheet_idx = temp.active_sheet();
    temp.add_base_view_definition(sheet_idx, view)
        .map_err(|cause| cause.to_string())?;
    temp.set_view_label(
        sheet_idx,
        &name,
        DrawingViewLabelEdit {
            show_label: Some(request.show_label),
            ..Default::default()
        },
    )
    .map_err(|cause| cause.to_string())?;
    temp.sheets()[sheet_idx]
        .views
        .last()
        .cloned()
        .ok_or_else(|| "auxiliary view: expected prepared definition".to_owned())
}

pub(crate) fn append_shaded(
    output: &mut GuiDrawingProjection,
    view: &DrawingBaseViewDefinition,
    part: &oblikovati_model::feature::part::PartFeatureEvaluation<
        oblikovati_martensite::NamedSolid,
        oblikovati_martensite::EvaluationFailure,
    >,
    preview: bool,
) -> Result<(), String> {
    let triangles = sample_shaded_triangles(view, part)?;
    output
        .shaded_triangles
        .extend(triangles.into_iter().map(|tri| GuiDrawingShadedTriangle {
            points: tri.points,
            shade: tri.shade,
            preview,
            view_name: (!preview).then(|| view.name.clone()),
        }));
    Ok(())
}

fn next_auxiliary_name(sheet: &oblikovati_model::drawing::DrawingSheetRecipe) -> String {
    for letter in b'A'..=b'Z' {
        let candidate = (letter as char).to_string();
        if !sheet.views.iter().any(|v| v.name == candidate) {
            return candidate;
        }
    }
    let mut index = sheet.views.len() + 1;
    while sheet.views.iter().any(|v| v.name == format!("AUX:{index}")) {
        index += 1;
    }
    format!("AUX:{index}")
}
