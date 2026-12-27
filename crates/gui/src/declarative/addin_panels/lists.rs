// SPDX-License-Identifier: GPL-2.0-only
//! Reference lists, trees, and tables of an add-in panel (#4411).

use super::pen::PanelPen;
use crate::{GuiAccessibleRole as Role, accessible_controls::AccessibleControls};
use imgui::{ListClipper, SelectableFlags, TableFlags, TreeNodeFlags, Ui};
use oblikovati_api::wire::{PanelControlSpec, TableRow, TreeNode};
use oblikovati_command_core::AddInPanelEvent;

const REFERENCE_ROWS: usize = 6;
const TABLE_ROWS: usize = 12;

pub(super) fn references(pen: &mut PanelPen, control: &PanelControlSpec) {
    pen.caption(control);
    draw_reference_rows(pen, control);
    let ui = pen.ui;
    let at = pen.at(control);
    if ui.push_button("Add from selection") {
        pen.send(AddInPanelEvent::SelectionAdded { at: at.clone() });
    }
    crate::accessibility::record_button(ui, "Add from selection", true);
    ui.same_line();
    if ui.push_button("Clear") {
        pen.send(AddInPanelEvent::ReferencesCleared { at });
    }
    crate::accessibility::record_button(ui, "Clear", true);
}

fn draw_reference_rows(pen: &mut PanelPen, control: &PanelControlSpec) {
    let rows = control.rows.as_deref().unwrap_or_default();
    if rows.is_empty() {
        let hint = if control.placeholder.is_empty() {
            "Nothing selected"
        } else {
            &control.placeholder
        };
        return pen.ui.muted_text(hint);
    }
    let shown = rows.len().min(REFERENCE_ROWS) as f32;
    let size = [pen.width, shown * pen.ui.frame_height_with_spacing() + 8.];
    let region = crate::widget_abi::scroll_region(pen.ui, "##references", size);
    if region.visible {
        for (index, row) in rows.iter().enumerate() {
            draw_reference_row(pen, control, index, (&row.label, &row.ref_));
        }
    }
}

fn draw_reference_row(
    pen: &mut PanelPen,
    control: &PanelControlSpec,
    index: usize,
    (label, reference): (&str, &str),
) {
    let ui = pen.ui;
    let name = if label.is_empty() { reference } else { label };
    let _id = ui.push_id_usize(index);
    if ui.small_push_button("x") {
        let (at, reference) = (pen.at(control), reference.to_owned());
        pen.send(AddInPanelEvent::ReferenceRemoved { at, reference });
    }
    crate::accessibility::record_button(ui, &format!("Remove {name}"), true);
    ui.same_line();
    ui.plain_text(name);
}

pub(super) fn tree(pen: &mut PanelPen, control: &PanelControlSpec) {
    pen.caption(control);
    for node in control.nodes.iter().flatten() {
        draw_node(pen, control, node);
    }
}

fn draw_node(pen: &mut PanelPen, control: &PanelControlSpec, node: &TreeNode) {
    let ui = pen.ui;
    let children = node.children.as_deref().unwrap_or_default();
    let open = push_tree_node(ui, control, node, children.is_empty());
    let clicked = ui.is_item_clicked() && !ui.is_item_toggled_open();
    crate::accessibility::record_tree_item(ui, &node.label, true);
    if clicked {
        pen.send_value(control, &node.id);
    }
    if open.is_some() {
        children
            .iter()
            .for_each(|child| draw_node(pen, control, child));
    }
}

fn push_tree_node<'ui>(
    ui: &'ui Ui,
    control: &PanelControlSpec,
    node: &TreeNode,
    is_leaf: bool,
) -> Option<imgui::TreeNodeToken<'ui>> {
    let flags = TreeNodeFlags::SPAN_AVAIL_WIDTH | TreeNodeFlags::OPEN_ON_ARROW;
    // The person opens and closes a node; the value of the add-in is only its first state.
    ui.tree_node_config(format!("{}###{}", node.label, node.id))
        .flags(flags)
        .opened(node.expanded, imgui::Condition::FirstUseEver)
        .selected(node.id == control.value)
        .leaf(is_leaf)
        .push()
}

pub(super) fn table(pen: &mut PanelPen, control: &PanelControlSpec) {
    pen.caption(control);
    let ui = pen.ui;
    let heads = control.table_columns.as_deref().unwrap_or_default();
    let rows = control.table_rows.as_deref().unwrap_or_default();
    let (columns, size) = table_geometry(ui, pen.width, heads, rows);
    let flags = panel_table_flags();
    let Some(_table) =
        crate::widget_abi::begin_table_with_sizing(ui, "##table", columns, flags, size, 0.)
    else {
        return;
    };
    draw_heads(ui, heads, columns);
    let count = i32::try_from(rows.len()).unwrap_or(i32::MAX);
    // A result table can have thousands of rows; only the visible ones are drawn.
    for index in ListClipper::new(count).begin(ui).iter() {
        draw_row(pen, control, &rows[index as usize]);
    }
}

fn panel_table_flags() -> TableFlags {
    TableFlags::BORDERS_OUTER
        | TableFlags::BORDERS_INNER_V
        | TableFlags::ROW_BG
        | TableFlags::RESIZABLE
        | TableFlags::SCROLL_Y
}

fn table_geometry(ui: &Ui, width: f32, heads: &[String], rows: &[TableRow]) -> (usize, [f32; 2]) {
    let cells = rows.iter().map(|row| row.cells.iter().flatten().count());
    let columns = cells.chain([heads.len()]).max().unwrap_or(0).max(1);
    let shown = (rows.len() + 1).min(TABLE_ROWS) as f32;
    let row = ui.text_line_height() + 2. * ui.clone_style().cell_padding[1];
    (columns, [width, shown * row + 4.])
}

fn draw_heads(ui: &Ui, heads: &[String], columns: usize) {
    if heads.is_empty() {
        return;
    }
    ui.table_setup_scroll_freeze(0, 1);
    for index in 0..columns {
        ui.table_setup_column(heads.get(index).map_or("", String::as_str));
    }
    ui.table_headers_row();
}

fn draw_row(pen: &mut PanelPen, control: &PanelControlSpec, row: &TableRow) {
    let ui = pen.ui;
    let cells = row.cells.as_deref().unwrap_or_default();
    ui.table_next_row();
    for (index, cell) in cells.iter().enumerate() {
        ui.table_next_column();
        if index > 0 {
            ui.plain_text(cell);
            continue;
        }
        // The key and not the text names the row: two rows can show the same text.
        let first = ui.choice_row_config(format!("{cell}##{}", row.key));
        let first = first.flags(SelectableFlags::SPAN_ALL_COLUMNS);
        let clicked = first.selected(row.key == control.value).build();
        crate::accessibility::record_last_item(ui, Role::ListItem, cell, true);
        if clicked {
            pen.send_value(control, &row.key);
        }
    }
}
