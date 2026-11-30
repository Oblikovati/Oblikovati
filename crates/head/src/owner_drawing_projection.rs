// SPDX-License-Identifier: GPL-2.0-only
//! Drawing display state follows the current drawing and referenced part generations.
use super::*;
use oblikovati_api::types::{
    DRAWING_VIEW_DETAIL, DRAWING_VIEW_SECTION, SHADED_HIDDEN_LINE_VIEW_STYLE, SHADED_VIEW_STYLE,
};
use oblikovati_drawing::project_evaluated_part;
use oblikovati_gui::{GuiDrawingLine, GuiDrawingProjection};
use oblikovati_model::drawing::{
    DrawingAnnotationDefinition, DrawingDocument, drawing_view_bounds,
};
use std::collections::BTreeMap;

type ProjectionKey = (u64, Vec<(u64, u64)>);
#[derive(Default)]
pub(super) struct DrawingProjectionCache(BTreeMap<u64, (ProjectionKey, GuiDrawingProjection)>);
pub(super) struct DrawingViewPreview {
    drawing: u64,
    drawing_generation: u64,
    source: u64,
    source_generation: u64,
    editing_view: Option<String>,
    focus: oblikovati_session::workspace::WorkspaceFocusIdentity,
    projection: GuiDrawingProjection,
}
impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(super) fn gui_drawing_projections(
        &mut self,
    ) -> Result<BTreeMap<u64, GuiDrawingProjection>, String> {
        let active_preview_skip = self.active_preview_skip();
        let mut outputs = BTreeMap::new();
        let ids = self.files.workspace().documents().to_vec();
        for id in ids {
            let session = self
                .files
                .workspace()
                .session(id)
                .map_err(|cause| cause.to_string())?;
            let generation = session.generation();
            let Some(drawing) = session.snapshot().drawing.clone() else {
                continue;
            };
            let skip = active_preview_skip
                .as_ref()
                .filter(|(preview_drawing, _)| *preview_drawing == id)
                .map(|(_, view_name)| view_name.as_str());
            let output = self.drawing_projection(id, generation, &drawing, skip);
            outputs.insert(id, output);
        }
        let workspace = self.files.workspace();
        if let Some(preview) = &self.drawing_view_preview
            && workspace.active_document() == Some(preview.drawing)
            && workspace.retains_focus(&preview.focus)
            && workspace
                .session(preview.drawing)
                .is_ok_and(|session| session.generation() == preview.drawing_generation)
            && workspace
                .session(preview.source)
                .is_ok_and(|session| session.generation() == preview.source_generation)
            && let Some(output) = outputs.get_mut(&preview.drawing)
        {
            output.lines.extend(preview.projection.lines.clone());
            output
                .shaded_triangles
                .extend(preview.projection.shaded_triangles.clone());
            output.preview_bounds_mm = preview.projection.preview_bounds_mm;
            output.staged_preview_bounds_mm = preview.projection.staged_preview_bounds_mm.clone();
            output.preview_scale = preview.projection.preview_scale;
            output.auxiliary_guide = preview.projection.auxiliary_guide;
        }
        self.drawing_projections
            .borrow_mut()
            .0
            .retain(|id, _| outputs.contains_key(id));
        Ok(outputs)
    }

    fn active_preview_skip(&self) -> Option<(u64, String)> {
        let preview = self.drawing_view_preview.as_ref()?;
        let editing = preview.editing_view.as_ref()?;
        let workspace = self.files.workspace();
        if workspace.active_document() == Some(preview.drawing)
            && workspace.retains_focus(&preview.focus)
            && workspace
                .session(preview.drawing)
                .is_ok_and(|session| session.generation() == preview.drawing_generation)
            && workspace
                .session(preview.source)
                .is_ok_and(|session| session.generation() == preview.source_generation)
        {
            Some((preview.drawing, editing.clone()))
        } else {
            None
        }
    }

    pub(super) fn set_drawing_view_preview(
        &mut self,
        request: Option<&oblikovati_gui::GuiBaseViewRequest>,
    ) -> Result<bool, String> {
        let changed = self.drawing_view_preview.take().is_some();
        let Some(request) = request else {
            return Ok(changed);
        };
        let (source, _reference, _transient) = self.resolve_drawing_source(request)?;
        let content = self
            .files
            .workspace()
            .session(request.drawing)
            .map_err(|cause| cause.to_string())?
            .snapshot()
            .drawing
            .clone()
            .ok_or("drawing preview: expected drawing content")?;
        let views = super::drawing_create::build_requested_views(&content, request)?;
        let mut projection = self.with_drawing_part(source, |part, history, document| {
            let mut output = GuiDrawingProjection::default();
            for (index, view) in views.iter().enumerate() {
                let effective_style = view.resolved_style(&views);
                let projected = project_evaluated_part(history, document, view, part)?;
                let first = output.lines.len();
                append_curves(
                    &mut output,
                    &projected,
                    effective_style,
                    history,
                    document,
                    None,
                )?;
                if matches!(
                    effective_style,
                    SHADED_VIEW_STYLE | SHADED_HIDDEN_LINE_VIEW_STYLE
                ) {
                    super::drawing_create::auxiliary::append_shaded(&mut output, view, part, true)?;
                }
                if index == 0 {
                    let points = output.lines[first..]
                        .iter()
                        .flat_map(|line| line.points.iter().copied());
                    output.preview_bounds_mm = drawing_view_bounds(points);
                }
            }
            let is_child_edit = request.editing_view.as_deref().is_some_and(|name| {
                content.sheets()[content.active_sheet()]
                    .views
                    .iter()
                    .find(|v| v.name == name)
                    .is_some_and(|v| v.parent_view.is_some())
            });
            if !is_child_edit {
                output.preview_scale = Some(request.scale);
            }
            Ok(output)
        })?;
        for line in &mut projection.lines {
            line.preview = true;
        }
        self.install_drawing_preview(
            request.drawing,
            source,
            request.editing_view.clone(),
            projection,
        )?;
        Ok(true)
    }

    pub(super) fn install_drawing_preview(
        &mut self,
        drawing_id: u64,
        source: u64,
        editing_view: Option<String>,
        projection: GuiDrawingProjection,
    ) -> Result<(), String> {
        let workspace = self.files.workspace();
        let drawing = workspace
            .session(drawing_id)
            .map_err(|cause| cause.to_string())?;
        let source_session = workspace
            .session(source)
            .map_err(|cause| cause.to_string())?;
        self.drawing_view_preview = Some(DrawingViewPreview {
            drawing: drawing_id,
            drawing_generation: drawing.generation(),
            source,
            source_generation: source_session.generation(),
            editing_view,
            focus: workspace.focus_identity(),
            projection,
        });
        Ok(())
    }

    fn drawing_projection(
        &mut self,
        drawing_id: u64,
        generation: u64,
        drawing: &DrawingDocument,
        skip_view: Option<&str>,
    ) -> GuiDrawingProjection {
        match self.files.deferred_drawing_views(drawing_id) {
            Ok(Some(views)) => {
                let mut frozen =
                    saved_sheet_projection(views, &drawing.sheets()[drawing.active_sheet()].name);
                if let Some(source) = self
                    .files
                    .drawing_reference(drawing_id, drawing.model_reference())
                {
                    match self.drawing_parts_lists(source, drawing) {
                        Ok(tables) => frozen.parts_lists = tables,
                        Err(error) => frozen.error = Some(error),
                    }
                }
                return frozen;
            }
            Ok(None) => {}
            Err(cause) => {
                return GuiDrawingProjection {
                    error: Some(cause.to_string()),
                    ..Default::default()
                };
            }
        }
        let sheet = &drawing.sheets()[drawing.active_sheet()];
        if sheet.views.is_empty()
            && !sheet
                .annotations
                .iter()
                .any(DrawingAnnotationDefinition::requires_model)
        {
            return GuiDrawingProjection::default();
        }
        let result = self.resolve_drawing_projection(drawing_id, generation, drawing, skip_view);
        result.unwrap_or_else(|error| GuiDrawingProjection {
            error: Some(error),
            ..Default::default()
        })
    }

    fn resolve_drawing_projection(
        &mut self,
        drawing_id: u64,
        generation: u64,
        drawing: &DrawingDocument,
        skip_view: Option<&str>,
    ) -> Result<GuiDrawingProjection, String> {
        let sheet = &drawing.sheets()[drawing.active_sheet()];
        let default_source = self.resolve_part_source(drawing_id, drawing.model_reference())?;
        let mut source_generations = BTreeMap::new();
        source_generations.insert(default_source, self.source_generation(default_source)?);
        let mut view_sources = Vec::with_capacity(sheet.views.len());
        for view in &sheet.views {
            let reference = view.resolved_model_reference(&sheet.views, drawing.model_reference());
            let source = if reference == drawing.model_reference() {
                default_source
            } else {
                self.resolve_part_source(drawing_id, reference)?
            };
            if let std::collections::btree_map::Entry::Vacant(slot) =
                source_generations.entry(source)
            {
                slot.insert(self.source_generation(source)?);
            }
            view_sources.push(source);
        }
        let key: ProjectionKey = (generation, source_generations.into_iter().collect());
        if skip_view.is_none()
            && let Some((_, cached)) = self
                .drawing_projections
                .borrow()
                .0
                .get(&drawing_id)
                .filter(|(old, _)| *old == key)
        {
            return Ok(cached.clone());
        }
        let mut output = if sheet.views.is_empty() {
            GuiDrawingProjection::default()
        } else {
            self.evaluate_drawing_projection(&view_sources, drawing, skip_view)
                .unwrap_or_else(|error| GuiDrawingProjection {
                    error: Some(error),
                    ..Default::default()
                })
        };
        output.model_sources = self.collect_drawing_model_sources(&view_sources);
        if sheet
            .annotations
            .iter()
            .any(DrawingAnnotationDefinition::requires_model)
        {
            match self.drawing_parts_lists(default_source, drawing) {
                Ok(tables) => output.parts_lists = tables,
                Err(error) => {
                    output.error.get_or_insert(error);
                }
            }
        }
        if skip_view.is_none() {
            self.drawing_projections
                .borrow_mut()
                .0
                .insert(drawing_id, (key, output.clone()));
        }
        Ok(output)
    }

    fn resolve_part_source(&self, drawing_id: u64, name: &str) -> Result<u64, String> {
        let source = self
            .resolve_attached_drawing_source(drawing_id, name)
            .map_err(|_| {
                self.files
                    .drawing_reference_error(drawing_id, name)
                    .map(str::to_owned)
                    .unwrap_or_else(|| {
                        format!("drawing model {name:?}: expected an open part document")
                    })
            })?;
        if self
            .files
            .document_type(source)
            .map_err(|e| e.to_string())?
            != oblikovati_api::types::DOCUMENT_PART
        {
            return Err(format!(
                "drawing model {name:?}: expected a part; assembly drawing views are unavailable"
            ));
        }
        Ok(source)
    }

    fn source_generation(&self, source: u64) -> Result<u64, String> {
        Ok(self
            .files
            .workspace()
            .session(source)
            .map_err(|cause| cause.to_string())?
            .generation())
    }

    fn drawing_parts_lists(
        &self,
        source: u64,
        drawing: &DrawingDocument,
    ) -> Result<Vec<oblikovati_model::drawing::DrawingPartsListPresentation>, String> {
        oblikovati_automation::part_drawing_parts_lists(&self.files, source, drawing)
            .map(|tables| tables.into_iter().map(|(_, table)| table).collect())
            .map_err(|cause| cause.to_string())
    }

    fn evaluate_drawing_projection(
        &mut self,
        view_sources: &[u64],
        drawing: &DrawingDocument,
        skip_view: Option<&str>,
    ) -> Result<GuiDrawingProjection, String> {
        let mut output = GuiDrawingProjection::default();
        let views = &drawing.sheets()[drawing.active_sheet()].views;
        for (definition, &source) in views.iter().zip(view_sources.iter()) {
            if skip_view == Some(definition.name.as_str()) {
                continue;
            }
            let style = definition.resolved_style(views);
            let parent_scale = definition
                .parent_view
                .as_deref()
                .and_then(|parent| views.iter().find(|v| v.name == parent))
                .map_or(definition.scale, |parent| parent.scale);
            self.with_drawing_part(source, |part, history, document| {
                if definition.kind == DRAWING_VIEW_DETAIL
                    && let Some(spec) = definition.detail.as_ref()
                {
                    super::drawing_create::drawing_detail::append_detail_projection(
                        &mut output,
                        definition,
                        spec,
                        parent_scale,
                        style,
                        part,
                        history,
                        document,
                    )?;
                } else if definition.kind == DRAWING_VIEW_SECTION
                    && let Some(spec) = definition.section.as_ref()
                {
                    super::drawing_create::drawing_section::append_section_projection(
                        &mut output,
                        definition,
                        spec,
                        parent_scale,
                        style,
                        part,
                        false,
                    )?;
                } else {
                    let projection = project_evaluated_part(history, document, definition, part)?;
                    let first = output.lines.len();
                    let first_shaded = output.shaded_triangles.len();
                    append_curves(
                        &mut output,
                        &projection,
                        style,
                        history,
                        document,
                        Some(&definition.name),
                    )?;
                    if matches!(style, SHADED_VIEW_STYLE | SHADED_HIDDEN_LINE_VIEW_STYLE) {
                        super::drawing_create::auxiliary::append_shaded(
                            &mut output,
                            definition,
                            part,
                            false,
                        )?;
                    }
                    use super::drawing_create as dc;
                    dc::drawing_break::apply_breaks_to_view_output(
                        &mut output,
                        definition,
                        first,
                        first_shaded,
                    );
                    dc::drawing_crop::apply_crop_to_view_output(
                        &mut output,
                        definition,
                        first,
                        first_shaded,
                    );
                    dc::drawing_break_out::append_break_out_boundaries(&mut output, definition);
                    dc::drawing_slice::append_slice_lines(&mut output, views, definition);
                    keep_view_bounds(&mut output, first, &definition.name);
                }
                Ok(())
            })?;
        }
        Ok(output)
    }

    pub(super) fn with_drawing_part<T>(
        &mut self,
        source: u64,
        project: impl FnOnce(
            &oblikovati_model::feature::part::PartFeatureEvaluation<
                oblikovati_martensite::NamedSolid,
                oblikovati_martensite::EvaluationFailure,
            >,
            &oblikovati_model::history::DocumentEditHistory,
            oblikovati_model::identity::DocumentGuid,
        ) -> Result<T, String>,
    ) -> Result<T, String> {
        oblikovati_automation::with_current_drawing_part(
            &mut self.files,
            &self.drawing_projection_access,
            Some(&mut self.part_scenes),
            source,
            |history, document, part| project(part, history, document),
        )
    }
}

fn saved_sheet_projection(
    views: &oblikovati_persistence::package::SavedDrawingViews,
    sheet: &str,
) -> GuiDrawingProjection {
    let mut projection = GuiDrawingProjection::default();
    for view in views.views.iter().filter(|view| view.sheet == sheet) {
        let first = projection.lines.len();
        projection
            .lines
            .extend(view.lines.iter().map(|line| GuiDrawingLine {
                points: line.points.clone(),
                hidden: line.hidden,
                preview: false,
                view_name: Some(view.view.clone()),
            }));
        keep_view_bounds(&mut projection, first, &view.view);
    }
    projection
}
fn keep_view_bounds(projection: &mut GuiDrawingProjection, first: usize, name: &str) {
    let points = projection.lines[first..]
        .iter()
        .flat_map(|line| line.points.iter().copied());
    if let Some(bounds) = drawing_view_bounds(points) {
        projection.view_bounds_mm.insert(name.to_owned(), bounds);
    }
}
use super::drawing_create::drawing_break::append_curves;
#[cfg(test)]
#[path = "owner_drawing_projection_tests.rs"]
mod saved_sheet_tests;
