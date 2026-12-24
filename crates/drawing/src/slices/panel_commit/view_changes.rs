// SPDX-License-Identifier: GPL-2.0-only
//! The panels that change a view of the sheet: Break, Break Out, and Slice (#4399).

use super::PanelInput;
use crate::{
    model::{
        DrawingBaseViewDefinition, DrawingBreakEdit, DrawingBreakOutDepthMode, DrawingBreakOutEdit,
        DrawingBreakStyle, DrawingDocument, are_related_views,
    },
    slices::{
        DrawingCommandSlice,
        wire::{encode_json, find_view, wire_err},
        wire_views_ext::add_slice,
    },
};
use oblikovati_api::wire::{
    AddBreakViewArgs, AddBreakoutViewArgs, METHOD_DRAWING_VIEWS_ADD_BREAK,
    METHOD_DRAWING_VIEWS_ADD_BREAKOUT,
};
use oblikovati_foundation::DomainError;

pub(super) fn add_break(
    doc: &mut DrawingDocument,
    input: &PanelInput,
) -> Result<String, DomainError> {
    let view = target(doc, input)?;
    let is_vertical = input.shown("orientation")? == "Vertical";
    let axis = usize::from(is_vertical);
    let center = [view.center_x_mm, view.center_y_mm][axis];
    let request = AddBreakViewArgs {
        parent_view: view.name.clone(),
        orientation: input.shown("orientation")?.to_ascii_lowercase(),
        gap_start_mm: input.point("start")?[axis] - center,
        gap_end_mm: input.point("end")?[axis] - center,
        ..AddBreakViewArgs::default()
    };
    let request = encode_json(&request)?;
    DrawingCommandSlice::dispatch_wire(doc, None, METHOD_DRAWING_VIEWS_ADD_BREAK, &request)?;
    let is_structural = input.shown("break_style")? == "Structural";
    let edit = DrawingBreakEdit {
        style: Some(if is_structural {
            DrawingBreakStyle::Structural
        } else {
            DrawingBreakStyle::Rectangular
        }),
        gap_mm: Some(input.length("gap")?),
        ..DrawingBreakEdit::default()
    };
    let (view, sheet) = (&view.name, doc.active_sheet());
    let added = find_view(doc, sheet, view)?.breaks.last();
    let name = added.map(|item| item.name.clone()).unwrap_or_default();
    doc.edit_view_break(sheet, view, &name, edit)
        .map_err(|cause| wire_err("break", cause))?;
    Ok(format!("Added {name} to view {view}"))
}

pub(super) fn add_break_out(
    doc: &mut DrawingDocument,
    input: &PanelInput,
) -> Result<String, DomainError> {
    let view = target(doc, input)?.name;
    let [center, rim] = [input.point("center")?, input.point("rim")?];
    let request = AddBreakoutViewArgs {
        parent_view: view.clone(),
        boundary_xmm: center[0],
        boundary_ymm: center[1],
        radius_mm: (rim[0] - center[0]).hypot(rim[1] - center[1]),
        ..AddBreakoutViewArgs::default()
    };
    let request = encode_json(&request)?;
    DrawingCommandSlice::dispatch_wire(doc, None, METHOD_DRAWING_VIEWS_ADD_BREAKOUT, &request)?;
    let sheet = doc.active_sheet();
    let added = find_view(doc, sheet, &view)?.break_outs.last();
    let name = added.map(|item| item.name.clone()).unwrap_or_default();
    if input.shown("depth")? == DrawingBreakOutDepthMode::FromPoint.label() {
        let edit = DrawingBreakOutEdit {
            depth_mode: Some(DrawingBreakOutDepthMode::FromPoint),
            depth_mm: Some(input.length("depth_mm")?),
            ..DrawingBreakOutEdit::default()
        };
        doc.edit_view_break_out(sheet, &view, &name, edit)
            .map_err(|cause| wire_err("breakOut", cause))?;
    }
    Ok(format!("Added {name} to view {view}"))
}

pub(super) fn slice(doc: &mut DrawingDocument, input: &PanelInput) -> Result<String, DomainError> {
    let sheet = doc.active_sheet();
    let view = target(doc, input)?;
    let source = find_view(doc, sheet, input.view("source")?)?.clone();
    if !are_related_views(&doc.sheets()[sheet].views, &view.name, &source.name) {
        let expected = format!("a view in line with {:?}, got {:?}", view.name, source.name);
        return Err(wire_err("sliceSource", expected));
    }
    let line = [input.point("start")?, input.point("end")?];
    add_slice(doc, &view, source, line, "")?;
    Ok(format!("Sliced view {}", view.name))
}

fn target(
    doc: &DrawingDocument,
    input: &PanelInput,
) -> Result<DrawingBaseViewDefinition, DomainError> {
    find_view(doc, doc.active_sheet(), input.view("view")?).cloned()
}
