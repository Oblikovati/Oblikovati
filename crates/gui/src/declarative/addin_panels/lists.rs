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
    let ui = pen.ui;
    let rows = control.rows.as_deref().unwrap_or_default();
    if rows.is_empty() {
        let hint = match control.placeholder.is_empty() {
            true => "Nothing selected",
            false => &control.placeholder,
        };
        return ui.text_disabled(hint);
    }
    let shown = rows.len().min(REFERENCE_ROWS) as f32;
    let size = [pen.width, shown * ui.frame_height_with_spacing() + 8.];
    let region = crate::widget_abi::scroll_region(ui, "##references", size);
    for (index, row) in rows.iter().enumerate().filter(|_| region.visible) {
        let name = if row.label.is_empty() {
            &row.ref_
        } else {
            &row.label
        };
        let _id = ui.push_id_usize(index);
        if ui.small_push_button("x") {
            let (at, reference) = (pen.at(control), row.ref_.clone());
            pen.send(AddInPanelEvent::ReferenceRemoved { at, reference });
        }
        crate::accessibility::record_button(ui, &format!("Remove {name}"), true);
        ui.same_line();
        ui.plain_text(name);
    }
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
    let flags = TreeNodeFlags::SPAN_AVAIL_WIDTH | TreeNodeFlags::OPEN_ON_ARROW;
    let row = ui
        .tree_node_config(format!("{}###{}", node.label, node.id))
        .flags(flags)
        // The person opens and closes a node; the value of the add-in is only its first state.
        .opened(node.expanded, imgui::Condition::FirstUseEver)
        .selected(node.id == control.value)
        .leaf(children.is_empty());
    let open = row.push();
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

pub(super) fn table(pen: &mut PanelPen, control: &PanelControlSpec) {
    pen.caption(control);
    let ui = pen.ui;
    let heads = control.table_columns.as_deref().unwrap_or_default();
    let rows = control.table_rows.as_deref().unwrap_or_default();
    let cells = rows.iter().map(|row| row.cells.iter().flatten().count());
    let columns = cells.chain([heads.len()]).max().unwrap_or(0).max(1);
    let shown = (rows.len() + 1).min(TABLE_ROWS) as f32;
    let row = ui.text_line_height() + 2. * ui.clone_style().cell_padding[1];
    let height = shown * row + 4.;
    let flags = TableFlags::BORDERS_OUTER
        | TableFlags::BORDERS_INNER_V
        | TableFlags::ROW_BG
        | TableFlags::RESIZABLE
        | TableFlags::SCROLL_Y;
    let size = [pen.width, height];
    let table = crate::widget_abi::begin_table_with_sizing(ui, "##table", columns, flags, size, 0.);
    if table.is_none() {
        return;
    }
    draw_heads(ui, heads, columns);
    let count = i32::try_from(rows.len()).unwrap_or(i32::MAX);
    // A result table can have thousands of rows; only the visible ones are drawn.
    for index in ListClipper::new(count).begin(ui).iter() {
        draw_row(pen, control, &rows[index as usize]);
    }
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
