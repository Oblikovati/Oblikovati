// SPDX-License-Identifier: GPL-2.0-only
//! The panel of a change of a view, for example of a break, with the values that it has now (#4434).

use super::{breaks, section_edit::view_on_sheet};
use crate::{
    model::{DrawingBaseViewDefinition, DrawingDocument},
    slices::{
        DrawingCommandKind, spec_table::spec_for, tool::DrawingInteractiveTool, wire::wire_err,
    },
};
use oblikovati_command_core::{InteractiveTool, PanelValue};
use oblikovati_foundation::{DomainError, SheetItemKind};
use std::collections::BTreeMap;

type Values = BTreeMap<String, PanelValue>;

pub(in crate::slices) fn item_tool(
    doc: &DrawingDocument,
    view: &str,
    item: &str,
) -> Result<Box<dyn InteractiveTool>, DomainError> {
    let (mode, view) = view_on_sheet(doc, view)?;
    let kind = view
        .item_kind(item)
        .map_err(|cause| wire_err("item", cause))?;
    let (command, mut values) = panel_of(view, item, kind)?;
    values.insert("item".into(), PanelValue::Text(item.into()));
    let target = PanelValue::Selection(vec![format!("view:{}", view.name)]);
    values.insert("view".into(), target);
    let tool = DrawingInteractiveTool::new(spec_for(command), mode);
    Ok(Box::new(tool.with_values(values)))
}

fn panel_of(
    view: &DrawingBaseViewDefinition,
    item: &str,
    kind: SheetItemKind,
) -> Result<(DrawingCommandKind, Values), DomainError> {
    let center = [view.center_x_mm, view.center_y_mm];
    let found = match kind {
        SheetItemKind::Break => {
            let spec = view.breaks.iter().find(|it| it.name == item);
            spec.map(|it| (DrawingCommandKind::BreakView, breaks::values_of(it, center)))
        }
        _ => None,
    };
    let expected = || format!("an item with a panel, got the {} {item:?}", kind.label());
    found.ok_or_else(|| wire_err("item", expected()))
}
