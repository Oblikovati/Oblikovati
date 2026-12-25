// SPDX-License-Identifier: GPL-2.0-only
//! The panel of a change of a view, for example of a break, with the values that it has now (#4434).

use super::{Values, break_outs, breaks, overlays, section_edit::view_on_sheet, view_changes};
use crate::{
    model::{DrawingBaseViewDefinition, DrawingDocument},
    slices::{
        DrawingCommandKind, spec_table::spec_for, tool::DrawingInteractiveTool, wire::wire_err,
    },
};
use oblikovati_command_core::{InteractiveTool, PanelValue};
use oblikovati_foundation::{DomainError, SheetItemKind};

pub(in crate::slices) fn item_tool(
    doc: &DrawingDocument,
    view: &str,
    item: &str,
) -> Result<Box<dyn InteractiveTool>, DomainError> {
    let (mode, view) = view_on_sheet(doc, view)?;
    let kind = view
        .item_kind(item)
        .map_err(|cause| wire_err("item", cause))?;
    let (command, mut values) = panel_of(doc, view, (item, kind))?;
    values.insert("item".into(), PanelValue::Text(item.into()));
    let target = PanelValue::Selection(vec![format!("view:{}", view.name)]);
    values.insert("view".into(), target);
    let tool = DrawingInteractiveTool::new(spec_for(command), mode);
    Ok(Box::new(tool.with_values(values)))
}

fn panel_of(
    doc: &DrawingDocument,
    view: &DrawingBaseViewDefinition,
    (item, kind): (&str, SheetItemKind),
) -> Result<(DrawingCommandKind, Values), DomainError> {
    let center = [view.center_x_mm, view.center_y_mm];
    let found = match kind {
        SheetItemKind::Break => {
            let spec = view.breaks.iter().find(|it| it.name == item);
            spec.map(|it| (DrawingCommandKind::BreakView, breaks::values_of(it, center)))
        }
        SheetItemKind::BreakOut => {
            let spec = view.break_outs.iter().find(|it| it.name == item);
            spec.map(|it| {
                (
                    DrawingCommandKind::BreakOutView,
                    break_outs::values_of(doc, view, it),
                )
            })
        }
        SheetItemKind::Slice => {
            let spec = view.slices.iter().find(|it| it.name == item);
            spec.map(|it| (DrawingCommandKind::SliceView, view_changes::values_of(it)))
        }
        SheetItemKind::Overlay => {
            let spec = view.overlays.iter().find(|it| it.name == item);
            let values = spec.map(overlays::values_of).transpose()?;
            values.map(|values| (DrawingCommandKind::OverlayView, values))
        }
        SheetItemKind::Crop | SheetItemKind::Sketch => None,
    };
    let expected = || format!("an item with a panel, got the {} {item:?}", kind.label());
    found.ok_or_else(|| wire_err("item", expected()))
}
