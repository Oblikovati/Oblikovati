// SPDX-License-Identifier: GPL-2.0-only
//! The window that the menu of a fence opens: the shapes and the lines of a detail (#4434).

use super::{
    PanelInput,
    section_edit::{menu_spec, view_on_sheet},
    view_values::{detail_field_values, view_at},
};
use crate::{
    model::{DetailCutoutShape, DetailFenceShape, DrawingDetailPropertiesEdit, DrawingDocument},
    slices::{
        spec::DrawingSliceSpec, spec_view_fields::DETAIL_PROPERTIES, tool::DrawingInteractiveTool,
        wire::wire_err,
    },
};
use oblikovati_command_core::{InteractiveTool, ToolLaunchMode};
use oblikovati_foundation::DomainError;

const SPEC: DrawingSliceSpec =
    menu_spec("Drawing.EditDetail", "Detail Properties", DETAIL_PROPERTIES);

/// The shapes and the lines of a detail of the active sheet, as the detail has them now.
pub(in crate::slices) fn detail_tool(
    doc: &DrawingDocument,
    name: &str,
) -> Result<Box<dyn InteractiveTool>, DomainError> {
    let (mode, view) = view_on_sheet(doc, name)?;
    let refusal = || wire_err("detail", format!("a detail of the sheet, got {name:?}"));
    let detail = view.detail.as_ref().ok_or_else(refusal)?;
    let tool = DrawingInteractiveTool::new(&SPEC, mode);
    Ok(Box::new(tool.with_values(detail_field_values(detail))))
}

pub(super) fn commit(
    doc: &mut DrawingDocument,
    input: &PanelInput,
    mode: ToolLaunchMode,
) -> Result<String, DomainError> {
    let refusal = || wire_err("detail", "a detail of the drawing, got none");
    let ToolLaunchMode::Edit { target_id } = mode else {
        return Err(refusal());
    };
    let (sheet, view) = view_at(doc, target_id.raw())?;
    let name = view.name.clone();
    let [width, height] = view.detail.as_ref().ok_or_else(refusal)?.fence_extents_mm;
    let mut edit: DrawingDetailPropertiesEdit = detail_values(input)?;
    if edit.fence_shape == Some(DetailFenceShape::Circular) {
        edit.fence_extents_mm = Some([width.max(height); 2]);
    }
    doc.edit_detail_properties(sheet, &name, edit)
        .map_err(|e| wire_err("detail", e))?;
    Ok(format!("Changed detail {name}"))
}

/// The shapes and the lines of a detail. The size of its fence does not change.
pub(super) fn detail_values(
    input: &PanelInput,
) -> Result<DrawingDetailPropertiesEdit, DomainError> {
    let fence = match input.shown("fence")? {
        "Circular" => DetailFenceShape::Circular,
        _ => DetailFenceShape::Rectangular,
    };
    let cutout = match input.shown("cutout")? {
        "Irregular" => DetailCutoutShape::Irregular,
        _ => DetailCutoutShape::Smooth,
    };
    Ok(DrawingDetailPropertiesEdit {
        fence_shape: Some(fence),
        cutout_shape: Some(cutout),
        full_boundary: Some(input.is_checked("full_boundary")?),
        connection_line: Some(input.is_checked("connection_line")?),
        ..DrawingDetailPropertiesEdit::default()
    })
}
