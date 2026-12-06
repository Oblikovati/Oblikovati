// SPDX-License-Identifier: GPL-2.0-only
//! One GUI action groups drawing model-reference, base-view, projected-view, and edit calls.
#[path = "owner_drawing_break.rs"]
pub(super) mod drawing_break;
#[path = "owner_drawing_break_out.rs"]
pub(super) mod drawing_break_out;
#[path = "owner_drawing_crop.rs"]
pub(super) mod drawing_crop;
#[path = "owner_drawing_detail.rs"]
pub(super) mod drawing_detail;
#[path = "owner_drawing_dimension.rs"]
pub(super) mod drawing_dimension;
#[path = "owner_drawing_general_table.rs"]
pub(super) mod drawing_general_table;
#[path = "owner_drawing_overlay.rs"]
pub(super) mod drawing_overlay;
#[path = "owner_drawing_section.rs"]
pub(super) mod drawing_section;
#[path = "owner_drawing_sheets.rs"]
pub(super) mod drawing_sheets;
#[path = "owner_drawing_slice.rs"]
pub(super) mod drawing_slice;
#[path = "owner_drawing_text_note.rs"]
pub(super) mod drawing_text_note;
use oblikovati_api::types::{
    BASE_VIEW_BACK, BASE_VIEW_BOTTOM, BASE_VIEW_FRONT, BASE_VIEW_ISO, BASE_VIEW_LEFT,
    BASE_VIEW_RIGHT, BASE_VIEW_TOP, BaseViewOrientation, DOCUMENT_DRAWING, DOCUMENT_PART,
    DrawingViewStyle, FROM_BASE_VIEW_STYLE, HIDDEN_LINE_REMOVED_VIEW_STYLE, HIDDEN_LINE_VIEW_STYLE,
    SHADED_HIDDEN_LINE_VIEW_STYLE, SHADED_VIEW_STYLE, WIREFRAME_VIEW_STYLE,
};
use oblikovati_automation::drawing_projection::project_evaluated_part;
use oblikovati_model::drawing::{
    DrawingBaseViewDefinition, DrawingBaseViewEdit, DrawingDocument, DrawingViewLabelEdit,
    ProjectedDirection, projected_orientation,
};
use std::path::Path;
#[path = "owner_drawing_auxiliary.rs"]
pub(super) mod auxiliary;
#[path = "owner_drawing_projected.rs"]
pub(super) mod projected;

impl_desktop_owner! {
    pub(super) fn create_drawing_base_view(
        &mut self,
        request: &oblikovati_gui::GuiBaseViewRequest,
    ) -> Result<bool, String> {
        self.drawing_view_preview = None;
        if let Some(existing) = request.editing_view.as_deref() {
            return self.edit_drawing_base_view(request, existing);
        }
        let (source, reference, transient) = self.resolve_drawing_source(request)?;
        let drawing_snapshot = self.workspace_snapshot(request.drawing)?
            .drawing
            .clone()
            .ok_or("active drawing: expected drawing content")?;
        let mut views = build_requested_views(&drawing_snapshot, request)?;
        let existing_reference = drawing_snapshot.model_reference().to_owned();
        let secondary_source = !existing_reference.is_empty() && existing_reference != reference;
        if secondary_source {
            for view in &mut views {
                view.model_reference = Some(reference.clone());
                view.source_model = Some(reference.clone());
            }
        }
        self.validate_drawing_views(source, &views)?;
        self.run_active_drawing_command(request.drawing, "Add View", |drawing, sheet| {
            if drawing.model_reference().is_empty() {
                drawing
                    .set_model_reference(&reference)
                    .map_err(|cause| cause.to_string())?;
            }
            for view in &views {
                drawing
                    .add_base_view_definition(sheet, view.clone())
                    .map_err(|cause| cause.to_string())?;
            }
            Ok(())
        })?;
        if transient && !secondary_source {
            self.files
                .attach_drawing_reference(request.drawing, reference, source, true)
                .map_err(|cause| cause.to_string())?;
        }
        Ok(true)
    }

    fn edit_drawing_base_view(
        &mut self,
        request: &oblikovati_gui::GuiBaseViewRequest,
        existing: &str,
    ) -> Result<bool, String> {
        self.require_editable_drawing(request.drawing)?;
        let orientation = parse_base_orientation(&request.orientation)?;
        let style = parse_view_style(&request.style)?;
        let next_name = (!request.name.trim().is_empty()).then_some(request.name.trim());
        self.files
            .commands(request.drawing)
            .map_err(|cause| cause.to_string())?
            .run("Edit View", |snapshot, _| {
                let drawing = snapshot
                    .drawing
                    .as_mut()
                    .ok_or_else(|| "active drawing: expected drawing content".to_owned())?;
                let sheet = drawing.active_sheet();
                drawing
                    .edit_base_view(
                        sheet,
                        existing,
                        DrawingBaseViewEdit {
                            name: next_name,
                            orientation: Some(orientation),
                            scale: Some(request.scale),
                            scale_from_base: request.scale_from_base,
                            style: Some(style),
                            show_label: Some(request.show_label),
                            label_text: request.label_text.as_deref(),
                        },
                    )
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }

    pub(super) fn resolve_drawing_source(
        &mut self,
        request: &oblikovati_gui::GuiBaseViewRequest,
    ) -> Result<(u64, String, bool), String> {
        self.require_editable_drawing(request.drawing)?;
        if let Some(editing_name) = request.editing_view.as_deref() {
            let session = self.workspace_session(request.drawing)?;
            let drawing = session
                .snapshot()
                .drawing
                .as_ref()
                .ok_or("active drawing: expected drawing content")?;
            let views = &drawing.sheets()[drawing.active_sheet()].views;
            let reference = views
                .iter()
                .find(|v| v.name == editing_name)
                .map(|v| v.resolved_model_reference(views, drawing.model_reference()))
                .unwrap_or_else(|| drawing.model_reference())
                .to_owned();
            let source = self.resolve_attached_drawing_source(request.drawing, &reference)?;
            return Ok((source, reference, false));
        }
        if let Some(path) = request
            .source_path
            .as_deref()
            .map(str::trim)
            .filter(|path| !path.is_empty())
        {
            if let Some(existing) = self.files.drawing_reference(request.drawing, path).or(self
                .files
                .resolve_parameter_source(path)
                .map_err(|cause| cause.to_string())?)
            {
                self.check_drawing_reference_compatibility(request.drawing, path)?;
                return Ok((existing, path.to_owned(), false));
            }
            let opened = self
                .document_host()
                .open_path(Path::new(path), false)
                .map_err(|cause| cause.to_string())?;
            let _ = self.files.activate(request.drawing);
            if self
                .files
                .document_type(opened)
                .map_err(|cause| cause.to_string())?
                != DOCUMENT_PART
            {
                let _ = self.files.close_discarding_changes(opened);
                return Err(format!("drawing source {path:?}: expected a part document"));
            }
            self.check_drawing_reference_compatibility(request.drawing, path)?;
            return Ok((opened, path.to_owned(), true));
        }
        let reference = self.drawing_source_reference(request)?;
        Ok((request.source, reference, false))
    }

    pub(super) fn drawing_source_reference(
        &self,
        request: &oblikovati_gui::GuiBaseViewRequest,
    ) -> Result<String, String> {
        self.require_editable_drawing(request.drawing)?;
        if self
            .files
            .document_type(request.source)
            .map_err(|cause| cause.to_string())?
            != DOCUMENT_PART
        {
            return Err(format!(
                "drawing source {}: expected an open part",
                request.source
            ));
        }
        let workspace = self.files.workspace();
        let reference = match self.files.path(request.source) {
            Ok(path) => path
                .to_str()
                .ok_or_else(|| format!("drawing source path {path:?}: expected UTF-8"))?
                .to_string(),
            Err(_) => workspace
                .display_name(request.source)
                .map_err(|cause| cause.to_string())?
                .to_string(),
        };
        if self
            .files
            .resolve_parameter_source(&reference)
            .map_err(|cause| cause.to_string())?
            != Some(request.source)
        {
            return Err(format!(
                "drawing source {reference:?}: expected one matching open part"
            ));
        }
        self.check_drawing_reference_compatibility(request.drawing, &reference)?;
        Ok(reference)
    }

    pub(in crate::owner) fn editable_drawing_snapshot(
        &self,
        drawing: u64,
        missing_msg: &str,
    ) -> Result<DrawingDocument, String> {
        self.require_editable_drawing(drawing)?;
        self.workspace_snapshot(drawing)?
            .drawing
            .clone()
            .ok_or_else(|| missing_msg.to_owned())
    }

    pub(in crate::owner) fn validate_drawing_views(
        &mut self,
        source: u64,
        views: &[DrawingBaseViewDefinition],
    ) -> Result<(), String> {
        self.with_drawing_part(source, |part, history, document| {
            for view in views {
                project_evaluated_part(history, document, view, part)?;
            }
            Ok(())
        })
    }

    pub(super) fn require_editable_drawing(&self, drawing: u64) -> Result<(), String> {
        if self
            .files
            .deferred_drawing_views(drawing)
            .map_err(|cause| cause.to_string())?
            .is_some()
        {
            return Err(format!(
                "drawing {drawing}: expected updates enabled before creating views"
            ));
        }
        let workspace = self.files.workspace();
        if workspace.active_document() != Some(drawing)
            || self
                .files
                .document_type(drawing)
                .map_err(|cause| cause.to_string())?
                != DOCUMENT_DRAWING
        {
            return Err(format!("drawing {drawing}: expected the active drawing"));
        }
        let session = workspace
            .session(drawing)
            .map_err(|cause| cause.to_string())?;
        if session.in_transaction() {
            return Err(format!("drawing {drawing}: expected no open transaction"));
        }
        Ok(())
    }

    fn check_drawing_reference_compatibility(
        &self,
        _drawing_id: u64,
        _reference: &str,
    ) -> Result<(), String> {
        Ok(())
    }
}

pub(super) fn build_requested_views(
    drawing: &DrawingDocument,
    request: &oblikovati_gui::GuiBaseViewRequest,
) -> Result<Vec<DrawingBaseViewDefinition>, String> {
    let args = oblikovati_api::wire::AddBaseViewArgs {
        name: request.name.clone(),
        orientation: request.orientation.clone(),
        style: request.style.clone(),
        scale: request.scale,
        center_xmm: request.center[0],
        center_ymm: request.center[1],
    };
    let mut base = oblikovati_automation::prepare_base_view(drawing, &args)
        .map_err(|cause| cause.to_string())?;
    let mut temp_drawing = drawing.clone();
    if temp_drawing.model_reference().is_empty() {
        let _ = temp_drawing.set_model_reference("preview");
    }
    let sheet_idx = temp_drawing.active_sheet();
    let label_edit = DrawingViewLabelEdit {
        text: request.label_text.as_deref(),
        show_label: Some(request.show_label),
        ..Default::default()
    };
    // Apply label visibility/text using the drawing model API.
    if request.editing_view.is_none() {
        temp_drawing
            .add_base_view_definition(sheet_idx, base)
            .map_err(|cause| cause.to_string())?;
        let name = temp_drawing.sheets()[sheet_idx]
            .views
            .last()
            .map(|v| v.name.clone())
            .unwrap_or_default();
        temp_drawing
            .set_view_label(sheet_idx, &name, label_edit)
            .map_err(|cause| cause.to_string())?;
        base = temp_drawing.sheets()[sheet_idx]
            .views
            .last()
            .cloned()
            .ok_or("preview base view: expected prepared definition")?;
    }
    let mut views = vec![base.clone()];
    let standard = drawing.recipe().standard;
    for (offset, child) in request.projected.iter().enumerate() {
        let direction = ProjectedDirection::parse(&child.direction)
            .unwrap_or_else(|| ProjectedDirection::from_offset(request.center, child.center));
        let orientation = projected_orientation(base.orientation, direction, standard);
        let child_name = next_projected_name(&temp_drawing, offset + 1);
        let projected = DrawingBaseViewDefinition::new_projected(
            &child_name,
            &base.name,
            orientation,
            base.scale,
            child.center,
        )
        .map_err(|cause| cause.to_string())?;
        if temp_drawing
            .add_base_view_definition(sheet_idx, projected.clone())
            .is_ok()
        {
            views.push(projected);
        }
    }
    Ok(views)
}

pub(in crate::owner) fn active_sheet_parent_view<'a>(
    drawing: &'a DrawingDocument,
    parent_view: &str,
    label: &str,
) -> Result<&'a DrawingBaseViewDefinition, String> {
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    sheet
        .views
        .iter()
        .find(|v| v.name == parent_view)
        .ok_or_else(|| {
            format!("{label} parent {parent_view:?}: expected an existing view on active sheet")
        })
}

pub(in crate::owner) fn next_projected_name(drawing: &DrawingDocument, start: usize) -> String {
    let existing = &drawing.sheets()[drawing.active_sheet()].views;
    let mut index = existing.len() + start;
    while existing
        .iter()
        .any(|view| view.name == format!("VIEW:{index}"))
    {
        index += 1;
    }
    format!("VIEW:{index}")
}

pub(super) fn parse_base_orientation(value: &str) -> Result<BaseViewOrientation, String> {
    match value {
        "" | "front" => Ok(BASE_VIEW_FRONT),
        "back" => Ok(BASE_VIEW_BACK),
        "top" => Ok(BASE_VIEW_TOP),
        "bottom" => Ok(BASE_VIEW_BOTTOM),
        "left" => Ok(BASE_VIEW_LEFT),
        "right" => Ok(BASE_VIEW_RIGHT),
        "iso" => Ok(BASE_VIEW_ISO),
        other => Err(format!(
            "view orientation {other:?}: expected a canonical drawing view orientation"
        )),
    }
}

pub(super) fn parse_view_style(value: &str) -> Result<DrawingViewStyle, String> {
    match value {
        "" | "hiddenLine" => Ok(HIDDEN_LINE_VIEW_STYLE),
        "hiddenLineRemoved" => Ok(HIDDEN_LINE_REMOVED_VIEW_STYLE),
        "wireframe" => Ok(WIREFRAME_VIEW_STYLE),
        "shaded" => Ok(SHADED_VIEW_STYLE),
        "shadedHiddenLine" => Ok(SHADED_HIDDEN_LINE_VIEW_STYLE),
        "fromBase" => Ok(FROM_BASE_VIEW_STYLE),
        other => Err(format!(
            "view style {other:?}: expected a canonical drawing view style"
        )),
    }
}
